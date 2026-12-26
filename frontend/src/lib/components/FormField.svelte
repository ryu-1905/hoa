<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';

	interface Props extends Omit<HTMLInputAttributes, 'value' | 'type'> {
		id: string;
		label: string;
		type?: 'text' | 'email' | 'password' | 'search' | 'tel' | 'url' | 'number' | 'date';
		value?: string;
		error?: string;
		showError?: boolean;
		passwordToggle?: boolean;
	}

	let {
		id,
		label,
		type = 'text',
		value = $bindable(''),
		error = '',
		showError = false,
		passwordToggle = false,
		class: className = '',
		...rest
	}: Props = $props();

	let revealed = $state(false);
	const isPassword = $derived(type === 'password');
	const inputType = $derived(isPassword && passwordToggle && revealed ? 'text' : type);
	const hasError = $derived(showError && Boolean(error));
	const errorId = $derived(`${id}-error`);
</script>

<div class={['field', className]}>
	<label for={id}>{label}</label>
	<div class={['input-wrap', isPassword && passwordToggle && 'has-action']}>
		<input
			{id}
			type={inputType}
			bind:value
			aria-invalid={hasError}
			aria-describedby={hasError ? errorId : undefined}
			{...rest}
		/>
		{#if isPassword && passwordToggle}
			<button
				type="button"
				class="toggle-password"
				onclick={() => (revealed = !revealed)}
				aria-label={revealed ? 'Ẩn mật khẩu' : 'Hiện mật khẩu'}
				aria-pressed={revealed}
			>
				{#if revealed}
					<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
						<path
							d="M3 3l18 18M10.58 10.58a2 2 0 002.84 2.84M9.88 5.09A9.77 9.77 0 0112 4.8c5.2 0 9.4 4.1 10 7.2-.26 1.38-1.15 2.98-2.55 4.35M6.1 6.1C3.92 7.52 2.42 9.69 2 12c.6 3.1 4.8 7.2 10 7.2 1.72 0 3.33-.44 4.74-1.2"
							stroke-linecap="round"
							stroke-linejoin="round"
						/>
					</svg>
				{:else}
					<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
						<path
							d="M2 12s3.8-7 10-7 10 7 10 7-3.8 7-10 7-10-7-10-7z"
							stroke-linecap="round"
							stroke-linejoin="round"
						/>
						<circle cx="12" cy="12" r="3" />
					</svg>
				{/if}
			</button>
		{/if}
	</div>
	{#if hasError}
		<p id={errorId} class="field-error">{error}</p>
	{/if}
</div>

<style>
	.field {
		display: flex;
		flex-direction: column;
		gap: 0.42rem;
	}

	.field label {
		font-size: 0.875rem;
		font-weight: 600;
		color: var(--text-primary);
	}

	.input-wrap {
		position: relative;
		display: flex;
		align-items: center;
	}

	.field input {
		width: 100%;
		min-height: 46px;
		padding: 0.7rem 0.9rem;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-md);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.95rem;
		transition:
			border-color 140ms ease,
			box-shadow 140ms ease;
	}

	.input-wrap.has-action input {
		padding-right: 3rem;
	}

	.field input::placeholder {
		color: var(--text-muted);
	}

	.field input:focus {
		outline: none;
		border-color: var(--accent);
		box-shadow: 0 0 0 3.5px var(--accent-soft);
	}

	.field input[aria-invalid='true'] {
		border-color: var(--danger);
	}

	.field input[aria-invalid='true']:focus {
		box-shadow: 0 0 0 3.5px rgba(248, 113, 113, 0.18);
	}

	.toggle-password {
		position: absolute;
		right: 0.4rem;
		width: 38px;
		height: 38px;
		display: grid;
		place-items: center;
		border: none;
		border-radius: 8px;
		background: transparent;
		color: var(--text-secondary);
		cursor: pointer;
		transition:
			background-color 140ms ease,
			color 140ms ease;
	}

	.toggle-password:hover {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	.toggle-password:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 1px;
	}

	.toggle-password svg {
		width: 19px;
		height: 19px;
	}

	.field-error {
		margin: 0;
		font-size: 0.8125rem;
		color: var(--danger);
	}

	@media (prefers-reduced-motion: reduce) {
		.field input,
		.toggle-password {
			transition: none;
		}
	}
</style>
