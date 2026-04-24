<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import {
		Dialog,
		DialogContent,
		DialogHeader,
		DialogTitle,
	} from '$lib/components/ui';
	import { Button } from '$lib/components/ui';
	import { CheckCircle, AlertCircle, Loader2, RefreshCw } from 'lucide-svelte';

	interface Props {
		open: boolean;
		onComplete: () => void;
		onSkip?: () => void;
	}

	let { open = $bindable(), onComplete, onSkip }: Props = $props();

	interface C4DInstallation {
		name: string;
		version: string;
		year: number;
		scripts_path: string;
		installed_bridge_version: string | null;
	}

	let installations = $state<C4DInstallation[]>([]);
	let selectedPath = $state('');
	let isDetecting = $state(false);
	let isInstalling = $state(false);
	let isUpdatingAll = $state(false);
	let error = $state('');
	let success = $state('');
	let step = $state<'detect' | 'select' | 'complete'>('detect');
	let updateResults = $state<any>(null);

	async function detectInstallations() {
		isDetecting = true;
		error = '';

		try {
			const result = (await invoke(
				'detect_c4d_installations'
			)) as C4DInstallation[];
			installations = result;

			if (result.length > 0) {
				// Auto-select newest version
				selectedPath = result[0].scripts_path;
				step = 'select';
			} else {
				error = 'No Cinema 4D installations found';
			}
		} catch (err) {
			error = String(err);
		} finally {
			isDetecting = false;
		}
	}

	async function installBridge() {
		if (!selectedPath) return;

		isInstalling = true;
		error = '';
		success = '';

		try {
			const result = (await invoke('auto_install_bridge', {
				scriptsPath: selectedPath,
			})) as { success: boolean; message?: string; error?: string };

			if (result.success) {
				success = result.message || 'Bridge installed successfully!';
				step = 'complete';
			} else {
				error = result.error || 'Installation failed';
			}
		} catch (err) {
			error = String(err);
		} finally {
			isInstalling = false;
		}
	}

	async function updateAllBridges() {
		isUpdatingAll = true;
		error = '';
		success = '';

		try {
			const result = (await invoke('update_all_bridges')) as any;
			updateResults = result;
			const n = result.success;
			success = result.errors === 0
				? `Bridge ${result.version} installed to ${n} installation${n !== 1 ? 's' : ''}.`
				: `Installed to ${n}, failed on ${result.errors}.`;
			step = 'complete';
		} catch (err) {
			error = String(err);
		} finally {
			isUpdatingAll = false;
		}
	}

	// Auto-detect on mount
	$effect(() => {
		if (open && step === 'detect') {
			detectInstallations();
		}
	});
</script>

<Dialog bind:open>
	<DialogContent
		class="bg-secondary border-border w-full max-w-5xl max-h-[85vh] flex flex-col"
	>
		<DialogHeader>
			<DialogTitle class="text-2xl font-semibold">
				Cinema 4D Bridge Setup
			</DialogTitle>
		</DialogHeader>

		<div class="space-y-6 pt-4 overflow-y-auto flex-1 min-h-0">
			{#if step === 'detect'}
				<!-- Detecting -->
				<div class="flex flex-col items-center justify-center py-12 space-y-4">
					{#if isDetecting}
						<Loader2 class="w-16 h-16 text-primary animate-spin" />
						<p class="text-lg text-muted-foreground">
							Searching for Cinema 4D installations...
						</p>
					{:else if error}
						<AlertCircle class="w-16 h-16 text-destructive" />
						<p class="text-lg text-destructive">{error}</p>
						<Button onclick={detectInstallations} class="gap-2">
							<RefreshCw class="w-4 h-4" />
							Try Again
						</Button>
					{/if}
				</div>
			{:else if step === 'select'}
				<!-- Select Installation -->
				<div class="space-y-4 max-h-[50vh] overflow-y-auto pr-2">
					<p class="text-muted-foreground">
						Found {installations.length} Cinema 4D
						{installations.length === 1 ? 'installation' : 'installations'}.
						Select where to install the bridge plugin:
					</p>

					<div class="space-y-2">
						{#each installations as inst}
							<button
								onclick={() => (selectedPath = inst.scripts_path)}
								class="w-full flex items-center gap-4 p-4 rounded-lg border-2 transition-all text-left {selectedPath ===
								inst.scripts_path
									? 'border-primary bg-primary/10'
									: 'border-border bg-background hover:border-primary/50'}"
							>
								<div
									class="w-6 h-6 rounded-full border-2 flex items-center justify-center shrink-0 {selectedPath ===
									inst.scripts_path
										? 'border-primary bg-primary'
										: 'border-muted-foreground'}"
								>
									{#if selectedPath === inst.scripts_path}
										<div class="w-3 h-3 rounded-full bg-white"></div>
									{/if}
								</div>

								<div class="flex-1 min-w-0">
									<div class="font-semibold text-foreground">
										{inst.version}
									</div>
									<div class="text-sm text-muted-foreground truncate">
										{inst.scripts_path}
									</div>
									{#if inst.installed_bridge_version}
										<div
											class="text-xs text-success mt-1 flex items-center gap-1"
										>
											<CheckCircle class="w-3 h-3" />
											Bridge {inst.installed_bridge_version} installed
										</div>
									{:else}
										<div class="text-xs text-destructive mt-1">
											Bridge not installed
										</div>
									{/if}
								</div>
							</button>
						{/each}
					</div>

					{#if error}
						<div
							class="flex items-center gap-2 p-3 bg-destructive/10 border border-destructive/30 rounded-md"
						>
							<AlertCircle class="w-5 h-5 text-destructive shrink-0" />
							<p class="text-sm text-destructive">{error}</p>
						</div>
					{/if}
				</div>

				<div class="flex gap-3 pt-4 border-t border-border shrink-0">
			{#if installations.length > 1}
					<Button
						onclick={updateAllBridges}
						disabled={isUpdatingAll || isInstalling}
						variant="outline"
						class="flex-1 gap-2"
					>
						{#if isUpdatingAll}
							<Loader2 class="w-4 h-4 animate-spin" />
							Installing All...
						{:else}
							<RefreshCw class="w-4 h-4" />
							Update All ({installations.length})
						{/if}
					</Button>
				{/if}
					{#if onSkip}
						<Button onclick={onSkip} variant="secondary" class="flex-1">
							Skip for Now
						</Button>
					{/if}
					<Button
						onclick={installBridge}
						disabled={!selectedPath || isInstalling || isUpdatingAll}
						class="flex-1 gap-2"
					>
						{#if isInstalling}
							<Loader2 class="w-4 h-4 animate-spin" />
							Installing...
						{:else}
							Install to Selected
						{/if}
					</Button>
				</div>
			{:else if step === 'complete'}
				<!-- Complete -->
				<div class="flex flex-col items-center justify-center py-12 space-y-4">
					<div
						class="w-20 h-20 bg-success/20 rounded-full flex items-center justify-center"
					>
						<CheckCircle class="w-12 h-12 text-success" />
					</div>
					<div class="text-center space-y-2">
						<p class="text-xl font-semibold text-foreground">Setup Complete!</p>
						<p class="text-sm text-muted-foreground max-w-md">
							{success}
						</p>
					</div>

					{#if updateResults && updateResults.results.length > 0}
						<div class="w-full max-w-md space-y-2">
							<p class="text-xs font-medium text-muted-foreground text-center">
								Updated Installations:
							</p>
							{#each updateResults.results as result}
								<div
									class="flex items-center gap-2 px-3 py-2 bg-muted/30 rounded text-xs"
								>
									{#if result.success}
										<CheckCircle class="w-3 h-3 text-success shrink-0" />
										<span class="flex-1">{result.name}</span>
										<span class="text-muted-foreground"
											>{result.old_version || 'not installed'} → {result.new_version}</span
										>
									{:else}
										<AlertCircle class="w-3 h-3 text-destructive shrink-0" />
										<span class="flex-1">{result.name}</span>
										<span class="text-destructive text-xs">Failed</span>
									{/if}
								</div>
							{/each}
						</div>
					{/if}

				<div class="bg-muted/30 rounded-lg p-4 max-w-md">
					<p class="text-sm text-muted-foreground text-center">
						<strong>Restart Cinema 4D</strong> — the bridge will connect automatically from now on. No manual steps needed.
					</p>
				</div>

					<!-- Close Button -->
					<Button onclick={() => onComplete()} size="lg" class="px-8">
						Close
					</Button>
				</div>
			{/if}
		</div>
	</DialogContent>
</Dialog>
