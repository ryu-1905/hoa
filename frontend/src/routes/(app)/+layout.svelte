<script lang="ts">
	import { enhance } from '$app/forms';
	import { resolve } from '$app/paths';
	import {
		AppHeader,
		BottomNav,
		Button,
		NavDrawer,
		type BottomNavItem,
		type NavDrawerItem
	} from '#lib/components/index.js';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();
	let menuOpen = $state(false);
	let loggingOut = $state(false);

	const bottomNavItems: BottomNavItem[] = [
		{ label: 'Trang chủ', href: resolve('/(app)'), icon: 'home' },
		{ label: 'Kho đồ', href: resolve('/(app)/inventory'), icon: 'box' },
		{ label: 'Đi chợ', href: resolve('/(app)/shopping'), icon: 'cart' }
	];

	const navItems: NavDrawerItem[] = [
		{ label: 'Trang chủ', href: resolve('/(app)') },
		{ label: 'Kho đồ', href: resolve('/(app)/inventory') },
		{ label: 'Đi chợ', href: resolve('/(app)/shopping') },
		{ label: 'Lịch sử', href: resolve('/(app)/history') },
		{ label: 'Gia đình', href: resolve('/(app)/household') },
		{ label: 'Hồ sơ cá nhân', href: resolve('/(app)/profile') }
	];
</script>

<div class="app-shell">
	<AppHeader title="hoa" {menuOpen} hideMenuOnMobile onMenuClick={() => (menuOpen = !menuOpen)} />

	<NavDrawer bind:open={menuOpen} items={navItems} user={data.user}>
		{#snippet footer()}
			<form
				method="post"
				action={resolve('/auth/logout')}
				{@attach enhance(() => {
					loggingOut = true;
					return async ({ update }) => {
						await update();
						loggingOut = false;
					};
				})}
			>
				<Button type="submit" variant="secondary" fullWidth loading={loggingOut}>
					{loggingOut ? 'Đang đăng xuất...' : 'Đăng xuất'}
				</Button>
			</form>
		{/snippet}
	</NavDrawer>

	<main class="app-main">
		{@render children()}
	</main>

	<BottomNav items={bottomNavItems} {menuOpen} onMenuClick={() => (menuOpen = !menuOpen)} />
</div>

<style>
	.app-shell {
		min-height: 100dvh;
		display: flex;
		flex-direction: column;
		background:
			radial-gradient(circle at 15% 18%, rgba(99, 102, 241, 0.14), transparent 44%),
			radial-gradient(circle at 86% 84%, rgba(56, 189, 248, 0.08), transparent 42%), var(--bg-base);
	}

	.app-main {
		flex: 1;
		padding: 1.5rem 1.25rem 2.5rem;
		display: flex;
		flex-direction: column;
		align-items: center;
	}

	@media (max-width: 768px) {
		.app-main {
			padding-bottom: calc(5.5rem + env(safe-area-inset-bottom));
		}
	}
</style>
