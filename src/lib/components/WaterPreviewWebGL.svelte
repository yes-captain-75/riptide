<script lang="ts">
	import { browser } from '$app/environment';
	import { onMount, onDestroy, tick } from 'svelte';
	import * as THREE from 'three';
	import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

	interface Props {
		patchSize: number;
		windSpeed: number;
		windDirDeg: number;
		amplitude: number;
		shortestWavelength: number;
		time: number;
		/** When true, time advances automatically for a living ocean */
		animatePreview: boolean;
	}

	let {
		patchSize,
		windSpeed,
		windDirDeg,
		amplitude,
		shortestWavelength,
		time,
		animatePreview,
	}: Props = $props();

	let container = $state<HTMLDivElement | null>(null);

	/** Mutable mirror of props — read inside rAF (closures stay fresh). */
	const live = {
		patchSize: 400,
		windSpeed: 20,
		windDirDeg: 120,
		amplitude: 0.00025,
		shortestWavelength: 0.1,
		time: 0,
		animatePreview: true,
	};

	$effect(() => {
		live.patchSize = patchSize;
		live.windSpeed = windSpeed;
		live.windDirDeg = windDirDeg;
		live.amplitude = amplitude;
		live.shortestWavelength = shortestWavelength;
		live.time = time;
		live.animatePreview = animatePreview;
	});

	let cleanup: (() => void) | null = null;

	onMount(async () => {
		await tick();
		if (!browser || !container) return;
		const root = container;

		const W = root.clientWidth;
		const H = Math.max(220, root.clientHeight);

		const scene = new THREE.Scene();
		scene.background = new THREE.Color(0x0a0e14);
		scene.fog = new THREE.FogExp2(0x0a0e14, 0.012);

		const camera = new THREE.PerspectiveCamera(50, W / H, 0.1, 500);
		camera.position.set(1.4, 0.85, 1.35);

		const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
		renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
		renderer.setSize(W, H);
		renderer.toneMapping = THREE.ACESFilmicToneMapping;
		renderer.toneMappingExposure = 1.05;
		root.appendChild(renderer.domElement);

		const controls = new OrbitControls(camera, renderer.domElement);
		controls.enableDamping = true;
		controls.dampingFactor = 0.06;
		controls.target.set(0, 0, 0);
		controls.maxPolarAngle = Math.PI * 0.495;
		controls.minDistance = 0.35;
		controls.maxDistance = 4;

		const clock = new THREE.Clock();

		const uniforms = {
			uTime: { value: 0 },
			uWindDir: { value: new THREE.Vector2(1, 0) },
			uWindSpeed: { value: 20 },
			uAmp: { value: 1 },
			uMinLambda: { value: 0.1 },
			uPatch: { value: 10 },
			uLightDir: { value: new THREE.Vector3(0.35, 0.85, 0.35).normalize() },
			uCameraPos: { value: new THREE.Vector3() },
		};

		const vertexShader = /* glsl */ `
			uniform float uTime;
			uniform vec2 uWindDir;
			uniform float uWindSpeed;
			uniform float uAmp;
			uniform float uMinLambda;
			uniform float uPatch;

			varying vec3 vWorldPos;
			varying vec3 vViewPos;

			const float PI = 3.14159265359;
			const float G = 9.81;

			vec3 gerstner(vec3 p) {
				vec3 o = p;
				vec2 D = normalize(uWindDir);
				for (int i = 0; i < 4; i++) {
					float fi = float(i);
					float lambda = uMinLambda * pow(2.0, fi) * 0.35 + 0.15;
					float k = (2.0 * PI) / max(lambda, 0.02);
					float omega = sqrt(G * k);
					float spread = fi * 0.55;
					float cs = cos(spread);
					float sn = sin(spread);
					vec2 dir = vec2(D.x * cs - D.y * sn, D.x * sn + D.y * cs);
					float Q = 0.62;
					float weight = 1.0 / (1.0 + fi * 0.4);
					float A = uAmp * weight * 2.5;
					float phase = k * dot(dir, p.xz) - omega * uTime * (0.12 + uWindSpeed * 0.014);
					float c = cos(phase);
					float s = sin(phase);
					o.x += Q * A * dir.x * c;
					o.z += Q * A * dir.y * c;
					o.y += A * s;
				}
				return o;
			}

			void main() {
				float s = uPatch * 0.025;
				vec3 p = vec3(position.x * s, 0.0, position.y * s);
				vec3 w = gerstner(p);
				vec4 wp = modelMatrix * vec4(w, 1.0);
				vWorldPos = wp.xyz;
				vViewPos = (modelViewMatrix * vec4(w, 1.0)).xyz;
				gl_Position = projectionMatrix * modelViewMatrix * vec4(w, 1.0);
			}
		`;

		const fragmentShader = /* glsl */ `
			precision highp float;
			uniform vec3 uLightDir;
			uniform vec3 uCameraPos;
			varying vec3 vWorldPos;
			varying vec3 vViewPos;

			void main() {
				vec3 N = normalize(cross(dFdx(vWorldPos), dFdy(vWorldPos)));
				vec3 V = normalize(uCameraPos - vWorldPos);
				float NdotL = max(dot(N, normalize(uLightDir)), 0.0);
				float fres = pow(1.0 - max(dot(N, V), 0.0), 3.5);

				vec3 deep = vec3(0.02, 0.08, 0.18);
				vec3 shallow = vec3(0.06, 0.28, 0.42);
				float up = N.y * 0.5 + 0.5;
				vec3 base = mix(deep, shallow, up * 0.65 + NdotL * 0.35);

				vec3 sky = vec3(0.45, 0.55, 0.75);
				vec3 col = base + sky * fres * 0.55 + NdotL * vec3(0.12, 0.18, 0.22);

				gl_FragColor = vec4(col, 1.0);
			}
		`;

		const geo = new THREE.PlaneGeometry(1, 1, 160, 160);
		const mat = new THREE.ShaderMaterial({
			uniforms,
			vertexShader,
			fragmentShader,
			side: THREE.DoubleSide,
			defines: { USE_DERIVATIVES: '1' },
		});
		(mat.extensions as Record<string, boolean>).derivatives = true;

		const mesh = new THREE.Mesh(geo, mat);
		mesh.rotation.x = -Math.PI / 2;
		scene.add(mesh);

		const amb = new THREE.AmbientLight(0x6a7a9a, 0.35);
		scene.add(amb);
		const dir = new THREE.DirectionalLight(0xffffff, 0.55);
		dir.position.copy(uniforms.uLightDir.value.clone().multiplyScalar(20));
		scene.add(dir);

		let raf = 0;
		function animate() {
			raf = requestAnimationFrame(animate);
			const l = live;
			const rad = (l.windDirDeg * Math.PI) / 180;
			uniforms.uWindDir.value.set(Math.cos(rad), Math.sin(rad));
			uniforms.uWindSpeed.value = l.windSpeed;
			uniforms.uMinLambda.value = Math.max(0.02, l.shortestWavelength);
			uniforms.uPatch.value = Math.max(5, l.patchSize);

			const visAmp = Math.max(0.02, Math.min(8, l.amplitude * 3e5 + 0.08));
			uniforms.uAmp.value = visAmp;

			const t = l.time + (l.animatePreview ? clock.getElapsedTime() : 0);
			uniforms.uTime.value = t;
			uniforms.uCameraPos.value.copy(camera.position);

			controls.update();
			renderer.render(scene, camera);
		}
		animate();

		const ro = new ResizeObserver(() => {
			const w = root.clientWidth;
			const h = Math.max(220, root.clientHeight);
			camera.aspect = w / h;
			camera.updateProjectionMatrix();
			renderer.setSize(w, h);
		});
		ro.observe(root);

		cleanup = () => {
			cancelAnimationFrame(raf);
			ro.disconnect();
			controls.dispose();
			geo.dispose();
			mat.dispose();
			renderer.dispose();
			if (renderer.domElement.parentNode === root) {
				root.removeChild(renderer.domElement);
			}
		};
	});

	onDestroy(() => {
		cleanup?.();
	});
</script>

<div
	bind:this={container}
	class="relative w-full aspect-[4/3] rounded-lg border border-border bg-[#0a0e14] overflow-hidden"
>
	<p class="absolute left-2 top-2 z-10 text-[10px] text-muted-foreground pointer-events-none select-none">
		GPU Gerstner · orbit · {animatePreview ? 'live' : 'frozen'}
	</p>
</div>
