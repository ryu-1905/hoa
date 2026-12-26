<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';

	interface Props extends HTMLButtonAttributes {
		variant?: 'primary' | 'secondary' | 'ghost' | 'danger' | 'link' | 'danger-link';
		size?: 'sm' | 'md';
		href?: string;
		loading?: boolean;
		fullWidth?: boolean;
		children: Snippet;
	}

	let {
		variant = 'primary',
		size = 'md',
		href,
		loading = false,
		fullWidth = false,
		disabled = false,
		type = 'button',
		class: className = '',
		children,
		...rest
	}: Props = $props();
</script>

{#if href}
	<!-- eslint-disable svelte/no-navigation-without-resolve -- href is resolved by caller -->
	<a
		{href}
		class={['btn', `btn-${variant}`, `btn-${size}`, fullWidth && 'btn-full', className]}
		aria-label={rest['aria-label']}
		title={rest.title}
	>
		{@render children()}
	</a>
	<!-- eslint-enable svelte/no-navigation-without-resolve -->
{:else}
	<button
		{type}
		class={['btn', `btn-${variant}`, `btn-${size}`, fullWidth && 'btn-full', className]}
		disabled={disabled || loading}
		aria-busy={loading || undefined}
		{...rest}
	>
		{#if loading}
			<span class="spinner" aria-hidden="true"></span>
		{/if}
		{@render children()}
	</button>
{/if}

<style>
	.btn {
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		font-weight: 600;
		text-decoration: none;
		cursor: pointer;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.55rem;
		transition:
			background-color 140ms ease,
			border-color 140ms ease,
			transform 100ms ease,
			opacity 140ms ease;
	}

	.btn-md {
		min-height: 46px;
		padding: 0.7rem 1.15rem;
		font-size: 0.95rem;
	}

	.btn-sm {
		min-height: 36px;
		padding: 0.42rem 0.85rem;
		font-size: 0.86rem;
	}

	.btn-full {
		width: 100%;
	}

	.btn-primary {
		background: var(--accent);
		color: #fff;
	}

	.btn-primary:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.btn-secondary {
		background: var(--bg-input);
		border-color: var(--border-strong);
		color: var(--text-primary);
	}

	.btn-secondary:hover:not(:disabled) {
		background: var(--bg-hover);
	}

	.btn-ghost {
		background: transparent;
		color: var(--text-secondary);
	}

	.btn-ghost:hover:not(:disabled) {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	.btn-danger {
		background: #dc2626;
		color: #fff;
	}

	.btn-danger:hover:not(:disabled) {
		background: #b91c1c;
	}

	.btn-link,
	.btn-danger-link {
		min-height: auto;
		padding: 0.2rem 0.1rem;
		border: none;
		background: transparent;
		font-size: 0.86rem;
		font-weight: 600;
		text-decoration: none;
	}

	.btn-link {
		color: #a5b4fc;
	}

	.btn-danger-link {
		color: var(--danger);
	}

	.btn-link:hover:not(:disabled),
	.btn-danger-link:hover:not(:disabled) {
		text-decoration: underline;
	}

	.btn:active:not(:disabled) {
		transform: translateY(1px);
	}

	.btn:focus-visible {
		outline: 3px solid var(--accent-soft);
		outline-offset: 2px;
	}

	.btn:disabled {
		opacity: 0.65;
		cursor: not-allowed;
	}

	.spinner {
		width: 16px;
		height: 16px;
		border: 2px solid rgba(255, 255, 255, 0.32);
		border-top-color: currentColor;
		border-radius: 50%;
		animation: spin 0.7s linear infinite;
	}

	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.btn {
			transition: none;
		}
		.spinner {
			animation-duration: 1.8s;
		}
	}
</style>
