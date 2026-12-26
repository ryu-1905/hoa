<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import { page } from '$app/state';
	import {
		Alert,
		Button,
		ConfirmDialog,
		FilterChips,
		FormField,
		InventoryItemRow,
		Modal,
		PageHeader,
		SectionCard,
		SelectField,
		Toast,
		type FilterChipOption,
		type SelectOption
	} from '#lib/components/index.js';
	import {
		DEFAULT_CATEGORIES,
		formatQuantity,
		getExpiryInfo,
		getStockStatus,
		type InventoryItem
	} from '#lib/types/inventory.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	type StatusFilter = 'all' | 'need_buy' | 'expiring';

	let searchQuery = $state('');
	let statusFilter = $derived<StatusFilter>(
		page.url.searchParams.get('status') === 'need_buy'
			? 'need_buy'
			: page.url.searchParams.get('status') === 'expiring'
				? 'expiring'
				: 'all'
	);
	let locationFilter = $state('all');

	let formOpen = $state(false);
	let editingId = $state('');
	let itemName = $state('');
	let itemQuantity = $state('1');
	let itemUnit = $state('cái');
	let itemMinQuantity = $state('1');
	let itemLocationId = $state('');
	let itemCategory = $state<string>('Thực phẩm');
	let itemExpiresAt = $state('');
	let itemNote = $state('');
	let saving = $state(false);
	let busyItemId = $state('');
	let pendingDelete = $state<InventoryItem | null>(null);
	let deleting = $state(false);
	let deleteFormEl = $state<HTMLFormElement | null>(null);
	let handledQueryKey = $state('');

	$effect(() => {
		const shouldAdd = page.url.searchParams.get('add') === '1';
		const locId = page.url.searchParams.get('location') ?? '';
		const key = shouldAdd ? `${page.url.search}` : '';
		if (shouldAdd && key !== handledQueryKey) {
			handledQueryKey = key;
			editingId = '';
			itemName = '';
			itemQuantity = '1';
			itemUnit = 'cái';
			itemMinQuantity = '1';
			itemLocationId = locId || locations[0]?.id || '';
			itemCategory = 'Thực phẩm';
			itemExpiresAt = '';
			itemNote = '';
			formOpen = true;
		}
	});

	const allItems = $derived(data.inventory?.items ?? []);
	const locations = $derived(data.inventory?.locations ?? []);

	const statusFilterOptions: FilterChipOption[] = [
		{ value: 'all', label: 'Tất cả' },
		{ value: 'need_buy', label: 'Cần mua (hết / sắp hết)' },
		{ value: 'expiring', label: 'Sắp hết hạn' }
	];
	const categoryOptions: SelectOption[] = DEFAULT_CATEGORIES.map((cat) => ({
		value: cat,
		label: cat
	}));
	const locationSelectOptions = $derived<SelectOption[]>([
		{ value: '', label: '— Chưa gán vị trí —' },
		...locations.map((loc) => ({ value: loc.id, label: loc.name }))
	]);
	const locationFilterOptions = $derived<FilterChipOption[]>([
		{ value: 'all', label: 'Mọi vị trí' },
		...locations.map((loc) => ({ value: loc.id, label: loc.name }))
	]);

	const filteredItems = $derived.by(() => {
		const q = searchQuery.trim().toLowerCase();
		return allItems.filter((item) => {
			if (q) {
				const haystack =
					`${item.name} ${item.category} ${item.location_name ?? ''} ${item.note}`.toLowerCase();
				if (!haystack.includes(q)) return false;
			}

			if (locationFilter !== 'all') {
				if (locationFilter === 'none') {
					if (item.location_id !== null) return false;
				} else if (item.location_id !== locationFilter) {
					return false;
				}
			}

			if (statusFilter === 'need_buy') {
				if (getStockStatus(item) === 'ok') return false;
			} else if (statusFilter === 'expiring') {
				const expiry = getExpiryInfo(item.expires_at);
				if (!expiry || expiry.status === 'ok') return false;
			}

			return true;
		});
	});

	function resetForm() {
		editingId = '';
		itemName = '';
		itemQuantity = '1';
		itemUnit = 'cái';
		itemMinQuantity = '1';
		itemLocationId = locations[0]?.id ?? '';
		itemCategory = 'Thực phẩm';
		itemExpiresAt = '';
		itemNote = '';
	}

	function openCreateForm() {
		if (formOpen && !editingId) {
			formOpen = false;
			return;
		}
		resetForm();
		formOpen = true;
	}

	function openEditForm(item: InventoryItem) {
		editingId = item.id;
		itemName = item.name;
		itemQuantity = formatQuantity(item.quantity);
		itemUnit = item.unit;
		itemMinQuantity = formatQuantity(item.min_quantity);
		itemLocationId = item.location_id ?? '';
		itemCategory = item.category;
		itemExpiresAt = item.expires_at ?? '';
		itemNote = item.note;
		formOpen = true;
	}

	const handleSaveEnhance: SubmitFunction = () => {
		saving = true;
		return async ({ result, update }) => {
			await update({ reset: false });
			saving = false;
			if (result.type === 'success') {
				formOpen = false;
				resetForm();
			}
		};
	};

	function makeBusyEnhance(id: string): SubmitFunction {
		return () => {
			busyItemId = id;
			return async ({ update }) => {
				await update({ reset: false });
				busyItemId = '';
			};
		};
	}

	function requestDelete(target: InventoryItem) {
		pendingDelete = target;
	}

	const handleDeleteEnhance: SubmitFunction = () => {
		deleting = true;
		return async ({ update }) => {
			await update({ reset: false });
			deleting = false;
			pendingDelete = null;
		};
	};
</script>

<svelte:head>
	<title>Kho đồ</title>
</svelte:head>

<div class="inventory-page">
	<PageHeader
		title="Kho đồ gia đình"
		description={`${allItems.length} món trong ${data.inventory?.household.name ?? 'nhà'}`}
	>
		{#snippet actions()}
			<Button type="button" onclick={openCreateForm}>
				{formOpen && !editingId ? 'Đóng form' : '+ Thêm món'}
			</Button>
		{/snippet}
	</PageHeader>

	{#if data.error}
		<Alert variant="error">{data.error}</Alert>
	{/if}

	<Modal
		open={formOpen}
		title={editingId ? 'Chỉnh sửa món đồ' : 'Thêm món mới'}
		onClose={() => {
			formOpen = false;
			resetForm();
		}}
	>
		<form
			method="post"
			action={editingId ? '?/updateItem' : '?/createItem'}
			class="item-form"
			{@attach enhance(handleSaveEnhance)}
		>
			{#if editingId}
				<input type="hidden" name="id" value={editingId} />
			{/if}

			<div class="form-grid-2">
				<FormField
					id="item-name"
					name="name"
					label="Tên món *"
					placeholder="Ví dụ: Sữa tươi không đường"
					required
					bind:value={itemName}
				/>

				<SelectField
					id="item-category"
					name="category"
					label="Danh mục"
					options={categoryOptions}
					bind:value={itemCategory}
				/>
			</div>

			<div class="form-grid-3">
				<FormField
					id="item-quantity"
					name="quantity"
					type="number"
					step="any"
					min="0"
					label="Số lượng hiện có *"
					required
					bind:value={itemQuantity}
				/>

				<FormField
					id="item-unit"
					name="unit"
					label="Đơn vị *"
					placeholder="hộp, chai, kg..."
					required
					bind:value={itemUnit}
				/>

				<div class="threshold-col">
					<FormField
						id="item-min-quantity"
						name="min_quantity"
						type="number"
						step="any"
						min="0"
						label="Ngưỡng sắp hết"
						bind:value={itemMinQuantity}
					/>
					<span class="field-hint">Đặt 0 để tắt cảnh báo</span>
				</div>
			</div>

			<div class="form-grid-2">
				<SelectField
					id="item-location"
					name="location_id"
					label="Vị trí cất đồ"
					options={locationSelectOptions}
					bind:value={itemLocationId}
				/>

				<FormField
					id="item-expires-at"
					name="expires_at"
					type="date"
					label="Hạn sử dụng (tùy chọn)"
					bind:value={itemExpiresAt}
				/>
			</div>

			<FormField
				id="item-note"
				name="note"
				label="Ghi chú"
				placeholder="Hãng hay mua, lưu ý bảo quản..."
				bind:value={itemNote}
			/>

			<div class="form-actions">
				<Button
					type="button"
					variant="ghost"
					onclick={() => {
						formOpen = false;
						resetForm();
					}}
				>
					Hủy
				</Button>
				<Button type="submit" loading={saving}>
					{saving ? 'Đang lưu...' : editingId ? 'Cập nhật' : 'Thêm vào kho'}
				</Button>
			</div>
		</form>
	</Modal>

	<SectionCard>
		<div class="filters">
			<input
				type="search"
				class="search-input"
				placeholder="Tìm theo tên món, danh mục, vị trí, ghi chú..."
				aria-label="Tìm kiếm món đồ"
				bind:value={searchQuery}
			/>

			<FilterChips
				options={statusFilterOptions}
				value={statusFilter}
				ariaLabel="Lọc theo trạng thái"
				onSelect={(v) => (statusFilter = v as StatusFilter)}
			/>

			{#if locations.length > 0}
				<FilterChips
					options={locationFilterOptions}
					value={locationFilter}
					ariaLabel="Lọc theo vị trí"
					onSelect={(v: string) => (locationFilter = v)}
				/>
			{/if}
		</div>

		{#if filteredItems.length === 0}
			<p class="empty-state">
				{#if allItems.length === 0}
					Chưa có món đồ nào trong kho. Bấm <strong>+ Thêm món</strong> để bắt đầu ghi nhận!
				{:else}
					Không có món nào khớp bộ lọc hiện tại.
				{/if}
			</p>
		{:else}
			<ul class="items-list">
				{#each filteredItems as item (item.id)}
					<InventoryItemRow
						{item}
						busy={busyItemId === item.id}
						onEdit={openEditForm}
						onDeleteRequest={requestDelete}
						{makeBusyEnhance}
					/>
				{/each}
			</ul>
		{/if}
	</SectionCard>

	<form
		method="post"
		action="?/deleteItem"
		class="hidden-form"
		bind:this={deleteFormEl}
		{@attach enhance(handleDeleteEnhance)}
	>
		<input type="hidden" name="id" value={pendingDelete?.id ?? ''} />
	</form>

	<ConfirmDialog
		open={pendingDelete !== null}
		title="Xóa món đồ?"
		message={pendingDelete
			? `Bạn chắc chắn muốn xóa "${pendingDelete.name}" khỏi kho gia đình?`
			: ''}
		confirmLabel="Xóa"
		loading={deleting}
		onCancel={() => (pendingDelete = null)}
		onConfirm={() => deleteFormEl?.requestSubmit()}
	/>

	<Toast notice={form?.notice} />
</div>

<style>
	.inventory-page {
		width: 100%;
		max-width: 820px;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.item-form {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.form-grid-2 {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.9rem;
	}

	.form-grid-3 {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 0.9rem;
	}

	.threshold-col {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.field-hint {
		font-size: 0.76rem;
		color: var(--text-muted);
	}

	.form-actions {
		display: flex;
		justify-content: flex-end;
		gap: 0.6rem;
		margin-top: 0.25rem;
	}

	.filters {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		margin-bottom: 1.25rem;
	}

	.search-input {
		width: 100%;
		min-height: 44px;
		padding: 0.6rem 0.9rem;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-md);
		background: var(--bg-input);
		color: var(--text-primary);
		font-size: 0.94rem;
	}

	.search-input::placeholder {
		color: var(--text-muted);
	}

	.search-input:focus {
		outline: none;
		border-color: var(--accent);
		box-shadow: 0 0 0 3.5px var(--accent-soft);
	}

	.empty-state {
		margin: 1rem 0 0.25rem;
		font-size: 0.93rem;
		color: var(--text-secondary);
		text-align: center;
		padding: 1.5rem 0.5rem;
	}

	.items-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.hidden-form {
		display: none;
	}

	@media (max-width: 680px) {
		.form-grid-2,
		.form-grid-3 {
			grid-template-columns: 1fr;
		}
	}
</style>
