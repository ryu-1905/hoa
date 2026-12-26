<script lang="ts">
	import { resolve } from '$app/paths';
	import { SegmentedTabs, type SegmentedTabItem } from '#lib/components/index.js';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();

	const inventoryTabs: SegmentedTabItem[] = [
		{ label: 'Danh sách', href: resolve('/(app)/inventory') },
		{ label: 'Sơ đồ 2D', href: resolve('/(app)/inventory/map') },
		{ label: 'Vị trí', href: resolve('/(app)/inventory/locations') }
	];
</script>

<div class="inventory-shell">
	<SegmentedTabs ariaLabel="Chế độ xem kho đồ" items={inventoryTabs} class="inventory-view-tabs" />
	{@render children()}
</div>

<style>
	.inventory-shell {
		width: 100%;
		max-width: 820px;
		display: flex;
		flex-direction: column;
		gap: 1.15rem;
	}
</style>
