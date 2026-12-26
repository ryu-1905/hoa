<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import { resolve } from '$app/paths';
	import {
		Alert,
		Button,
		FilterChips,
		FloorMapGrid,
		PageHeader,
		QuantityStepper,
		SectionCard,
		SelectField,
		StatusBadge,
		Toast,
		type FilterChipOption,
		type SelectOption
	} from '#lib/components/index.js';
	import {
		formatQuantity,
		getExpiryInfo,
		getStockStatus,
		MAP_COLORS,
		MAP_GRID_SIZE,
		type Location,
		type LocationMapStats
	} from '#lib/types/inventory.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	let activeFloor = $state(1);
	let editMode = $state(false);
	let selectedId = $state('');
	let saving = $state(false);
	let busyItemId = $state('');

	let draftFloor = $state(1);
	let draftX = $state<number | null>(null);
	let draftY = $state<number | null>(null);
	let draftW = $state(2);
	let draftH = $state(2);
	let draftColor = $state('indigo');

	const allLocations = $derived(data.inventory?.locations ?? []);
	const allItems = $derived(data.inventory?.items ?? []);

	const maxFloor = $derived.by(() => {
		let max = 3;
		for (const loc of allLocations) {
			if (loc.floor > max) max = loc.floor;
		}
		return max;
	});
	const floorOptions = $derived(Array.from({ length: maxFloor }, (_, i) => i + 1));

	const statsByLocation = $derived.by(() => {
		const map: Record<string, LocationMapStats> = {};
		for (const item of allItems) {
			if (!item.location_id) continue;
			let entry = map[item.location_id];
			if (!entry) {
				entry = { total: 0, out: 0, low: 0, expiring: 0 };
				map[item.location_id] = entry;
			}
			entry.total += 1;
			const stock = getStockStatus(item);
			if (stock === 'out') entry.out += 1;
			else if (stock === 'low') entry.low += 1;

			const expiry = getExpiryInfo(item.expires_at);
			if (expiry && expiry.status !== 'ok') entry.expiring += 1;
		}
		return map;
	});

	const unplacedLocations = $derived(
		allLocations.filter((l) => l.map_x === null || l.map_y === null)
	);
	const unplacedChipOptions = $derived<FilterChipOption[]>(
		unplacedLocations.map((l) => ({ value: l.id, label: `+ ${l.name}` }))
	);
	const allLocationChipOptions = $derived<FilterChipOption[]>(
		allLocations.map((l) => ({ value: l.id, label: l.name }))
	);
	const floorSelectOptions = $derived<SelectOption[]>(
		floorOptions.map((f) => ({ value: String(f), label: `Tầng ${f}` }))
	);

	const selectedLocation = $derived(allLocations.find((l) => l.id === selectedId) ?? null);

	const selectedItems = $derived(
		selectedId ? allItems.filter((item) => item.location_id === selectedId) : []
	);

	const displayedLocations = $derived.by(() => {
		const list: Location[] = [];
		for (const loc of allLocations) {
			if (editMode && loc.id === selectedId) {
				if (draftFloor === activeFloor && draftX !== null && draftY !== null) {
					list.push({
						...loc,
						floor: draftFloor,
						map_x: draftX,
						map_y: draftY,
						map_w: draftW,
						map_h: draftH,
						map_color: draftColor
					});
				}
				continue;
			}
			if (loc.floor === activeFloor && loc.map_x !== null && loc.map_y !== null) {
				list.push(loc);
			}
		}
		return list;
	});

	function selectLocation(id: string) {
		selectedId = id;
		const loc = allLocations.find((l) => l.id === id);
		if (loc) {
			draftFloor = loc.floor;
			draftX = loc.map_x;
			draftY = loc.map_y;
			draftW = loc.map_w;
			draftH = loc.map_h;
			draftColor = loc.map_color;
			if (editMode && loc.map_x !== null && loc.map_y !== null) {
				activeFloor = loc.floor;
			}
		}
	}

	function toggleEditMode() {
		editMode = !editMode;
		if (editMode && !selectedId) {
			const fallback = allLocations.find((l) => l.floor === activeFloor) ?? allLocations[0] ?? null;
			if (fallback) selectLocation(fallback.id);
		} else if (editMode && selectedLocation) {
			selectLocation(selectedLocation.id);
		}
	}

	function handleCellClick(x: number, y: number) {
		if (!editMode || !selectedId) return;
		draftFloor = activeFloor;
		draftX = Math.min(x, MAP_GRID_SIZE - draftW);
		draftY = Math.min(y, MAP_GRID_SIZE - draftH);
	}

	function updateSize(axis: 'w' | 'h', value: number) {
		const clamped = Math.max(1, Math.min(MAP_GRID_SIZE, value));
		if (axis === 'w') {
			draftW = clamped;
			if (draftX !== null && draftX + draftW > MAP_GRID_SIZE) {
				draftX = MAP_GRID_SIZE - draftW;
			}
		} else {
			draftH = clamped;
			if (draftY !== null && draftY + draftH > MAP_GRID_SIZE) {
				draftY = MAP_GRID_SIZE - draftH;
			}
		}
	}

	const handleSaveLayout: SubmitFunction = () => {
		saving = true;
		return async ({ update }) => {
			await update({ reset: false });
			saving = false;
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
</script>

<svelte:head>
	<title>Sơ đồ 2D</title>
</svelte:head>

<div class="map-page">
	<PageHeader
		title="Sơ đồ nhà 2D"
		description={editMode
			? 'Chọn vị trí, rồi chạm vào ô trên lưới để di chuyển và bấm Lưu vị trí.'
			: 'Chạm vào từng khu vực để xem đồ bên trong và tăng/giảm nhanh.'}
	>
		{#snippet actions()}
			<Button type="button" variant={editMode ? 'secondary' : 'primary'} onclick={toggleEditMode}>
				{editMode ? 'Xong' : 'Chỉnh sửa sơ đồ'}
			</Button>
		{/snippet}
	</PageHeader>

	{#if data.error}
		<Alert variant="error">{data.error}</Alert>
	{/if}

	<SectionCard>
		<div class="map-toolbar">
			<div class="floor-tabs" role="tablist" aria-label="Chọn tầng">
				{#each floorOptions as floor (floor)}
					<button
						type="button"
						role="tab"
						aria-selected={activeFloor === floor}
						class={['floor-tab', activeFloor === floor && 'active']}
						onclick={() => {
							activeFloor = floor;
							if (editMode && selectedId) {
								draftFloor = floor;
							}
						}}
					>
						Tầng {floor}
					</button>
				{/each}
			</div>

			<div class="legend" aria-label="Chú thích màu cảnh báo">
				<span class="legend-item"><span class="l-dot dot-danger"></span> Hết</span>
				<span class="legend-item"><span class="l-dot dot-warning"></span> Sắp hết</span>
				<span class="legend-item"><span class="l-dot dot-expiry"></span> Hạn dùng</span>
			</div>
		</div>

		<FloorMapGrid
			locations={displayedLocations}
			{statsByLocation}
			{selectedId}
			{editMode}
			onSelectLocation={selectLocation}
			onCellClick={handleCellClick}
		/>

		{#if unplacedLocations.length > 0}
			<div class="unplaced-tray">
				<p class="tray-title">Chưa đặt lên sơ đồ ({unplacedLocations.length}):</p>
				<FilterChips
					options={unplacedChipOptions}
					value={selectedId}
					ariaLabel="Vị trí chưa đặt lên sơ đồ"
					onSelect={(id: string) => {
						if (!editMode) editMode = true;
						selectLocation(id);
					}}
				/>
			</div>
		{/if}
	</SectionCard>

	{#if editMode}
		<SectionCard>
			<div class="card-head">
				<h2>
					{selectedLocation ? `Chỉnh sửa: ${selectedLocation.name}` : 'Chọn vị trí cần sắp xếp'}
				</h2>
			</div>

			<FilterChips
				options={allLocationChipOptions}
				value={selectedId}
				ariaLabel="Chọn vị trí cần sắp xếp"
				onSelect={selectLocation}
			/>

			{#if selectedLocation}
				<form
					method="post"
					action="?/saveLayout"
					class="edit-controls"
					{@attach enhance(handleSaveLayout)}
				>
					<input type="hidden" name="id" value={selectedLocation.id} />
					<input type="hidden" name="map_x" value={draftX ?? ''} />
					<input type="hidden" name="map_y" value={draftY ?? ''} />
					<input type="hidden" name="map_color" value={draftColor} />

					<div class="controls-grid">
						<SelectField
							id="map-floor-select"
							name="floor"
							label="Tầng"
							options={floorSelectOptions}
							value={String(draftFloor)}
							onchange={(e: Event & { currentTarget: HTMLSelectElement }) => {
								draftFloor = Number(e.currentTarget.value);
								activeFloor = draftFloor;
							}}
						/>

						<label class="ctrl-field">
							<span>Rộng ({draftW} ô)</span>
							<input
								type="number"
								name="map_w"
								min="1"
								max={MAP_GRID_SIZE}
								value={draftW}
								oninput={(e) => updateSize('w', Number(e.currentTarget.value))}
							/>
						</label>

						<label class="ctrl-field">
							<span>Cao ({draftH} ô)</span>
							<input
								type="number"
								name="map_h"
								min="1"
								max={MAP_GRID_SIZE}
								value={draftH}
								oninput={(e) => updateSize('h', Number(e.currentTarget.value))}
							/>
						</label>
					</div>

					<div class="color-row">
						<span class="color-label">Màu sắc:</span>
						<div class="swatches">
							{#each MAP_COLORS as color (color.id)}
								<button
									type="button"
									class={['swatch', draftColor === color.id && 'active']}
									style:background-color={color.hex}
									aria-label={color.label}
									title={color.label}
									onclick={() => (draftColor = color.id)}
								></button>
							{/each}
						</div>
					</div>

					<p class="coord-hint">
						{#if draftX !== null && draftY !== null}
							Vị trí nháp: Tầng {draftFloor}, cột {draftX + 1}, hàng {draftY + 1} (cỡ {draftW}×{draftH})
						{:else}
							Chưa có tọa độ — hãy chạm vào một ô trên lưới 8×8 để đặt "{selectedLocation.name}".
						{/if}
					</p>

					<div class="edit-actions">
						<Button type="submit" loading={saving} disabled={draftX === null || draftY === null}>
							{saving ? 'Đang lưu...' : 'Lưu vị trí'}
						</Button>

						{#if selectedLocation.map_x !== null}
							<Button type="submit" variant="ghost" formaction="?/unplaceLocation" loading={saving}>
								Gỡ khỏi sơ đồ
							</Button>
						{/if}
					</div>
				</form>
			{/if}
		</SectionCard>
	{:else if selectedLocation}
		<SectionCard>
			<div class="card-head">
				<div>
					<h2>{selectedLocation.name}</h2>
					<p class="sub">Tầng {selectedLocation.floor} · {selectedItems.length} món</p>
				</div>
				<div class="view-actions">
					<Button
						href={resolve(`/(app)/inventory?add=1&location=${selectedLocation.id}`)}
						size="sm"
					>
						+ Thêm món tại đây
					</Button>
					<Button href={resolve('/(app)/inventory')} variant="link">Xem danh sách</Button>
				</div>
			</div>

			{#if selectedItems.length === 0}
				<p class="empty-text">Chưa có món nào trong "{selectedLocation.name}".</p>
			{:else}
				<ul class="mini-list">
					{#each selectedItems as item (item.id)}
						<li class="mini-row">
							<div class="mini-info">
								<div class="mini-title">
									<strong>{item.name}</strong>
									{#if getStockStatus(item) === 'out'}
										<StatusBadge variant="danger">Hết hàng</StatusBadge>
									{:else if getStockStatus(item) === 'low'}
										<StatusBadge variant="warning">Sắp hết</StatusBadge>
									{:else}
										<StatusBadge variant="success">Còn đủ</StatusBadge>
									{/if}
								</div>
								<p class="mini-meta">
									Ngưỡng: {item.min_quantity > 0
										? `${formatQuantity(item.min_quantity)} ${item.unit}`
										: 'Tắt'}
								</p>
							</div>

							<QuantityStepper
								itemId={item.id}
								itemName={item.name}
								quantity={item.quantity}
								unit={item.unit}
								busy={busyItemId === item.id}
								enhanceFn={makeBusyEnhance(item.id)}
							/>
						</li>
					{/each}
				</ul>
			{/if}
		</SectionCard>
	{/if}

	<Toast notice={form?.notice} />
</div>

<style>
	.map-page {
		width: 100%;
		max-width: 820px;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.map-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		flex-wrap: wrap;
		margin-bottom: 0.9rem;
	}

	.floor-tabs {
		display: inline-flex;
		gap: 0.35rem;
		padding: 0.25rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
	}

	.floor-tab {
		min-height: 34px;
		padding: 0.35rem 0.75rem;
		border-radius: 8px;
		border: none;
		background: transparent;
		color: var(--text-secondary);
		font-size: 0.85rem;
		font-weight: 600;
		cursor: pointer;
	}

	.floor-tab.active {
		background: var(--accent);
		color: #fff;
	}

	.legend {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		font-size: 0.78rem;
		color: var(--text-secondary);
	}

	.legend-item {
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
	}

	.l-dot {
		width: 9px;
		height: 9px;
		border-radius: 50%;
	}

	.dot-danger {
		background: #ef4444;
	}
	.dot-warning {
		background: #f59e0b;
	}
	.dot-expiry {
		background: #ea580c;
	}

	.unplaced-tray {
		margin-top: 1rem;
		padding-top: 0.85rem;
		border-top: 1px solid var(--border-subtle);
	}

	.tray-title {
		margin: 0 0 0.5rem;
		font-size: 0.84rem;
		color: var(--text-secondary);
	}

	.card-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		margin-bottom: 1rem;
		flex-wrap: wrap;
	}

	.card-head h2 {
		margin: 0;
		font-size: 1.15rem;
		font-weight: 700;
	}

	.sub {
		margin: 0.2rem 0 0;
		font-size: 0.84rem;
		color: var(--text-secondary);
	}

	.view-actions {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.edit-controls {
		margin-top: 1rem;
		display: flex;
		flex-direction: column;
		gap: 0.9rem;
	}

	.controls-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 0.75rem;
	}

	.ctrl-field {
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
		font-size: 0.84rem;
		font-weight: 600;
		color: var(--text-primary);
	}

	.ctrl-field input {
		min-height: 46px;
		padding: 0.7rem 0.9rem;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-md);
		background: var(--bg-input);
		color: var(--text-primary);
		font: inherit;
		font-size: 0.95rem;
	}

	.color-row {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.color-label {
		font-size: 0.84rem;
		font-weight: 600;
		color: var(--text-secondary);
	}

	.swatches {
		display: flex;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.swatch {
		width: 30px;
		height: 30px;
		border-radius: 50%;
		border: 2px solid transparent;
		cursor: pointer;
	}

	.swatch.active {
		border-color: #fff;
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.coord-hint {
		margin: 0;
		font-size: 0.84rem;
		color: var(--text-secondary);
	}

	.edit-actions {
		display: flex;
		gap: 0.65rem;
		flex-wrap: wrap;
	}

	.empty-text {
		margin: 0;
		font-size: 0.92rem;
		color: var(--text-secondary);
	}

	.mini-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.mini-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.85rem;
		padding: 0.85rem 1rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
		flex-wrap: wrap;
	}

	.mini-info {
		min-width: 0;
	}

	.mini-title {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.mini-meta {
		margin: 0.2rem 0 0;
		font-size: 0.8rem;
		color: var(--text-secondary);
	}

	@media (max-width: 520px) {
		.controls-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
