<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import { open } from '@tauri-apps/plugin-dialog';
	import { onMount, onDestroy } from 'svelte';	import { Button } from '$lib/components/ui';
	import {
		Card,
		CardContent,
		CardHeader,
		CardTitle,
		CardDescription,
	} from '$lib/components/ui';
	import Header from '$lib/components/Header.svelte';
	import C4DSetupModal from '$lib/components/C4DSetupModal.svelte';
	import WaterPreviewWebGL from '$lib/components/WaterPreviewWebGL.svelte';
	import SliderField from '$lib/components/SliderField.svelte';
	import ResolutionSlider from '$lib/components/ResolutionSlider.svelte';
	import { Loader2, Anchor, Send } from 'lucide-svelte';

	interface OceanBakeParams {
		resolution: number;
		patch_size: number;
		wind_speed: number;
		wind_direction_deg: number;
		amplitude: number;
		shortest_wavelength: number;
		time: number;
		seed: number;
	}

	interface OceanBakeResult {
		height_path: string;
		normal_path: string;
	}

	/** 4..11 → 16²..2048² */
	let resLog2 = $state(8);
	const resolution = $derived(1 << resLog2);

	let patchSize = $state(400);
	let windSpeed = $state(20);
	let windDir = $state(120);
	let amplitude = $state(0.00025);
	let shortestWavelength = $state(0.1);
	let time = $state(0);
	let seed = $state(12345);

	let c4dConnected = $state(false);
	let showC4DSetupModal = $state(false);
	let isBaking = $state(false);
	let isApplying = $state(false);
	let status = $state('Bake an ocean, then apply to the active C4D document.');
	let statusType = $state<'idle' | 'success' | 'error'>('idle');

	let lastBake: OceanBakeResult | null = $state(null);

	let animatePreview = $state(true);

	let connectionInterval: ReturnType<typeof setInterval> | null = null;

	async function pollConnection() {
		try {
			c4dConnected = await invoke<boolean>('check_bridge_connection');
		} catch {
			c4dConnected = false;
		}
	}

	onMount(() => {
		pollConnection();
		connectionInterval = setInterval(pollConnection, 3000);
	});

	onDestroy(() => {
		if (connectionInterval) clearInterval(connectionInterval);
	});

	async function bakeOcean() {
		isBaking = true;
		statusType = 'idle';
		status = 'Baking FFT ocean…';
		try {
			const params: OceanBakeParams = {
				resolution,
				patch_size: patchSize,
				wind_speed: windSpeed,
				wind_direction_deg: windDir,
				amplitude,
				shortest_wavelength: shortestWavelength,
				time,
				seed,
			};
			const result = (await invoke('bake_ocean', { params })) as OceanBakeResult;
			lastBake = result;
			status = `Baked: ${result.height_path}`;
			statusType = 'success';
		} catch (e) {
			status = String(e);
			statusType = 'error';
		} finally {
			isBaking = false;
		}
	}

	async function pickFolderAndBake() {
		const dir = await open({ directory: true, multiple: false });
		if (!dir || typeof dir !== 'string') return;
		isBaking = true;
		statusType = 'idle';
		status = 'Baking to folder…';
		try {
			const params: OceanBakeParams = {
				resolution,
				patch_size: patchSize,
				wind_speed: windSpeed,
				wind_direction_deg: windDir,
				amplitude,
				shortest_wavelength: shortestWavelength,
				time,
				seed,
			};
			const result = (await invoke('bake_ocean_to_path', {
				path: dir,
				params,
			})) as OceanBakeResult;
			lastBake = result;
			status = `Baked: ${result.height_path}`;
			statusType = 'success';
		} catch (e) {
			status = String(e);
			statusType = 'error';
		} finally {
			isBaking = false;
		}
	}

	async function applyToC4d() {
		if (!lastBake) {
			status = 'Bake first.';
			statusType = 'error';
			return;
		}
		isApplying = true;
		try {
			const res = (await invoke('apply_ocean_to_c4d', {
				heightPath: lastBake.height_path,
				normalPath: lastBake.normal_path,
				patchSize: patchSize,
			})) as { success: boolean; error?: string | null };
			if (res.success) {
				status = 'Applied to Cinema 4D.';
				statusType = 'success';
			} else {
				status = res.error || 'Apply failed';
				statusType = 'error';
			}
		} catch (e) {
			status = String(e);
			statusType = 'error';
		} finally {
			isApplying = false;
		}
	}
</script>

<div class="min-h-screen p-6 max-w-2xl mx-auto">
	<Header c4dConnected={c4dConnected} onOpenSetup={() => (showC4DSetupModal = true)} />

	<C4DSetupModal bind:open={showC4DSetupModal} onComplete={() => pollConnection()} />

	<div class="mb-4 space-y-2">
		<div class="flex items-center justify-between gap-3">
			<p class="text-xs text-muted-foreground">
				GPU preview (Gerstner) — drag to orbit; bake uses FFT ocean
			</p>
			<label class="flex items-center gap-2 text-xs text-muted-foreground cursor-pointer shrink-0">
				<input type="checkbox" bind:checked={animatePreview} class="rounded border-border" />
				Animate
			</label>
		</div>
		<WaterPreviewWebGL
			patchSize={patchSize}
			windSpeed={windSpeed}
			windDirDeg={windDir}
			amplitude={amplitude}
			shortestWavelength={shortestWavelength}
			time={time}
			animatePreview={animatePreview}
		/>
	</div>

	<Card class="border-border bg-card mb-4">
		<CardHeader>
			<CardTitle class="flex items-center gap-2">
				<Anchor class="w-5 h-5 text-primary" />
				Simulation
			</CardTitle>
			<CardDescription
				>Clean-room Tessendorf-style spectrum. Resolution must be a power of two.</CardDescription
			>
		</CardHeader>
		<CardContent class="space-y-4">
			<ResolutionSlider bind:resLog2 />

			<SliderField label="Patch size" unit="units" min={10} max={2000} step={1} bind:value={patchSize} />

			<SliderField label="Wind speed" min={0.5} max={80} step={0.5} bind:value={windSpeed} inputStep="0.5" />

			<SliderField label="Wind direction" unit="°" min={0} max={360} step={1} bind:value={windDir} />

			<SliderField
				label="Phillips amplitude"
				min={0.00001}
				max={0.01}
				step={0.00001}
				bind:value={amplitude}
				inputStep="0.00001"
			/>

			<SliderField
				label="Shortest wavelength damping"
				min={0.001}
				max={2}
				step={0.001}
				bind:value={shortestWavelength}
				inputStep="0.001"
			/>

			<SliderField label="Time" min={-10} max={10} step={0.05} bind:value={time} inputStep="0.05" />

			<SliderField label="Seed" min={0} max={9_999_999} step={1} bind:value={seed} />
		</CardContent>
	</Card>

	<div class="flex flex-col gap-2">
		<div class="flex gap-2">
			<Button class="flex-1 gap-2" onclick={bakeOcean} disabled={isBaking || isApplying}>
				{#if isBaking}
					<Loader2 class="w-4 h-4 animate-spin" />
				{:else}
					<Anchor class="w-4 h-4" />
				{/if}
				Bake (cache)
			</Button>
			<Button variant="secondary" class="flex-1" onclick={pickFolderAndBake} disabled={isBaking}>
				Bake to folder…
			</Button>
		</div>
		<Button class="w-full gap-2" onclick={applyToC4d} disabled={isApplying || !lastBake}>
			{#if isApplying}
				<Loader2 class="w-4 h-4 animate-spin" />
			{:else}
				<Send class="w-4 h-4" />
			{/if}
			Apply to Cinema 4D
		</Button>
	</div>

	<p
		class="mt-4 text-sm leading-relaxed {statusType === 'error'
			? 'text-destructive'
			: statusType === 'success'
				? 'text-success'
				: 'text-muted-foreground'}"
	>
		{status}
	</p>

	{#if lastBake}
		<p class="text-xs text-muted-foreground mt-2 break-all">
			Height: {lastBake.height_path}<br />
			Normal: {lastBake.normal_path}
		</p>
	{/if}
</div>
