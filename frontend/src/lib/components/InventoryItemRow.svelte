<script lang="ts">
	import type { SubmitFunction } from '$app/forms';
	import {
		formatDateVi,
		formatExpiryLabel,
		formatQuantity,
		getExpiryInfo,
		getStockStatus,
		type InventoryItem
	} from '#lib/types/inventory.js';
	import Button from './Button.svelte';
	import QuantityStepper from './QuantityStepper.svelte';
	import StatusBadge from './StatusBadge.svelte';

	interface Props {
		item: InventoryItem;
		busy?: boolean;
		onEdit: (item: InventoryItem) => void;
		onDeleteRequest: (item: InventoryItem) => void;
		makeBusyEnhance: (id: string) => SubmitFunction;
	}

	let { item, busy = false, onEdit, onDeleteRequest, makeBusyEnhance }: Props = $props();

	const stockStatus = $derived(getStockStatus(item));
	const expiryInfo = $derived(getExpiryInfo(item.expires_at));
</script>

<li class="item-card">
	<div class="item-main">
		<div class="item-badges">
			<strong class="item-title">{item.name}</strong>
			{#if stockStatus === 'out'}
				<StatusBadge variant="danger">Hết hàng</StatusBadge>
			{:else if stockStatus === 'low'}
				<StatusBadge variant="warning">Sắp hết</StatusBadge>
			{:else}
				<StatusBadge variant="success">Còn đủ</StatusBadge>
			{/if}

			{#if expiryInfo?.status === 'expired'}
				<StatusBadge variant="danger">{formatExpiryLabel(expiryInfo.daysLeft)}</StatusBadge>
			{:else if expiryInfo?.status === 'soon'}
				<StatusBadge variant="warning">{formatExpiryLabel(expiryInfo.daysLeft)}</StatusBadge>
			{/if}
		</div>

		<p class="item-meta">
			{item.location_name ?? 'Chưa gán vị trí'} · {item.category} · Ngưỡng:
			{item.min_quantity > 0 ? `${formatQuantity(item.min_quantity)} ${item.unit}` : 'Tắt'}
			{#if item.expires_at}
				· HSD: {formatDateVi(item.expires_at)}
			{/if}
		</p>

		{#if item.note}
			<p class="item-note">{item.note}</p>
		{/if}
	</div>

	<div class="item-controls">
		<QuantityStepper
			itemId={item.id}
			itemName={item.name}
			quantity={item.quantity}
			unit={item.unit}
			{busy}
			enhanceFn={makeBusyEnhance(item.id)}
		/>

		<div class="row-actions">
			<Button type="button" variant="link" onclick={() => onEdit(item)}>Sửa</Button>
			<Button
				type="button"
				variant="danger-link"
				disabled={busy}
				onclick={() => onDeleteRequest(item)}
			>
				Xóa
			</Button>
		</div>
	</div>
</li>

<style>
	.item-card {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 1rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
	}

	.item-main {
		min-width: 0;
		flex: 1;
	}

	.item-badges {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.item-title {
		font-size: 1rem;
		color: var(--text-primary);
	}

	.item-meta {
		margin: 0.35rem 0 0;
		font-size: 0.82rem;
		color: var(--text-secondary);
		line-height: 1.45;
	}

	.item-note {
		margin: 0.3rem 0 0;
		font-size: 0.82rem;
		color: var(--text-muted);
	}

	.item-controls {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 0.5rem;
		flex-shrink: 0;
	}

	.row-actions {
		display: flex;
		align-items: center;
		gap: 0.85rem;
	}

	@media (max-width: 680px) {
		.item-card {
			flex-direction: column;
			align-items: stretch;
		}
		.item-controls {
			flex-direction: row;
			align-items: center;
			justify-content: space-between;
			padding-top: 0.65rem;
			border-top: 1px solid var(--border-subtle);
		}
	}
</style>
