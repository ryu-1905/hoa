<script lang="ts">
	import { page } from '$app/state';
	import type { ResolvedPathname } from '$app/types';

	export interface BottomNavItem {
		label: string;
		href: ResolvedPathname;
		icon: 'home' | 'box' | 'map' | 'cart';
	}

	interface Props {
		items: BottomNavItem[];
		menuOpen?: boolean;
		menuControlsId?: string;
		onMenuClick: () => void;
	}

	let { items, menuOpen = false, menuControlsId = 'app-nav-drawer', onMenuClick }: Props = $props();
	function isActive(href: ResolvedPathname): boolean {
		return page.url.pathname === href || (href !== '/' && page.url.pathname.startsWith(`${href}/`));
	}
</script>

<nav class="bottom-nav" style:--nav-count={items.length + 1} aria-label="Điều hướng nhanh">
	{#each items as item (item.href)}
		<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- href is typed as ResolvedPathname and resolved by caller -->
		<a
			href={item.href}
			class={['nav-item', isActive(item.href) && 'active']}
			aria-current={isActive(item.href) ? 'page' : undefined}
		>
			<svg
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.9"
				aria-hidden="true"
			>
				{#if item.icon === 'home'}
					<path
						d="M3 10.5L12 3l9 7.5V20a1 1 0 01-1 1h-5.5v-6.5h-5V21H4a1 1 0 01-1-1v-9.5z"
						stroke-linejoin="round"
					/>
				{:else if item.icon === 'box'}
					<path
						d="M21 8l-9-5-9 5v8l9 5 9-5V8zM3.27 6.96L12 12l8.73-5.04M12 22V12"
						stroke-linecap="round"
						stroke-linejoin="round"
					/>
				{:else if item.icon === 'map'}
					<path
						d="M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2V6zM9 4v14M15 6v14"
						stroke-linecap="round"
						stroke-linejoin="round"
					/>
				{:else}
					<path
						d="M3 4h2l2.4 10.2a2 2 0 002 1.5h7.6a2 2 0 002-1.5L21 7H6"
						stroke-linecap="round"
						stroke-linejoin="round"
					/>
					<circle cx="9.5" cy="19.5" r="1.25" />
					<circle cx="17.5" cy="19.5" r="1.25" />
				{/if}
			</svg>
			<span>{item.label}</span>
		</a>
	{/each}

	<button
		type="button"
		class={['nav-item', menuOpen && 'active']}
		aria-label={menuOpen ? 'Đóng menu' : 'Mở menu'}
		aria-expanded={menuOpen}
		aria-controls={menuControlsId}
		onclick={onMenuClick}
	>
		<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
			{#if menuOpen}
				<path d="M6 6l12 12M18 6L6 18" stroke-linecap="round" />
			{:else}
				<path d="M4 6h16M4 12h16M4 18h16" stroke-linecap="round" />
			{/if}
		</svg>
		<span>Menu</span>
	</button>
</nav>

<style>
	.bottom-nav {
		display: none;
	}

	@media (max-width: 768px) {
		.bottom-nav {
			position: fixed;
			left: 0;
			right: 0;
			bottom: 0;
			z-index: 35;
			display: grid;
			grid-template-columns: repeat(var(--nav-count, 4), minmax(0, 1fr));
			padding: 0.35rem 0.25rem calc(0.4rem + env(safe-area-inset-bottom));
			background: rgba(18, 24, 38, 0.94);
			backdrop-filter: blur(12px);
			border-top: 1px solid var(--border-subtle);
			box-shadow: 0 -8px 28px rgba(0, 0, 0, 0.35);
		}
	}

	.nav-item {
		appearance: none;
		border: none;
		background: transparent;
		min-height: 52px;
		padding: 0.25rem 0.15rem;
		border-radius: 10px;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.22rem;
		color: var(--text-secondary);
		text-decoration: none;
		font-size: 0.7rem;
		font-weight: 600;
		line-height: 1.1;
		cursor: pointer;
		transition:
			background-color 140ms ease,
			color 140ms ease;
	}

	.nav-item svg {
		width: 20px;
		height: 20px;
	}

	.nav-item span {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		max-width: 100%;
	}

	.nav-item:hover:not(.active) {
		color: var(--text-primary);
		background: var(--bg-hover);
	}

	.nav-item.active {
		color: #c7d2fe;
		background: var(--accent-soft);
	}

	.nav-item:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: -2px;
	}

	@media (prefers-reduced-motion: reduce) {
		.nav-item {
			transition: none;
		}
	}
</style>
