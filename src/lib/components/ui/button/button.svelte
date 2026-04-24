<script lang="ts" module>
	import { cn, type WithElementRef } from '$lib/utils.js';
	import type {
		HTMLAnchorAttributes,
		HTMLButtonAttributes,
	} from 'svelte/elements';
	import { type VariantProps, tv } from 'tailwind-variants';

	export const buttonVariants = tv({
		base: '',
		variants: {
			variant: {
				default:
					'bg-primary text-primary-foreground border-0 transition-all duration-200 cursor-pointer hover:bg-primary/90 hover:scale-105 hover:shadow-lg hover:shadow-primary/25 active:scale-95 disabled:hover:scale-100 disabled:cursor-not-allowed disabled:opacity-50',
				destructive:
					'bg-destructive text-destructive-foreground border-0 transition-all duration-200 cursor-pointer hover:bg-destructive/90 hover:scale-105 hover:shadow-lg hover:shadow-destructive/25 active:scale-95 disabled:hover:scale-100 disabled:cursor-not-allowed disabled:opacity-50',
				outline:
					'bg-transparent border-2 border-border text-foreground transition-all duration-200 cursor-pointer hover:bg-muted hover:border-primary hover:text-primary hover:scale-105 hover:shadow-lg hover:shadow-primary/15 active:scale-95 disabled:hover:scale-100 disabled:cursor-not-allowed disabled:opacity-50',
				secondary:
					'bg-secondary text-secondary-foreground border-0 transition-all duration-200 cursor-pointer hover:bg-muted hover:text-foreground hover:scale-105 hover:shadow-lg hover:shadow-primary/20 active:scale-95 disabled:hover:scale-100 disabled:cursor-not-allowed disabled:opacity-50',
				ghost:
					'bg-transparent text-foreground border-0 transition-all duration-200 cursor-pointer hover:bg-muted hover:text-primary hover:scale-105 hover:shadow-lg hover:shadow-primary/15 active:scale-95 disabled:hover:scale-100 disabled:cursor-not-allowed disabled:opacity-50',
				link: 'text-muted-foreground border-0 transition-all duration-200 cursor-pointer underline-offset-4 hover:underline hover:text-primary disabled:cursor-not-allowed disabled:opacity-50',
			},
			size: {
				default: 'h-9 px-4 py-2 has-[>svg]:px-3',
				sm: 'h-8 gap-1.5 rounded-md px-3 has-[>svg]:px-2.5',
				lg: 'h-10 rounded-md px-6 has-[>svg]:px-4',
				icon: 'size-9',
			},
		},
		defaultVariants: {
			variant: 'default',
			size: 'default',
		},
	});

	export type ButtonVariant = VariantProps<typeof buttonVariants>['variant'];
	export type ButtonSize = VariantProps<typeof buttonVariants>['size'];

	export type ButtonProps = WithElementRef<HTMLButtonAttributes> &
		WithElementRef<HTMLAnchorAttributes> & {
			variant?: ButtonVariant;
			size?: ButtonSize;
		};
</script>

<script lang="ts">
	let {
		class: className,
		variant = 'default',
		size = 'default',
		ref = $bindable(null),
		href = undefined,
		type = 'button',
		disabled,
		children,
		...restProps
	}: ButtonProps = $props();
</script>

{#if href}
	<a
		bind:this={ref}
		data-slot="button"
		class={cn(buttonVariants({ variant, size }), className)}
		href={disabled ? undefined : href}
		aria-disabled={disabled}
		role={disabled ? 'link' : undefined}
		tabindex={disabled ? -1 : undefined}
		{...restProps}
	>
		{@render children?.()}
	</a>
{:else}
	<button
		bind:this={ref}
		data-slot="button"
		class={cn(buttonVariants({ variant, size }), className)}
		{type}
		{disabled}
		{...restProps}
	>
		{@render children?.()}
	</button>
{/if}
