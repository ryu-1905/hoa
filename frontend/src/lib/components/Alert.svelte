<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		variant?: 'info' | 'error' | 'success';
		children: Snippet;
	}

	let { variant = 'info', children }: Props = $props();
</script>

<div class={['alert', `alert-${variant}`]} role={variant === 'error' ? 'alert' : 'status'}>
	{@render children()}
</div>

<style>
	.alert {
		padding: 0.75rem 0.9rem;
		border-radius: var(--radius-md);
		font-size: 0.875rem;
		line-height: 1.45;
		border: 1px solid transparent;
	}

	.alert-info {
		background: var(--info-bg);
		border-color: var(--info-border);
		color: var(--info-text);
	}

	.alert-error {
		background: var(--danger-bg);
		border-color: var(--danger-border);
		color: var(--danger);
	}

	.alert-success {
		background: var(--success-bg);
		border-color: var(--success-border);
		color: var(--success-text);
	}
</style>
