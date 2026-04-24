<script lang="ts">
	import { cn } from '$lib/utils';
	import { type VariantProps, tv } from 'tailwind-variants';

	const buttonVariants = tv({
		base: 'inline-flex items-center justify-center whitespace-nowrap rounded-md text-sm font-medium ring-offset-background transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50',
		variants: {
			variant: {
				default:
					'bg-primary text-primary-foreground hover:bg-primary/90 cursor-pointer hover:scale-105',
				destructive:
					'bg-destructive text-destructive-foreground hover:bg-destructive/90 hover:scale-105 hover:shadow-lg hover:shadow-destructive/15 active:scale-95 disabled:hover:scale-100 disabled:cursor-not-allowed',
				outline:
					'border border-border bg-transparent text-foreground hover:bg-muted hover:border-primary cursor-pointer hover:text-primary',
				secondary:
					'bg-primary/50 text-secondary-foreground border border-primary cursor-pointer hover:bg-primary hover:text-foreground',
				ghost: 'hover:bg-muted hover:text-primary',
				link: 'text-primary underline-offset-4 hover:underline hover:text-primary/80',
			},
			size: {
				default: 'h-10 px-4 py-2',
				sm: 'h-9 rounded-md px-3',
				lg: 'h-11 rounded-md px-8',
				icon: 'h-10 w-10',
			},
		},
		defaultVariants: {
			variant: 'default',
			size: 'default',
		},
	});

	export let variant: VariantProps<typeof buttonVariants>['variant'] =
		'default';
	export let size: VariantProps<typeof buttonVariants>['size'] = 'default';
	export let disabled: boolean = false;

	let className: string = '';
	export { className as class };
</script>

<button
	class={cn(buttonVariants({ variant, size, className }))}
	{disabled}
	on:click
	{...$$restProps}
>
	<slot />
</button>
