<script lang="ts">
	import { page } from '$app/state';
	import type { ResolvedPathname } from '$app/types';
	import type { Snippet } from 'svelte';

	export interface NavDrawerItem {
		label: string;
		href: ResolvedPathname;
	}

	interface Props {
		id?: string;
		open?: boolean;
		items: NavDrawerItem[];
		user?: { nickname: string; email: string } | null;
		footer?: Snippet;
	}

	let {
		id = 'app-nav-drawer',
		open = $bindable(false),
		items,
		user = null,
		footer
	}: Props = $props();

	function handleKeydown(event: KeyboardEvent) {
		if (open && event.key === 'Escape') {
			open = false;
		}
	}

	function isActive(href: ResolvedPathname): boolean {
		return page.url.pathname === href || (href !== '/' && page.url.pathname.startsWith(`${href}/`));
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
	<button
		type="button"
		class="drawer-backdrop"
		aria-label="Đóng menu"
		onclick={() => (open = false)}
	></button>

	<div
		{id}
		class="drawer-panel"
		role="dialog"
		aria-modal="true"
		aria-label="Menu điều hướng"
		tabindex="-1"
	>
		<div class="drawer-top">
			<span class="drawer-title">Menu</span>
			<button type="button" class="close-btn" aria-label="Đóng menu" onclick={() => (open = false)}>
				<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
					<path d="M6 6l12 12M18 6L6 18" stroke-linecap="round" />
				</svg>
			</button>
		</div>

		{#if user}
			<div class="drawer-user">
				<p class="user-nickname">{user.nickname}</p>
				<p class="user-email">{user.email}</p>
			</div>
		{/if}

		<nav class="drawer-nav" aria-label="Điều hướng chính">
			{#each items as item (item.href)}
				<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- href is typed as ResolvedPathname and resolved by caller -->
				<a
					href={item.href}
					class={['drawer-link', isActive(item.href) && 'active']}
					aria-current={isActive(item.href) ? 'page' : undefined}
					onclick={() => (open = false)}
				>
					{item.label}
				</a>
			{/each}
		</nav>

		{#if footer}
			<div class="drawer-footer">
				{@render footer()}
			</div>
		{/if}
	</div>
{/if}

<style>
	.drawer-backdrop {
		position: fixed;
		inset: 0;
		z-index: 40;
		border: none;
		padding: 0;
		background: rgba(2, 6, 23, 0.65);
		cursor: pointer;
	}

	.drawer-panel {
		position: fixed;
		top: 0;
		left: 0;
		z-index: 50;
		width: min(300px, 84vw);
		height: 100dvh;
		padding: 1rem;
		display: flex;
		flex-direction: column;
		gap: 1rem;
		background: var(--bg-surface);
		border-right: 1px solid var(--border-subtle);
		box-shadow: 0 24px 60px rgba(0, 0, 0, 0.7);
		animation: slide-in 160ms ease-out;
	}

	@keyframes slide-in {
		from {
			transform: translateX(-100%);
		}
		to {
			transform: translateX(0);
		}
	}

	.drawer-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid var(--border-subtle);
	}

	.drawer-title {
		font-size: 1rem;
		font-weight: 700;
		color: var(--text-primary);
	}

	.close-btn {
		width: 40px;
		height: 40px;
		padding: 0;
		display: grid;
		place-items: center;
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		background: transparent;
		color: var(--text-secondary);
		cursor: pointer;
		transition:
			background-color 140ms ease,
			color 140ms ease;
	}

	.close-btn:hover {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	.close-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.close-btn svg {
		width: 20px;
		height: 20px;
	}

	.drawer-user {
		padding: 0.85rem 0.9rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
	}

	.user-nickname {
		margin: 0 0 0.2rem;
		font-size: 0.95rem;
		font-weight: 600;
		color: var(--text-primary);
	}

	.user-email {
		margin: 0;
		font-size: 0.83rem;
		color: var(--text-secondary);
		word-break: break-word;
	}

	.drawer-nav {
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
	}

	.drawer-link {
		display: flex;
		align-items: center;
		min-height: 44px;
		padding: 0.6rem 0.85rem;
		border-radius: var(--radius-md);
		font-size: 0.95rem;
		font-weight: 500;
		color: var(--text-secondary);
		text-decoration: none;
		transition:
			background-color 140ms ease,
			color 140ms ease;
	}

	.drawer-link:hover:not(.active) {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	.drawer-link.active {
		background: var(--accent-soft);
		color: #c7d2fe;
		font-weight: 600;
	}

	.drawer-link:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.drawer-footer {
		margin-top: auto;
		padding-top: 0.85rem;
		border-top: 1px solid var(--border-subtle);
	}

	@media (prefers-reduced-motion: reduce) {
		.drawer-panel {
			animation: none;
		}
		.close-btn,
		.drawer-link {
			transition: none;
		}
	}
</style>
