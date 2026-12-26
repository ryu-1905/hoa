<script lang="ts">
	export interface FilterChipOption {
		value: string;
		label: string;
	}

	interface Props {
		options: FilterChipOption[];
		value: string;
		ariaLabel: string;
		onSelect: (value: string) => void;
		class?: string;
	}

	let { options, value, ariaLabel, onSelect, class: className = '' }: Props = $props();
</script>

<div class={['chip-row', className]} role="group" aria-label={ariaLabel}>
	{#each options as opt (opt.value)}
		<button
			type="button"
			class={['chip', value === opt.value && 'active']}
			aria-pressed={value === opt.value}
			onclick={() => onSelect(opt.value)}
		>
			{opt.label}
		</button>
	{/each}
</div>

<style>
	.chip-row {
		display: flex;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.chip {
		min-height: 34px;
		padding: 0.35rem 0.78rem;
		border-radius: 999px;
		border: 1px solid var(--border-subtle);
		background: var(--bg-input);
		color: var(--text-secondary);
		font-size: 0.82rem;
		font-weight: 500;
		cursor: pointer;
		transition:
			background-color 140ms ease,
			color 140ms ease,
			border-color 140ms ease;
	}

	.chip:hover:not(.active) {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	.chip.active {
		background: var(--accent);
		border-color: var(--accent);
		color: #fff;
		font-weight: 600;
	}

	.chip:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media (prefers-reduced-motion: reduce) {
		.chip {
			transition: none;
		}
	}
</style>
