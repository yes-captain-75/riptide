<script lang="ts">
	import { HelpCircle, BookOpen, Info } from 'lucide-svelte';
	import {
		Button,
		Dialog,
		DialogContent,
		DialogHeader,
		DialogTitle,
	} from '$lib/components/ui';
	import { getVersion } from '@tauri-apps/api/app';
	import { openUrl } from '@tauri-apps/plugin-opener';

	interface Props {
		appName: string;
		docsUrl: string;
		websiteUrl: string;
		copyrightName: string;
	}

	let { appName, docsUrl, websiteUrl, copyrightName }: Props = $props();

	let showHelpDropdown = $state(false);
	let showAboutModal = $state(false);
	let appVersion = $state('...');

	getVersion().then((version) => {
		appVersion = version;
	});
</script>

<div class="relative">
	<Button
		variant="ghost"
		size="sm"
		class="p-2 hover:bg-muted text-muted-foreground hover:text-primary transition-colors"
		onclick={() => (showHelpDropdown = !showHelpDropdown)}
		title="Help & Documentation"
	>
		<HelpCircle class="w-5 h-5" />
	</Button>

	{#if showHelpDropdown}
		<div
			class="absolute right-0 top-full mt-2 w-44 bg-secondary border border-border rounded-lg shadow-lg z-50"
		>
			<div class="p-2">
				<button
					onclick={() => {
						openUrl(docsUrl);
						showHelpDropdown = false;
					}}
					class="w-full flex items-center gap-3 px-3 py-2 text-sm text-left text-foreground hover:text-primary hover:bg-muted rounded-md transition-colors"
				>
					<BookOpen class="w-4 h-4 shrink-0" />
					<span>Online Docs</span>
				</button>

				<button
					onclick={() => {
						showAboutModal = true;
						showHelpDropdown = false;
					}}
					class="w-full flex items-center gap-3 px-3 py-2 text-sm text-left text-foreground hover:text-primary hover:bg-muted rounded-md transition-colors"
				>
					<Info class="w-4 h-4 shrink-0" />
					<span>About</span>
				</button>
			</div>
		</div>
	{/if}
</div>

{#if showHelpDropdown}
	<button
		type="button"
		aria-label="Close help menu"
		class="fixed inset-0 z-40"
		onclick={() => (showHelpDropdown = false)}
	></button>
{/if}

<Dialog open={showAboutModal} onOpenChange={(open) => (showAboutModal = open)}>
	<DialogContent class="bg-secondary border-border w-full max-w-md">
		<DialogHeader>
			<DialogTitle class="text-xl flex items-center gap-2">
				<Info class="w-5 h-5" />
				About {appName}
			</DialogTitle>
		</DialogHeader>

		<div class="space-y-4 text-sm text-foreground">
			<div class="space-y-1">
				<div class="font-semibold text-base">{appName}</div>
				<div class="text-muted-foreground">Version {appVersion}</div>
			</div>

			<div class="text-muted-foreground">
				© {new Date().getFullYear()}
				{copyrightName}. All rights reserved.
			</div>

			<a
				href={websiteUrl}
				target="_blank"
				rel="noopener noreferrer"
				class="inline-flex items-center gap-2 text-primary hover:text-primary/80 underline"
			>
				{websiteUrl.replace('https://', '').replace('http://', '')}
			</a>
		</div>

		<div class="flex justify-end pt-2">
			<Button variant="outline" onclick={() => (showAboutModal = false)}>
				Close
			</Button>
		</div>
	</DialogContent>
</Dialog>
