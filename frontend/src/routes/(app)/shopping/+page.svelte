<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import {
		Alert,
		Button,
		FormField,
		PageHeader,
		SectionCard,
		StatusBadge,
		Toast
	} from '#lib/components/index.js';
	import { formatQuantity, getStockStatus } from '#lib/types/inventory.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	let newName = $state('');
	let newQty = $state('1');
	let newUnit = $state('cái');
	let newNote = $state('');
	let adding = $state(false);
	let syncing = $state(false);
	let busyId = $state('');

	const shoppingItems = $derived(data.shopping?.shopping_items ?? []);
	const suggestedItems = $derived(data.shopping?.suggested_items ?? []);
	const checkedCount = $derived(shoppingItems.filter((i) => i.is_checked).length);

	const handleAddEnhance: SubmitFunction = () => {
		adding = true;
		return async ({ result, update }) => {
			await update({ reset: false });
			adding = false;
			if (result.type === 'success') {
				newName = '';
				newQty = '1';
				newNote = '';
			}
		};
	};

	const handleSyncEnhance: SubmitFunction = () => {
		syncing = true;
		return async ({ update }) => {
			await update({ reset: false });
			syncing = false;
		};
	};

	function makeBusyEnhance(id: string): SubmitFunction {
		return () => {
			busyId = id;
			return async ({ update }) => {
				await update({ reset: false });
				busyId = '';
			};
		};
	}
</script>

<svelte:head>
	<title>Đi chợ</title>
</svelte:head>

<div class="shopping-page">
	<PageHeader
		title="Danh sách đi chợ"
		description="Tích món đã mua rồi bấm nhập kho để tự động cộng số lượng vào kho gia đình."
	/>

	{#if data.error}
		<Alert variant="error">{data.error}</Alert>
	{/if}

	<SectionCard>
		<h2 class="section-title">Thêm món cần mua</h2>
		<form method="post" action="?/addItem" class="add-form" {@attach enhance(handleAddEnhance)}>
			<div class="add-grid">
				<FormField
					id="shop-name"
					name="name"
					label="Tên món *"
					placeholder="Ví dụ: Hành lá, Giấy ăn..."
					required
					bind:value={newName}
				/>
				<FormField
					id="shop-qty"
					name="quantity"
					type="number"
					step="any"
					min="0.01"
					label="Số lượng"
					required
					bind:value={newQty}
				/>
				<FormField
					id="shop-unit"
					name="unit"
					label="Đơn vị"
					placeholder="bó, hộp, kg..."
					required
					bind:value={newUnit}
				/>
			</div>
			<div class="add-bottom">
				<div class="note-wrap">
					<FormField
						id="shop-note"
						name="note"
						label="Ghi chú (tùy chọn)"
						placeholder="Hãng, siêu thị..."
						bind:value={newNote}
					/>
				</div>
				<Button type="submit" loading={adding}>
					{adding ? 'Đang thêm...' : '+ Thêm vào list'}
				</Button>
			</div>
		</form>
	</SectionCard>

	<SectionCard>
		<div class="section-head">
			<h2 class="section-title">Cần mua ({shoppingItems.length})</h2>
			{#if checkedCount > 0}
				<form method="post" action="?/completeChecked" {@attach enhance(handleSyncEnhance)}>
					<Button type="submit" loading={syncing}>
						{syncing ? 'Đang nhập kho...' : `Nhập ${checkedCount} món đã chọn vào kho`}
					</Button>
				</form>
			{/if}
		</div>

		{#if shoppingItems.length === 0}
			<p class="empty-text">
				Chưa có món nào trong danh sách. Hãy thêm ở trên hoặc chọn từ gợi ý bên dưới.
			</p>
		{:else}
			<ul class="shop-list">
				{#each shoppingItems as item (item.id)}
					<li class={['shop-row', item.is_checked && 'checked']}>
						<form
							method="post"
							action="?/toggleItem"
							class="check-form"
							{@attach enhance(makeBusyEnhance(item.id))}
						>
							<input type="hidden" name="id" value={item.id} />
							<input type="hidden" name="is_checked" value={String(!item.is_checked)} />
							<button
								type="submit"
								class={['check-btn', item.is_checked && 'is-on']}
								aria-label={item.is_checked
									? `Bỏ chọn ${item.name}`
									: `Đánh dấu đã mua ${item.name}`}
								disabled={busyId === item.id}
							>
								{#if item.is_checked}
									✓
								{/if}
							</button>
						</form>

						<div class="shop-info">
							<div class="shop-title-row">
								<span class="shop-name">{item.name}</span>
								{#if item.item_id}
									<StatusBadge variant="neutral">Liên kết kho</StatusBadge>
								{/if}
							</div>
							<p class="shop-meta">
								Mua: {formatQuantity(item.quantity)}
								{item.unit}
								{#if item.note}
									· {item.note}
								{/if}
							</p>
						</div>

						<form method="post" action="?/deleteItem" {@attach enhance(makeBusyEnhance(item.id))}>
							<input type="hidden" name="id" value={item.id} />
							<Button
								type="submit"
								variant="danger-link"
								aria-label={`Xóa ${item.name}`}
								disabled={busyId === item.id}
							>
								Xóa
							</Button>
						</form>
					</li>
				{/each}
			</ul>
		{/if}
	</SectionCard>

	{#if suggestedItems.length > 0}
		<SectionCard>
			<h2 class="section-title">Gợi ý từ kho (hết / sắp hết)</h2>
			<ul class="shop-list">
				{#each suggestedItems as item (item.id)}
					<li class="shop-row">
						<div class="shop-info">
							<div class="shop-title-row">
								<span class="shop-name">{item.name}</span>
								<StatusBadge variant={getStockStatus(item) === 'out' ? 'danger' : 'warning'}>
									{getStockStatus(item) === 'out' ? 'Hết hàng' : 'Sắp hết'}
								</StatusBadge>
							</div>
							<p class="shop-meta">
								Còn: {formatQuantity(item.quantity)} / Ngưỡng: {formatQuantity(item.min_quantity)}
								{item.unit}
								{#if item.location_name}
									· {item.location_name}
								{/if}
							</p>
						</div>

						<div class="suggest-actions">
							<form
								method="post"
								action="?/queueFromInventory"
								{@attach enhance(makeBusyEnhance(item.id))}
							>
								<input type="hidden" name="item_id" value={item.id} />
								<input type="hidden" name="name" value={item.name} />
								<input type="hidden" name="unit" value={item.unit} />
								<input
									type="hidden"
									name="quantity"
									value={String(Math.max(1, item.min_quantity - item.quantity + 1))}
								/>
								<Button type="submit" variant="secondary" loading={busyId === item.id}>
									+ Vào list
								</Button>
							</form>

							<form
								method="post"
								action="?/quickRestock"
								{@attach enhance(makeBusyEnhance(item.id))}
							>
								<input type="hidden" name="item_id" value={item.id} />
								<input type="hidden" name="quantity" value="1" />
								<Button type="submit" loading={busyId === item.id}>Đã mua +1</Button>
							</form>
						</div>
					</li>
				{/each}
			</ul>
		</SectionCard>
	{/if}

	<Toast notice={form?.notice} />
</div>

<style>
	.shopping-page {
		width: 100%;
		max-width: 820px;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.section-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		flex-wrap: wrap;
		margin-bottom: 1rem;
	}

	.section-title {
		margin: 0 0 1rem;
		font-size: 1.12rem;
		font-weight: 700;
	}

	.section-head .section-title {
		margin-bottom: 0;
	}

	.add-form {
		display: flex;
		flex-direction: column;
		gap: 0.9rem;
	}

	.add-grid {
		display: grid;
		grid-template-columns: 2fr 1fr 1fr;
		gap: 0.8rem;
	}

	.add-bottom {
		display: flex;
		align-items: flex-end;
		gap: 0.8rem;
	}

	.note-wrap {
		flex: 1;
		min-width: 0;
	}

	.empty-text {
		margin: 0;
		font-size: 0.92rem;
		color: var(--text-secondary);
		line-height: 1.5;
	}

	.shop-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.shop-row {
		display: flex;
		align-items: center;
		gap: 0.85rem;
		padding: 0.85rem 1rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
	}

	.shop-row.checked .shop-name {
		text-decoration: line-through;
		color: var(--text-muted);
	}

	.check-form {
		flex-shrink: 0;
	}

	.check-btn {
		width: 40px;
		height: 40px;
		border-radius: 10px;
		border: 1.5px solid var(--border-strong);
		background: var(--bg-surface);
		color: #fff;
		font-size: 1.1rem;
		font-weight: 700;
		cursor: pointer;
		display: grid;
		place-items: center;
	}

	.check-btn.is-on {
		background: var(--accent);
		border-color: var(--accent);
	}

	.check-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.shop-info {
		flex: 1;
		min-width: 0;
	}

	.shop-title-row {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.shop-name {
		font-size: 0.97rem;
		font-weight: 600;
		color: var(--text-primary);
	}

	.shop-meta {
		margin: 0.25rem 0 0;
		font-size: 0.82rem;
		color: var(--text-secondary);
	}

	.suggest-actions {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-shrink: 0;
		flex-wrap: wrap;
	}

	@media (max-width: 680px) {
		.add-grid {
			grid-template-columns: 1fr;
		}
		.add-bottom {
			flex-direction: column;
			align-items: stretch;
		}
		.shop-row {
			flex-wrap: wrap;
		}
		.suggest-actions {
			width: 100%;
			justify-content: flex-end;
		}
	}
</style>
