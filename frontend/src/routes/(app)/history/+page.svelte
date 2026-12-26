<script lang="ts">
	import {
		Alert,
		FilterChips,
		PageHeader,
		SectionCard,
		StatusBadge,
		type FilterChipOption
	} from '#lib/components/index.js';
	import {
		formatDateTimeVi,
		formatQuantity,
		formatReasonLabel,
		getReasonBadgeVariant
	} from '#lib/types/inventory.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	type ReasonFilter = 'all' | 'purchased' | 'used' | 'adjusted' | 'lifecycle';
	let filter = $state<ReasonFilter>('all');
	const filterOptions: FilterChipOption[] = [
		{ value: 'all', label: 'Tất cả' },
		{ value: 'purchased', label: 'Mua thêm' },
		{ value: 'used', label: 'Đã dùng' },
		{ value: 'adjusted', label: 'Điều chỉnh' },
		{ value: 'lifecycle', label: 'Tạo / Xóa' }
	];

	const logs = $derived(data.history?.logs ?? []);
	const filteredLogs = $derived.by(() => {
		if (filter === 'all') return logs;
		if (filter === 'lifecycle') {
			return logs.filter((l) => l.reason === 'created' || l.reason === 'deleted');
		}
		return logs.filter((l) => l.reason === filter);
	});
</script>

<svelte:head>
	<title>Lịch sử kho</title>
</svelte:head>

<div class="history-page">
	<PageHeader
		title="Lịch sử nhập / xuất"
		description={`Theo dõi mọi thay đổi số lượng trong ${data.history?.household.name ?? 'hộ gia đình'}.`}
	/>

	{#if data.error}
		<Alert variant="error">{data.error}</Alert>
	{/if}

	<SectionCard>
		<div class="filters-wrap">
			<FilterChips
				options={filterOptions}
				value={filter}
				ariaLabel="Lọc lịch sử"
				onSelect={(v) => (filter = v as ReasonFilter)}
			/>
		</div>

		{#if filteredLogs.length === 0}
			<p class="empty-text">Chưa có lịch sử phù hợp.</p>
		{:else}
			<ul class="log-list">
				{#each filteredLogs as log (log.id)}
					<li class="log-row">
						<div class="log-main">
							<div class="log-title-line">
								<strong class="log-item">{log.item_name}</strong>
								<StatusBadge variant={getReasonBadgeVariant(log.reason)}>
									{formatReasonLabel(log.reason)}
								</StatusBadge>
							</div>
							<p class="log-meta">
								{log.actor_nickname} · {formatDateTimeVi(log.created_at)}
								{#if log.note}
									· {log.note}
								{/if}
							</p>
						</div>

						<div class="log-delta">
							<strong class={['delta-value', log.delta > 0 ? 'pos' : log.delta < 0 ? 'neg' : '']}>
								{log.delta > 0 ? '+' : ''}{formatQuantity(log.delta)}
								{log.unit}
							</strong>
							<span class="after-text">Còn {formatQuantity(log.quantity_after)} {log.unit}</span>
						</div>
					</li>
				{/each}
			</ul>
		{/if}
	</SectionCard>
</div>

<style>
	.history-page {
		width: 100%;
		max-width: 820px;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.filters-wrap {
		margin-bottom: 1.2rem;
	}

	.empty-text {
		margin: 0;
		padding: 1.25rem 0;
		text-align: center;
		font-size: 0.92rem;
		color: var(--text-secondary);
	}

	.log-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.log-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 0.85rem 1rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
	}

	.log-main {
		min-width: 0;
	}

	.log-title-line {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.log-item {
		font-size: 0.96rem;
		color: var(--text-primary);
	}

	.log-meta {
		margin: 0.25rem 0 0;
		font-size: 0.8rem;
		color: var(--text-secondary);
	}

	.log-delta {
		text-align: right;
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
		flex-shrink: 0;
	}

	.delta-value {
		font-size: 0.98rem;
		color: var(--text-primary);
	}

	.delta-value.pos {
		color: var(--success-text);
	}

	.delta-value.neg {
		color: var(--danger);
	}

	.after-text {
		font-size: 0.78rem;
		color: var(--text-muted);
	}

	@media (max-width: 480px) {
		.log-row {
			flex-direction: column;
			align-items: flex-start;
		}
		.log-delta {
			text-align: left;
			flex-direction: row;
			align-items: baseline;
			gap: 0.6rem;
		}
	}
</style>
