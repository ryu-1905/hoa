<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		title: string;
		description?: string;
		actions?: Snippet;
	}

	let { title, description = '', actions }: Props = $props();
</script>

<header class="page-head">
	<div class="page-head-text">
		<h1>{title}</h1>
		{#if description}
			<p>{description}</p>
		{/if}
	</div>
	{#if actions}
		<div class="page-head-actions">
			{@render actions()}
		</div>
	{/if}
</header>

<style>
	.page-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		flex-wrap: wrap;
	}

	.page-head-text {
		min-width: 0;
	}

	.page-head h1 {
		margin: 0 0 0.25rem;
		font-size: 1.55rem;
		font-weight: 700;
		letter-spacing: -0.02em;
	}

	.page-head p {
		margin: 0;
		font-size: 0.92rem;
		color: var(--text-secondary);
		line-height: 1.5;
	}

	.page-head-actions {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		flex-wrap: wrap;
		flex-shrink: 0;
	}
</style>
