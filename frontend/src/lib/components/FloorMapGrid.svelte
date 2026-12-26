<script lang="ts">
	import { MAP_GRID_SIZE, type Location, type LocationMapStats } from '#lib/types/inventory.js';

	interface Props {
		locations: Location[];
		statsByLocation: Record<string, LocationMapStats>;
		selectedId: string;
		editMode: boolean;
		onSelectLocation: (id: string) => void;
		onCellClick: (x: number, y: number) => void;
	}

	let { locations, statsByLocation, selectedId, editMode, onSelectLocation, onCellClick }: Props =
		$props();

	const totalCells = MAP_GRID_SIZE * MAP_GRID_SIZE;
	const cellIndexes = Array.from({ length: totalCells }, (_, i) => i);
</script>

<div class="floor-grid-wrap">
	<div
		class={['floor-grid', editMode && 'is-editing']}
		style:--grid-size={MAP_GRID_SIZE}
		role="group"
		aria-label="Sơ đồ 2D các vị trí trong nhà"
	>
		{#each cellIndexes as idx (idx)}
			{#if editMode}
				<button
					type="button"
					class="grid-cell interactive"
					style:grid-column={(idx % MAP_GRID_SIZE) + 1}
					style:grid-row={Math.floor(idx / MAP_GRID_SIZE) + 1}
					aria-label={`Đặt tại ô cột ${(idx % MAP_GRID_SIZE) + 1}, hàng ${Math.floor(idx / MAP_GRID_SIZE) + 1}`}
					onclick={() => onCellClick(idx % MAP_GRID_SIZE, Math.floor(idx / MAP_GRID_SIZE))}
				></button>
			{:else}
				<div
					class="grid-cell"
					style:grid-column={(idx % MAP_GRID_SIZE) + 1}
					style:grid-row={Math.floor(idx / MAP_GRID_SIZE) + 1}
					aria-hidden="true"
				></div>
			{/if}
		{/each}

		{#each locations as loc (loc.id)}
			{#if loc.map_x !== null && loc.map_y !== null}
				<button
					type="button"
					class={['map-block', selectedId === loc.id && 'selected', editMode && 'editing']}
					data-color={loc.map_color}
					style:grid-column={`${loc.map_x + 1} / span ${loc.map_w}`}
					style:grid-row={`${loc.map_y + 1} / span ${loc.map_h}`}
					aria-pressed={selectedId === loc.id}
					onclick={() => onSelectLocation(loc.id)}
				>
					<span class="block-name">{loc.name}</span>
					<span class="block-count">{statsByLocation[loc.id]?.total ?? 0} món</span>

					{#if (statsByLocation[loc.id]?.out ?? 0) > 0 || (statsByLocation[loc.id]?.low ?? 0) > 0 || (statsByLocation[loc.id]?.expiring ?? 0) > 0}
						<span class="block-alerts">
							{#if (statsByLocation[loc.id]?.out ?? 0) > 0}
								<span class="alert-dot dot-danger" title="Hết hàng">
									{statsByLocation[loc.id].out}
								</span>
							{/if}
							{#if (statsByLocation[loc.id]?.low ?? 0) > 0}
								<span class="alert-dot dot-warning" title="Sắp hết">
									{statsByLocation[loc.id].low}
								</span>
							{/if}
							{#if (statsByLocation[loc.id]?.expiring ?? 0) > 0}
								<span class="alert-dot dot-expiry" title="Sắp hết hạn">
									!{statsByLocation[loc.id].expiring}
								</span>
							{/if}
						</span>
					{/if}
				</button>
			{/if}
		{/each}
	</div>
</div>

<style>
	.floor-grid-wrap {
		width: 100%;
		overflow: hidden;
	}

	.floor-grid {
		position: relative;
		width: 100%;
		aspect-ratio: 1 / 1;
		max-height: 540px;
		display: grid;
		grid-template-columns: repeat(var(--grid-size), minmax(0, 1fr));
		grid-template-rows: repeat(var(--grid-size), minmax(0, 1fr));
		gap: 4px;
		padding: 6px;
		border-radius: var(--radius-md);
		background: #080c14;
		border: 1px solid var(--border-subtle);
	}

	.grid-cell {
		border-radius: 6px;
		background: rgba(148, 163, 184, 0.04);
		border: 1px dashed rgba(148, 163, 184, 0.08);
		padding: 0;
	}

	.grid-cell.interactive {
		cursor: crosshair;
		border-color: rgba(129, 140, 248, 0.18);
		transition:
			background-color 120ms ease,
			border-color 120ms ease;
	}

	.grid-cell.interactive:hover {
		background: rgba(99, 102, 241, 0.18);
		border-color: rgba(129, 140, 248, 0.65);
	}

	.map-block {
		--block-rgb: 99, 102, 241;
		z-index: 2;
		position: relative;
		min-width: 0;
		min-height: 0;
		padding: 0.45rem;
		border-radius: 10px;
		border: 1.5px solid rgba(var(--block-rgb), 0.55);
		background: rgba(var(--block-rgb), 0.22);
		color: var(--text-primary);
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.15rem;
		text-align: center;
		cursor: pointer;
		overflow: hidden;
		transition:
			transform 120ms ease,
			background-color 140ms ease,
			border-color 140ms ease,
			box-shadow 140ms ease;
	}

	.map-block[data-color='indigo'] {
		--block-rgb: 99, 102, 241;
	}
	.map-block[data-color='sky'] {
		--block-rgb: 14, 165, 233;
	}
	.map-block[data-color='cyan'] {
		--block-rgb: 6, 182, 212;
	}
	.map-block[data-color='teal'] {
		--block-rgb: 20, 184, 166;
	}
	.map-block[data-color='emerald'] {
		--block-rgb: 16, 185, 129;
	}
	.map-block[data-color='amber'] {
		--block-rgb: 245, 158, 11;
	}
	.map-block[data-color='rose'] {
		--block-rgb: 244, 63, 94;
	}
	.map-block[data-color='violet'] {
		--block-rgb: 139, 92, 246;
	}

	.map-block:hover {
		background: rgba(var(--block-rgb), 0.34);
		border-color: rgba(var(--block-rgb), 0.9);
	}

	.map-block.selected {
		z-index: 4;
		background: rgba(var(--block-rgb), 0.4);
		border-color: #fff;
		box-shadow: 0 0 0 3px rgba(var(--block-rgb), 0.45);
	}

	.map-block.editing {
		border-style: dashed;
	}

	.map-block:focus-visible,
	.grid-cell.interactive:focus-visible {
		outline: 2px solid #fff;
		outline-offset: 1px;
	}

	.block-name {
		font-size: clamp(0.72rem, 2.2vw, 0.92rem);
		font-weight: 700;
		line-height: 1.15;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
	}

	.block-count {
		font-size: clamp(0.65rem, 1.8vw, 0.78rem);
		color: rgba(241, 245, 249, 0.82);
	}

	.block-alerts {
		position: absolute;
		top: 4px;
		right: 4px;
		display: inline-flex;
		gap: 2px;
	}

	.alert-dot {
		min-width: 17px;
		height: 17px;
		padding: 0 4px;
		border-radius: 999px;
		font-size: 0.65rem;
		font-weight: 800;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		color: #fff;
	}

	.dot-danger {
		background: #ef4444;
	}

	.dot-warning {
		background: #f59e0b;
		color: #0b0f17;
	}

	.dot-expiry {
		background: #ea580c;
	}

	@media (prefers-reduced-motion: reduce) {
		.grid-cell.interactive,
		.map-block {
			transition: none;
		}
	}
</style>
