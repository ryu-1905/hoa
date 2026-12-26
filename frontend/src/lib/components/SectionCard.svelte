<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		class?: string;
		children: Snippet;
	}

	let { class: className = '', children }: Props = $props();
</script>

<section class={['section-card', className]}>
	{@render children()}
</section>

<style>
	.section-card {
		width: 100%;
		padding: 1.5rem;
		border-radius: var(--radius-lg);
		background: var(--bg-surface);
		border: 1px solid var(--border-subtle);
		box-shadow: var(--shadow-card);
	}

	@media (max-width: 440px) {
		.section-card {
			padding: 1.25rem 1.1rem;
		}
	}
</style>
