mod ocean;

use ocean::{
    bake_ocean_to_folder, preview_ocean_heights, OceanBakeParams, OceanBakeResult, OceanPreviewResult,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::command;

#[derive(Debug, Serialize, Deserialize)]
struct ApiResponse {
    success: bool,
    message: Option<String>,
    error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct C4DInstallation {
    pub name: String,
    pub version: String,
    pub year: u32,
    pub scripts_path: String,
    pub plugins_path: String,
    pub installed_bridge_version: Option<String>,
}

const C4D_PORTS: [u16; 8] = [8773, 8774, 8775, 8776, 8777, 8778, 8779, 8780];
const C4D_HOST: &str = "127.0.0.1";

// ============================================================================
// C4D bridge
// ============================================================================

#[command]
async fn check_bridge_connection() -> bool {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    if let Some(port) = find_c4d_port().await {
        let url = format!("http://{}:{}/api/status", C4D_HOST, port);
        return matches!(client.get(&url).send().await, Ok(r) if r.status().is_success());
    }
    false
}

async fn find_c4d_port() -> Option<u16> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(800))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    for &port in &C4D_PORTS {
        let url = format!("http://{}:{}/api/status", C4D_HOST, port);
        if let Ok(response) = client.get(&url).send().await {
            if response.status().is_success() {
                return Some(port);
            }
        }
    }
    None
}

#[derive(Debug, Serialize, Deserialize)]
struct ApplyOceanPayload {
    height_path: String,
    normal_path: String,
    patch_size: f32,
}

#[derive(Debug, Serialize, Deserialize)]
struct ApplyOceanResponse {
    success: bool,
    error: Option<String>,
}

/// Tauri/JS passes camelCase keys (`heightPath`, …).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApplyOceanArgs {
    height_path: String,
    normal_path: String,
    patch_size: f32,
}

#[command]
async fn apply_ocean_to_c4d(args: ApplyOceanArgs) -> Result<ApplyOceanResponse, String> {
    let port = find_c4d_port()
        .await
        .ok_or_else(|| "Cinema 4D bridge not running. Start Cinema 4D with the Riptide bridge installed.".to_string())?;

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?;

    let url = format!("http://{}:{}/api/apply-ocean", C4D_HOST, port);
    let payload = ApplyOceanPayload {
        height_path: args.height_path,
        normal_path: args.normal_path,
        patch_size: args.patch_size,
    };

    let response = client
        .post(&url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Bridge request failed: {}", e))?;

    let body = response
        .text()
        .await
        .map_err(|e| e.to_string())?;

    serde_json::from_str::<ApplyOceanResponse>(&body)
        .map_err(|_| format!("Unexpected response: {}", body))
}

// ============================================================================
// Ocean bake & preview
// ============================================================================

#[command]
async fn preview_ocean(params: OceanBakeParams) -> Result<OceanPreviewResult, String> {
    let p = params.clone();
    tauri::async_runtime::spawn_blocking(move || preview_ocean_heights(&p))
        .await
        .map_err(|e| format!("Preview task failed: {}", e))?
}

#[command]
async fn bake_ocean(params: OceanBakeParams) -> Result<OceanBakeResult, String> {
    let dir = dirs::cache_dir()
        .ok_or_else(|| "No cache dir".to_string())?
        .join("riptide")
        .join("bakes");
    bake_ocean_to_folder(&dir, &params)
}

#[command]
async fn bake_ocean_to_path(path: String, params: OceanBakeParams) -> Result<OceanBakeResult, String> {
    let dir = PathBuf::from(path);
    bake_ocean_to_folder(&dir, &params)
}

// ============================================================================
// C4D install / detect (mirrors drop-dead / death-rays)
// ============================================================================

fn find_c4d_installations() -> Vec<C4DInstallation> {
    let mut installations = Vec::new();

    #[cfg(target_os = "macos")]
    {
        let base_path = dirs::home_dir()
            .map(|p| p.join("Library/Preferences/Maxon"))
            .unwrap_or_default();

        if base_path.exists() {
            if let Ok(entries) = fs::read_dir(&base_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if let Some(folder_name) = path.file_name().and_then(|n| n.to_str()) {
                        if folder_name.starts_with("Maxon Cinema 4D") {
                            let scripts_path = path.join("library/scripts");
                            let plugins_path = path.join("plugins");

                            let year = folder_name
                                .split_whitespace()
                                .last()
                                .and_then(|s| s.split('_').next())
                                .and_then(|s| s.parse::<u32>().ok())
                                .unwrap_or(0);

                            let plugin_path = plugins_path
                                .join("Keyframe or Die")
                                .join("riptide_bridge")
                                .join("riptide_bridge.pyp");
                            let legacy_path = scripts_path.join("riptide_bridge.pyp");
                            let installed_version = [&plugin_path, &legacy_path]
                                .iter()
                                .find(|p| p.exists())
                                .and_then(|p| fs::read_to_string(p).ok())
                                .and_then(|content| {
                                    content
                                        .lines()
                                        .find(|line| line.contains("SCRIPT_VERSION"))
                                        .and_then(|line| line.split('"').nth(1))
                                        .map(String::from)
                                });

                            if scripts_path.exists() || plugins_path.exists() {
                                installations.push(C4DInstallation {
                                    name: folder_name.to_string(),
                                    version: format!("Cinema 4D {}", year),
                                    year,
                                    scripts_path: scripts_path.to_string_lossy().to_string(),
                                    plugins_path: plugins_path.to_string_lossy().to_string(),
                                    installed_bridge_version: installed_version,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use std::env;
        if let Ok(appdata) = env::var("APPDATA") {
            let base_path = PathBuf::from(appdata).join("Maxon");
            if base_path.exists() {
                if let Ok(entries) = fs::read_dir(&base_path) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if let Some(folder_name) = path.file_name().and_then(|n| n.to_str()) {
                            if folder_name.starts_with("Maxon Cinema 4D") {
                                let scripts_path = path.join("library\\scripts");
                                let plugins_path = path.join("plugins");
                                let year = folder_name
                                    .split_whitespace()
                                    .last()
                                    .and_then(|s| s.split('_').next())
                                    .and_then(|s| s.parse::<u32>().ok())
                                    .unwrap_or(0);
                                let plugin_path = plugins_path
                                    .join("Keyframe or Die")
                                    .join("riptide_bridge")
                                    .join("riptide_bridge.pyp");
                                let legacy_path = scripts_path.join("riptide_bridge.pyp");
                                let installed_version = [&plugin_path, &legacy_path]
                                    .iter()
                                    .find(|p| p.exists())
                                    .and_then(|p| fs::read_to_string(p).ok())
                                    .and_then(|content| {
                                        content
                                            .lines()
                                            .find(|line| line.contains("SCRIPT_VERSION"))
                                            .and_then(|line| line.split('"').nth(1))
                                            .map(String::from)
                                    });
                                if scripts_path.exists() || plugins_path.exists() {
                                    installations.push(C4DInstallation {
                                        name: folder_name.to_string(),
                                        version: format!("Cinema 4D {}", year),
                                        year,
                                        scripts_path: scripts_path.to_string_lossy().to_string(),
                                        plugins_path: plugins_path.to_string_lossy().to_string(),
                                        installed_bridge_version: installed_version,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    installations.sort_by(|a, b| b.year.cmp(&a.year));
    installations
}

fn get_embedded_bridge_version() -> String {
    let content = include_str!("../../riptide_bridge.pyp");
    content
        .lines()
        .find(|line| line.contains("SCRIPT_VERSION"))
        .and_then(|line| line.split('"').nth(1))
        .unwrap_or("unknown")
        .to_string()
}

fn plugins_dir_from_scripts(scripts_dir: &PathBuf) -> PathBuf {
    scripts_dir
        .parent()
        .and_then(|p| p.parent())
        .map(|p| {
            p.join("plugins")
                .join("Keyframe or Die")
                .join("riptide_bridge")
        })
        .unwrap_or_else(|| scripts_dir.join("../../plugins/Keyframe or Die/riptide_bridge"))
}

fn plugins_root_from_scripts(scripts_dir: &PathBuf) -> PathBuf {
    scripts_dir
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("plugins"))
        .unwrap_or_else(|| scripts_dir.join("../../plugins"))
}

fn cleanup_legacy_bridge_files(scripts_dir: &PathBuf, plugins_root: &PathBuf) {
    let legacy_paths = [
        scripts_dir.join("riptide_bridge.py"),
        scripts_dir.join("riptide_bridge.pyp"),
        plugins_root.join("riptide_bridge.py"),
        plugins_root.join("riptide_bridge.pyp"),
    ];

    for old in legacy_paths {
        if old.exists() {
            let _ = fs::remove_file(old);
        }
    }
}

#[command]
async fn install_c4d_script() -> Result<ApiResponse, String> {
    fn find_user_library_paths() -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Ok(home) = std::env::var("HOME") {
            let base = format!("{}/Library/Preferences/Maxon", home);
            if let Ok(entries) = fs::read_dir(&base) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let dir_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    if dir_name.starts_with("Maxon Cinema 4D") || dir_name.starts_with("Cinema 4D") {
                        let sp = path.join("library/scripts");
                        if sp.exists() {
                            paths.push(sp);
                        }
                    }
                }
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            let base = format!("{}\\Maxon", appdata);
            if let Ok(entries) = fs::read_dir(&base) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let dir_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    if dir_name.starts_with("Maxon Cinema 4D") || dir_name.starts_with("Cinema 4D") {
                        let sp = path.join("library\\scripts");
                        if sp.exists() {
                            paths.push(sp);
                        }
                    }
                }
            }
        }
        paths
    }

    let all_paths = find_user_library_paths();

    if all_paths.is_empty() {
        return Ok(ApiResponse {
            success: false,
            message: None,
            error: Some(
                "Cinema 4D installation not found.\n\nUse export or browse to install manually."
                    .to_string(),
            ),
        });
    }

    let plugin_content = include_str!("../../riptide_bridge.pyp");
    let icon_bytes: &[u8] = include_bytes!("../icons/64x64.png");
    let mut installed_paths = Vec::new();
    let mut errors = Vec::new();

    for scripts_dir in all_paths {
        let plugins_dir = plugins_dir_from_scripts(&scripts_dir);
        let plugins_root = plugins_root_from_scripts(&scripts_dir);
        if let Err(e) = fs::create_dir_all(&plugins_dir) {
            errors.push(format!("Failed to create {}: {}", plugins_dir.display(), e));
            continue;
        }
        let target = plugins_dir.join("riptide_bridge.pyp");
        match fs::write(&target, plugin_content) {
            Ok(_) => {
                let _ = fs::write(plugins_dir.join("icon.png"), icon_bytes);
                installed_paths.push(target.display().to_string());
                cleanup_legacy_bridge_files(&scripts_dir, &plugins_root);
            }
            Err(e) => errors.push(format!("Failed to write {}: {}", target.display(), e)),
        }
    }

    if installed_paths.is_empty() {
        Ok(ApiResponse {
            success: false,
            message: None,
            error: Some(format!("Installation failed: {}", errors.join("; "))),
        })
    } else {
        let message = if installed_paths.len() == 1 {
            format!(
                "Bridge installed to:\n{}\n\nRestart Cinema 4D.",
                installed_paths[0]
            )
        } else {
            format!(
                "Bridge installed to {} Cinema 4D version(s):\n{}\n\nRestart Cinema 4D.",
                installed_paths.len(),
                installed_paths.join("\n")
            )
        };
        Ok(ApiResponse {
            success: true,
            message: Some(message),
            error: if errors.is_empty() {
                None
            } else {
                Some(errors.join("; "))
            },
        })
    }
}

#[command]
async fn detect_c4d_installations() -> Result<Vec<C4DInstallation>, String> {
    let installations = find_c4d_installations();
    if installations.is_empty() {
        return Err("No Cinema 4D installations found".to_string());
    }
    Ok(installations)
}

#[command]
async fn auto_install_bridge(scripts_path: String) -> Result<ApiResponse, String> {
    let plugin_content = include_str!("../../riptide_bridge.pyp");
    let icon_bytes: &[u8] = include_bytes!("../icons/64x64.png");
    let scripts_dir = PathBuf::from(&scripts_path);
    let plugins_dir = plugins_dir_from_scripts(&scripts_dir);
    let plugins_root = plugins_root_from_scripts(&scripts_dir);
    let target = plugins_dir.join("riptide_bridge.pyp");

    fs::create_dir_all(&plugins_dir)
        .map_err(|e| format!("Failed to create plugins directory: {}", e))?;
    fs::write(&target, plugin_content)
        .map_err(|e| format!("Failed to write bridge: {}", e))?;
    let _ = fs::write(plugins_dir.join("icon.png"), icon_bytes);
    cleanup_legacy_bridge_files(&scripts_dir, &plugins_root);

    let ver = get_embedded_bridge_version();
    Ok(ApiResponse {
        success: true,
        message: Some(format!(
            "Bridge v{} installed!\n\nRestart Cinema 4D.",
            ver
        )),
        error: None,
    })
}

#[command]
async fn check_bridge_update_needed(scripts_path: String) -> Result<serde_json::Value, String> {
    let scripts_dir = PathBuf::from(&scripts_path);
    let plugins_dir = plugins_dir_from_scripts(&scripts_dir);
    let bridge_path = [
        plugins_dir.join("riptide_bridge.pyp"),
        plugins_root_from_scripts(&scripts_dir).join("riptide_bridge.pyp"),
        scripts_dir.join("riptide_bridge.pyp"),
    ]
    .into_iter()
    .find(|p| p.exists());

    let embedded = get_embedded_bridge_version();

    let Some(bridge_path) = bridge_path else {
        return Ok(serde_json::json!({
            "needs_update": true,
            "installed_version": null,
            "available_version": embedded,
            "reason": "not_installed"
        }));
    };

    let installed = fs::read_to_string(&bridge_path).ok().and_then(|content| {
        content
            .lines()
            .find(|line| line.contains("SCRIPT_VERSION"))
            .and_then(|line| line.split('"').nth(1))
            .map(String::from)
    });

    let needs_update = match &installed {
        Some(ver) => ver != &embedded,
        None => true,
    };

    Ok(serde_json::json!({
        "needs_update": needs_update,
        "installed_version": installed,
        "available_version": embedded,
        "reason": if needs_update { "version_mismatch" } else { "up_to_date" }
    }))
}

#[command]
async fn update_all_bridges() -> Result<serde_json::Value, String> {
    let installations = find_c4d_installations();
    let embedded = get_embedded_bridge_version();
    let plugin_content = include_str!("../../riptide_bridge.pyp");

    let mut results = Vec::new();
    let mut success_count = 0;
    let mut error_count = 0;

    for inst in installations {
        let plugins_root = PathBuf::from(&inst.plugins_path);
        let plugins_dir = plugins_root
            .join("Keyframe or Die")
            .join("riptide_bridge");
        let target = plugins_dir.join("riptide_bridge.pyp");

        if let Err(e) = fs::create_dir_all(&plugins_dir) {
            error_count += 1;
            results.push(serde_json::json!({ "name": inst.name, "success": false, "error": format!("{}", e) }));
            continue;
        }

        match fs::write(&target, plugin_content) {
            Ok(_) => {
                cleanup_legacy_bridge_files(&PathBuf::from(&inst.scripts_path), &plugins_root);
                success_count += 1;
                results.push(serde_json::json!({
                    "name": inst.name,
                    "success": true,
                    "old_version": inst.installed_bridge_version,
                    "new_version": embedded,
                }));
            }
            Err(e) => {
                error_count += 1;
                results.push(serde_json::json!({ "name": inst.name, "success": false, "error": format!("{}", e) }));
            }
        }
    }

    Ok(serde_json::json!({
        "total": results.len(),
        "success": success_count,
        "errors": error_count,
        "results": results,
        "version": embedded,
    }))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = dotenvy::dotenv();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            check_bridge_connection,
            apply_ocean_to_c4d,
            preview_ocean,
            bake_ocean,
            bake_ocean_to_path,
            install_c4d_script,
            detect_c4d_installations,
            auto_install_bridge,
            check_bridge_update_needed,
            update_all_bridges,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
