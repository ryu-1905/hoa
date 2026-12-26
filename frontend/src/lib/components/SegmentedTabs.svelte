<script lang="ts">
	import { page } from '$app/state';
	import type { ResolvedPathname } from '$app/types';

	export interface SegmentedTabItem {
		label: string;
		href: ResolvedPathname;
	}

	interface Props {
		items: SegmentedTabItem[];
		ariaLabel: string;
		class?: string;
	}

	let { items, ariaLabel, class: className = '' }: Props = $props();
</script>

<nav class={['segmented-tabs', className]} aria-label={ariaLabel} style:--tab-count={items.length}>
	{#each items as item (item.href)}
		<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- href is typed as ResolvedPathname and resolved by caller -->
		<a
			href={item.href}
			class={['segmented-tab', page.url.pathname === item.href && 'active']}
			aria-current={page.url.pathname === item.href ? 'page' : undefined}
		>
			{item.label}
		</a>
	{/each}
</nav>

<style>
	.segmented-tabs {
		display: grid;
		grid-template-columns: repeat(var(--tab-count, 2), 1fr);
		gap: 0.35rem;
		padding: 0.3rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
	}

	.segmented-tab {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-height: 38px;
		padding: 0.45rem 0.75rem;
		border-radius: calc(var(--radius-md) - 3px);
		font-size: 0.9rem;
		font-weight: 600;
		color: var(--text-secondary);
		text-decoration: none;
		transition:
			background-color 140ms ease,
			color 140ms ease;
	}

	.segmented-tab:hover:not(.active) {
		color: var(--text-primary);
		background: var(--bg-hover);
	}

	.segmented-tab.active {
		background: var(--accent);
		color: #fff;
	}

	.segmented-tab:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media (prefers-reduced-motion: reduce) {
		.segmented-tab {
			transition: none;
		}
	}
</style>
