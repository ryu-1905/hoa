<script lang="ts">
	import type { Snippet } from 'svelte';
	import BrandIcon from './BrandIcon.svelte';

	interface Props {
		title?: string;
		menuOpen?: boolean;
		menuControlsId?: string;
		hideMenuOnMobile?: boolean;
		onMenuClick: () => void;
		actions?: Snippet;
	}

	let {
		title = 'hoa',
		menuOpen = false,
		menuControlsId = 'app-nav-drawer',
		hideMenuOnMobile = false,
		onMenuClick,
		actions
	}: Props = $props();
</script>

<header class="app-header">
	<div class="header-left">
		<button
			type="button"
			class={['menu-btn', hideMenuOnMobile && 'hide-mobile']}
			aria-label={menuOpen ? 'Đóng menu' : 'Mở menu'}
			aria-expanded={menuOpen}
			aria-controls={menuControlsId}
			onclick={onMenuClick}
		>
			<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
				<path d="M4 6h16M4 12h16M4 18h16" stroke-linecap="round" />
			</svg>
		</button>

		<div class="brand">
			<span class="brand-badge" aria-hidden="true">
				<BrandIcon size={17} />
			</span>
			<span class="brand-title">{title}</span>
		</div>
	</div>

	{#if actions}
		<div class="header-actions">
			{@render actions()}
		</div>
	{/if}
</header>

<style>
	.app-header {
		position: sticky;
		top: 0;
		z-index: 30;
		height: 60px;
		padding: 0 1rem;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		background: rgba(18, 24, 38, 0.85);
		backdrop-filter: blur(10px);
		border-bottom: 1px solid var(--border-subtle);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 0.65rem;
		min-width: 0;
	}

	.menu-btn {
		width: 44px;
		height: 44px;
		padding: 0;
		display: grid;
		place-items: center;
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		background: transparent;
		color: var(--text-primary);
		cursor: pointer;
		transition:
			background-color 140ms ease,
			border-color 140ms ease;
	}

	.menu-btn:hover {
		background: var(--bg-hover);
		border-color: var(--border-subtle);
	}

	.menu-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.menu-btn svg {
		width: 22px;
		height: 22px;
	}

	.brand {
		display: inline-flex;
		align-items: center;
		gap: 0.55rem;
		min-width: 0;
	}

	.brand-badge {
		width: 30px;
		height: 30px;
		border-radius: 9px;
		background: var(--accent-soft);
		color: #a5b4fc;
		display: grid;
		place-items: center;
		flex-shrink: 0;
	}

	.brand-title {
		font-size: 1.05rem;
		font-weight: 700;
		letter-spacing: -0.02em;
		color: var(--text-primary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.header-actions {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	@media (max-width: 768px) {
		.menu-btn.hide-mobile {
			display: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.menu-btn {
			transition: none;
		}
	}
</style>
