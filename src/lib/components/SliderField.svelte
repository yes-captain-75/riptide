<script lang="ts">
	interface Props {
		label: string;
		min: number;
		max: number;
		step?: number;
		value: number;
		/** Optional suffix shown next to label (e.g. "°") */
		unit?: string;
		/** Decimal places for number input step hint */
		inputStep?: string;
	}

	let {
		label,
		min,
		max,
		step = 1,
		value = $bindable(),
		unit = '',
		inputStep,
	}: Props = $props();

	const stepStr = $derived(inputStep ?? (step < 1 ? String(step) : String(step)));

	function clamp(n: number) {
		if (!Number.isFinite(n)) return min;
		return Math.min(max, Math.max(min, n));
	}

	function onRangeInput(e: Event) {
		const v = parseFloat((e.currentTarget as HTMLInputElement).value);
		value = clamp(v);
	}

	function onNumberInput(e: Event) {
		const raw = (e.currentTarget as HTMLInputElement).value;
		const v = parseFloat(raw);
		if (!Number.isFinite(v)) return;
		value = clamp(v);
	}
</script>

<div class="space-y-1.5">
	<div class="flex justify-between gap-2 items-baseline">
		<span class="text-xs text-muted-foreground">{label}{unit ? ` ${unit}` : ''}</span>
		<span class="text-[10px] text-muted-foreground/80 tabular-nums">{min}–{max}</span>
	</div>
	<div class="flex gap-3 items-center">
		<input
			type="range"
			class="flex-1 min-w-0 h-2 rounded-full bg-muted accent-[#9b8ec4] cursor-pointer
				appearance-none
				[&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:h-3.5
				[&::-webkit-slider-thumb]:w-3.5 [&::-webkit-slider-thumb]:rounded-full
				[&::-webkit-slider-thumb]:bg-primary [&::-webkit-slider-thumb]:shadow-md
				[&::-webkit-slider-thumb]:border [&::-webkit-slider-thumb]:border-border"
			{min}
			{max}
			{step}
			{value}
			oninput={onRangeInput}
		/>
		<input
			type="number"
			class="border-input bg-background ring-offset-background selection:bg-primary/30 flex h-9 w-[5.25rem] shrink-0 rounded-md border px-2 text-sm tabular-nums outline-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px]"
			min={min}
			max={max}
			step={stepStr}
			{value}
			oninput={onNumberInput}
		/>
	</div>
</div>
