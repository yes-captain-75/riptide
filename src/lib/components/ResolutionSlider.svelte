<script lang="ts">
	/** log2(grid size), 4..11 → 16..2048 */
	interface Props {
		resLog2: number;
	}

	let { resLog2 = $bindable() }: Props = $props();

	const minL = 4;
	const maxL = 11;

	const resolution = $derived(1 << resLog2);

	function clampL(n: number) {
		return Math.min(maxL, Math.max(minL, Math.round(n)));
	}

	function setFromResolution(n: number) {
		const c = Math.max(16, Math.min(2048, n));
		const p = Math.round(Math.log2(c));
		resLog2 = clampL(p);
	}

	function onRange(e: Event) {
		resLog2 = clampL(parseInt((e.currentTarget as HTMLInputElement).value, 10));
	}

	function onNumber(e: Event) {
		const v = parseInt((e.currentTarget as HTMLInputElement).value, 10);
		if (!Number.isFinite(v)) return;
		setFromResolution(v);
	}
</script>

<div class="space-y-1.5">
	<div class="flex justify-between gap-2 items-baseline">
		<span class="text-xs text-muted-foreground">Resolution (grid)</span>
		<span class="text-xs text-primary font-medium tabular-nums">{resolution}²</span>
	</div>
	<div class="flex gap-3 items-center">
		<input
			type="range"
			class="flex-1 min-w-0 h-2 rounded-full bg-muted accent-[#9b8ec4] cursor-pointer appearance-none
				[&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:h-3.5
				[&::-webkit-slider-thumb]:w-3.5 [&::-webkit-slider-thumb]:rounded-full
				[&::-webkit-slider-thumb]:bg-primary [&::-webkit-slider-thumb]:shadow-md
				[&::-webkit-slider-thumb]:border [&::-webkit-slider-thumb]:border-border"
			min={minL}
			max={maxL}
			step={1}
			value={resLog2}
			oninput={onRange}
		/>
		<input
			type="number"
			class="border-input bg-background ring-offset-background selection:bg-primary/30 flex h-9 w-[5.25rem] shrink-0 rounded-md border px-2 text-sm tabular-nums outline-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px]"
			min={16}
			max={2048}
			step={1}
			value={resolution}
			oninput={onNumber}
		/>
	</div>
	<p class="text-[10px] text-muted-foreground/90">Power of two — drag slider for fast preview.</p>
</div>
