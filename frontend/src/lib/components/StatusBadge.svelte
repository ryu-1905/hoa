<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		variant?: 'danger' | 'warning' | 'success' | 'neutral';
		children: Snippet;
	}

	let { variant = 'neutral', children }: Props = $props();
</script>

<span class={['status-badge', `badge-${variant}`]}>
	{@render children()}
</span>

<style>
	.status-badge {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.2rem 0.55rem;
		border-radius: 999px;
		font-size: 0.76rem;
		font-weight: 600;
		line-height: 1.25;
		border: 1px solid transparent;
		white-space: nowrap;
	}

	.badge-danger {
		background: var(--danger-bg);
		border-color: var(--danger-border);
		color: var(--danger);
	}

	.badge-warning {
		background: rgba(245, 158, 11, 0.14);
		border-color: rgba(251, 191, 36, 0.35);
		color: #fcd34d;
	}

	.badge-success {
		background: var(--success-bg);
		border-color: var(--success-border);
		color: var(--success-text);
	}

	.badge-neutral {
		background: rgba(148, 163, 184, 0.12);
		border-color: var(--border-subtle);
		color: var(--text-secondary);
	}
</style>
