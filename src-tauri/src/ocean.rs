//! Clean-room FFT ocean: Tessendorf-style Phillips spectrum + deep-water dispersion.
//! Implemented from standard published descriptions (not from GPL HOT/HOT4D sources).

use num_complex::Complex32;
use rand::rngs::StdRng;
use rand::SeedableRng;
use rand_distr::{Distribution, Normal};
use rustfft::FftPlanner;
use std::f32::consts::PI;

const G: f32 = 9.81;

fn k_component(idx: usize, n: usize, patch: f32) -> f32 {
    let half = (n / 2) as f32;
    let k = if (idx as f32) < half {
        idx as f32
    } else {
        idx as f32 - n as f32
    };
    k * 2.0 * PI / patch
}

fn phillips(
    kx: f32,
    kz: f32,
    wind_dir_rad: f32,
    wind_speed: f32,
    amplitude: f32,
    shortest_wavelength: f32,
) -> f32 {
    let k2 = kx * kx + kz * kz;
    if k2 < 1e-12 {
        return 0.0;
    }
    let l = (wind_speed * wind_speed) / G;
    let wx = wind_dir_rad.cos();
    let wz = wind_dir_rad.sin();
    let kd = kx * wx + kz * wz;
    let kd2 = kd * kd;
    let exp1 = (-1.0 / (k2 * l * l)).exp();
    let exp2 = (-k2 * shortest_wavelength * shortest_wavelength).exp();
    let pk = amplitude * exp1 / (k2 * k2) * (kd2 / k2) * exp2;
    pk.max(0.0)
}

fn omega_deep_water(k_len: f32) -> f32 {
    (G * k_len).sqrt()
}

/// Run 2D inverse FFT (complex in → complex out), then take real parts for height.
fn ifft2d_real(height_spec: &mut [Complex32], n: usize) -> Result<Vec<f32>, String> {
    if !n.is_power_of_two() {
        return Err("ocean resolution must be a power of two".into());
    }
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_inverse(n);

    let scale = 1.0 / (n as f32 * n as f32);

    // Row FFTs
    for row in 0..n {
        let start = row * n;
        fft.process(&mut height_spec[start..start + n]);
    }

    // Column FFTs
    let mut col = vec![Complex32::new(0.0, 0.0); n];
    for j in 0..n {
        for i in 0..n {
            col[i] = height_spec[i * n + j];
        }
        fft.process(&mut col);
        for i in 0..n {
            height_spec[i * n + j] = col[i];
        }
    }

    let mut out = vec![0.0_f32; n * n];
    for i in 0..(n * n) {
        out[i] = height_spec[i].re * scale;
    }
    Ok(out)
}

fn sign_fix(height: &mut [f32], n: usize) {
    for i in 0..n {
        for j in 0..n {
            let s = if ((i + j) & 1) == 0 { 1.0 } else { -1.0 };
            height[i * n + j] *= s;
        }
    }
}

fn normals_from_height(height: &[f32], n: usize, patch: f32) -> Vec<f32> {
    let dx = patch / n as f32;
    let mut rgb = vec![0.0_f32; n * n * 3];
    for i in 0..n {
        for j in 0..n {
            let im = if i == 0 { n - 1 } else { i - 1 };
            let ip = if i + 1 == n { 0 } else { i + 1 };
            let jm = if j == 0 { n - 1 } else { j - 1 };
            let jp = if j + 1 == n { 0 } else { j + 1 };
            let dhdx = (height[ip * n + j] - height[im * n + j]) / (2.0 * dx);
            let dhdz = (height[i * n + jp] - height[i * n + jm]) / (2.0 * dx);
            let mut nx = -dhdx;
            let ny = 1.0_f32;
            let mut nz = -dhdz;
            let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-8);
            nx /= len;
            let ny = ny / len;
            nz /= len;
            let o = (i * n + j) * 3;
            rgb[o] = 0.5 + 0.5 * nx;
            rgb[o + 1] = 0.5 + 0.5 * ny;
            rgb[o + 2] = 0.5 + 0.5 * nz;
        }
    }
    rgb
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OceanBakeParams {
    pub resolution: u32,
    pub patch_size: f32,
    pub wind_speed: f32,
    pub wind_direction_deg: f32,
    pub amplitude: f32,
    pub shortest_wavelength: f32,
    pub time: f32,
    pub seed: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct OceanBakeResult {
    pub height_path: String,
    pub normal_path: String,
}

/// Largest power-of-two grid size ≤ `cap` and ≤ `resolution` (min 16).
fn preview_grid_size(resolution: u32, cap: u32) -> usize {
    let cap = cap.clamp(16, 256);
    let mut n = resolution.min(cap).max(16);
    if !n.is_power_of_two() {
        n = 1 << (31 - n.leading_zeros());
        if n > resolution {
            n >>= 1;
        }
        n = n.max(16);
    }
    n as usize
}

/// Full FFT height field (same math as bake). `params.resolution` must be power of two.
pub fn compute_height_field(params: &OceanBakeParams) -> Result<Vec<f32>, String> {
    let n = params.resolution as usize;
    if n < 16 || n > 2048 || !n.is_power_of_two() {
        return Err("resolution must be a power of two between 16 and 2048".into());
    }

    let wind_rad = params.wind_direction_deg.to_radians();
    let mut rng = StdRng::seed_from_u64(params.seed);
    let normal = Normal::new(0.0_f32, 1.0).map_err(|e| e.to_string())?;

    let mut h0 = vec![Complex32::new(0.0, 0.0); n * n];
    let mut h0m = vec![Complex32::new(0.0, 0.0); n * n];

    for i in 0..n {
        for j in 0..n {
            let kx = k_component(i, n, params.patch_size);
            let kz = k_component(j, n, params.patch_size);
            let pk = phillips(
                kx,
                kz,
                wind_rad,
                params.wind_speed,
                params.amplitude,
                params.shortest_wavelength,
            );
            if pk < 1e-18 {
                continue;
            }
            let s = pk.sqrt() * std::f32::consts::FRAC_1_SQRT_2;
            let a = Complex32::new(normal.sample(&mut rng) * s, normal.sample(&mut rng) * s);
            let b = Complex32::new(normal.sample(&mut rng) * s, normal.sample(&mut rng) * s);
            h0[i * n + j] = a;
            h0m[i * n + j] = b;
        }
    }

    let mut spec = vec![Complex32::new(0.0, 0.0); n * n];
    for i in 0..n {
        for j in 0..n {
            let kx = k_component(i, n, params.patch_size);
            let kz = k_component(j, n, params.patch_size);
            let k_len = (kx * kx + kz * kz).sqrt();
            let w = omega_deep_water(k_len);
            let phase = w * params.time;
            let e_pos = Complex32::new(phase.cos(), phase.sin());
            let e_neg = Complex32::new((-phase).cos(), (-phase).sin());
            let term1 = h0[i * n + j] * e_pos;
            let term2 = h0m[i * n + j].conj() * e_neg;
            spec[i * n + j] = term1 + term2;
        }
    }

    let mut height = ifft2d_real(&mut spec, n)?;
    sign_fix(&mut height, n);
    Ok(height)
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct OceanPreviewResult {
    pub width: u32,
    pub height: u32,
    pub heights: Vec<f32>,
}

/// Fast preview grid (≤128²) for UI; same RNG/physics as full bake at that resolution.
pub fn preview_ocean_heights(params: &OceanBakeParams) -> Result<OceanPreviewResult, String> {
    let n = preview_grid_size(params.resolution, 128);
    let mut p = params.clone();
    p.resolution = n as u32;
    let heights = compute_height_field(&p)?;
    Ok(OceanPreviewResult {
        width: n as u32,
        height: n as u32,
        heights,
    })
}

pub fn bake_ocean_to_folder(
    out_dir: &std::path::Path,
    params: &OceanBakeParams,
) -> Result<OceanBakeResult, String> {
    let n = params.resolution as usize;
    if n < 16 || n > 2048 || !n.is_power_of_two() {
        return Err("resolution must be a power of two between 16 and 2048".into());
    }
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;

    let height = compute_height_field(params)?;
    let normals = normals_from_height(&height, n, params.patch_size);

    let height_path = out_dir.join("riptide_height.exr");
    let normal_path = out_dir.join("riptide_normal.exr");

    write_r32_exr(&height_path, n, n, &height)?;
    write_rgb_exr(&normal_path, n, n, &normals)?;

    Ok(OceanBakeResult {
        height_path: height_path.to_string_lossy().to_string(),
        normal_path: normal_path.to_string_lossy().to_string(),
    })
}

fn write_r32_exr(path: &std::path::Path, width: usize, height: usize, data: &[f32]) -> Result<(), String> {
    use image::{ImageBuffer, ImageFormat, Rgb};

    let size = width * height;
    if data.len() < size {
        return Err("height buffer too small".into());
    }

    let mut flat: Vec<f32> = Vec::with_capacity(size * 3);
    for i in 0..size {
        let v = data[i];
        flat.extend_from_slice(&[v, v, v]);
    }

    let img: ImageBuffer<Rgb<f32>, Vec<f32>> = ImageBuffer::from_raw(width as u32, height as u32, flat)
        .ok_or_else(|| "image buffer".to_string())?;

    img.save_with_format(path, ImageFormat::OpenExr)
        .map_err(|e| e.to_string())
}

fn write_rgb_exr(path: &std::path::Path, width: usize, height: usize, rgb: &[f32]) -> Result<(), String> {
    use image::{ImageBuffer, ImageFormat, Rgb};

    let expected = width * height * 3;
    if rgb.len() < expected {
        return Err("normal buffer too small".into());
    }

    let flat: Vec<f32> = rgb.to_vec();
    let img: ImageBuffer<Rgb<f32>, Vec<f32>> =
        ImageBuffer::from_vec(width as u32, height as u32, flat).ok_or_else(|| "image buffer".to_string())?;

    img.save_with_format(path, ImageFormat::OpenExr)
        .map_err(|e| e.to_string())
}
