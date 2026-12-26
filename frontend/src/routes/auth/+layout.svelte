<script lang="ts">
	import { resolve } from '$app/paths';
	import { AuthCard, SegmentedTabs, type SegmentedTabItem } from '#lib/components/index.js';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	const authTabs: SegmentedTabItem[] = [
		{ label: 'Đăng nhập', href: resolve('/auth/login') },
		{ label: 'Đăng ký', href: resolve('/auth/register') }
	];
</script>

<AuthCard>
	<SegmentedTabs ariaLabel="Xác thực" items={authTabs} class="auth-tabs" />

	{@render children()}
</AuthCard>

<style>
	:global(.auth-tabs) {
		margin-bottom: 1.35rem;
	}
</style>
