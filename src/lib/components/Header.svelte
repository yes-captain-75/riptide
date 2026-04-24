<script lang="ts">
	import { Settings, Waves } from 'lucide-svelte';
	import { Button } from '$lib/components/ui';
	import HelpMenu from './HelpMenu.svelte';

	interface Props {
		c4dConnected: boolean;
		onOpenSetup?: () => void;
	}

	let { c4dConnected, onOpenSetup }: Props = $props();

	let showSettingsDropdown = $state(false);
</script>

<header class="flex justify-between items-start mb-6 gap-2 overflow-visible">
	<div class="min-w-0 shrink">
		<div class="flex items-center gap-3 p-2 -m-2">
			<Waves class="w-14 h-14 text-primary logo-glow" strokeWidth={1.25} />
			<div>
				<h1 class="text-3xl font-semibold tracking-tight purple-glow m-0">Riptide</h1>
				<p class="text-muted-foreground text-xs font-light m-0 tracking-widest uppercase">
					FFT ocean → Cinema 4D
				</p>
			</div>
		</div>
	</div>

	<div class="flex items-center gap-1 shrink-0">
		<div
			class="flex items-center gap-1.5 bg-secondary px-2 py-1.5 rounded-lg border text-xs font-medium transition-all duration-200 whitespace-nowrap
				{c4dConnected
				? 'border-success/70 text-success/70 shadow-success/20 shadow-[0_0_10px]'
				: 'border-destructive/30 text-destructive'}"
		>
			<div
				class="w-2 h-2 rounded-full shrink-0 transition-colors duration-200
					{c4dConnected ? 'bg-success success-dot-glow' : 'bg-destructive'}"
			></div>
			<span class="tracking-wide">{c4dConnected ? 'C4D Connected' : 'C4D Disconnected'}</span>
		</div>

		<HelpMenu
			appName="Riptide"
			docsUrl="https://keyframeordie.com"
			websiteUrl="https://keyframeordie.com"
			copyrightName="Keyframe or Die"
		/>

		<div class="relative">
			<Button
				variant="ghost"
				size="sm"
				class="p-2 hover:bg-muted text-muted-foreground hover:text-primary transition-colors"
				onclick={() => (showSettingsDropdown = !showSettingsDropdown)}
				title="Bridge setup"
			>
				<Settings class="w-5 h-5" />
			</Button>

			{#if showSettingsDropdown}
				<div
					class="absolute right-0 top-full mt-2 w-56 bg-secondary border border-border rounded-lg shadow-lg z-50"
				>
					<div class="p-2">
						<button
							type="button"
							onclick={() => {
								onOpenSetup?.();
								showSettingsDropdown = false;
							}}
							class="w-full flex items-center gap-3 px-3 py-2 text-sm text-left text-foreground hover:text-primary hover:bg-muted rounded-md transition-colors"
						>
							<span>Cinema 4D bridge setup</span>
						</button>
					</div>
				</div>
			{/if}
		</div>
	</div>
</header>
