<script lang="ts">
	export interface SelectOption {
		value: string;
		label: string;
	}

	interface Props {
		id: string;
		label: string;
		name?: string;
		value?: string;
		options: SelectOption[];
		disabled?: boolean;
		required?: boolean;
		onchange?: (event: Event & { currentTarget: HTMLSelectElement }) => void;
		class?: string;
	}

	let {
		id,
		label,
		name,
		value = $bindable(''),
		options,
		disabled = false,
		required = false,
		onchange,
		class: className = ''
	}: Props = $props();
</script>

<div class={['select-field', className]}>
	<label for={id}>{label}</label>
	<select {id} {name} bind:value {disabled} {required} {onchange}>
		{#each options as opt (opt.value)}
			<option value={opt.value}>{opt.label}</option>
		{/each}
	</select>
</div>

<style>
	.select-field {
		display: flex;
		flex-direction: column;
		gap: 0.42rem;
	}

	.select-field label {
		font-size: 0.875rem;
		font-weight: 600;
		color: var(--text-primary);
	}

	.select-field select {
		width: 100%;
		min-height: 46px;
		padding: 0.7rem 0.9rem;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-md);
		background: var(--bg-input);
		color: var(--text-primary);
		font: inherit;
		font-size: 0.95rem;
		transition:
			border-color 140ms ease,
			box-shadow 140ms ease;
	}

	.select-field select:focus {
		outline: none;
		border-color: var(--accent);
		box-shadow: 0 0 0 3.5px var(--accent-soft);
	}

	.select-field select:disabled {
		opacity: 0.65;
		cursor: not-allowed;
	}

	@media (prefers-reduced-motion: reduce) {
		.select-field select {
			transition: none;
		}
	}
</style>
