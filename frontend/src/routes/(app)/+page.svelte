<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import { resolve } from '$app/paths';
	import { Alert, Button, SectionCard, StatusBadge, Toast } from '#lib/components/index.js';
	import {
		formatDateVi,
		formatExpiryLabel,
		formatQuantity,
		getExpiryInfo,
		getStockStatus
	} from '#lib/types/inventory.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();
	let restockingId = $state('');

	function makeRestockEnhance(id: string): SubmitFunction {
		return () => {
			restockingId = id;
			return async ({ update }) => {
				await update({ reset: false });
				restockingId = '';
			};
		};
	}

	const summary = $derived(data.dashboard?.summary);
	const needBuyCount = $derived(summary ? summary.out_of_stock_count + summary.low_stock_count : 0);
	const expiringCount = $derived(summary ? summary.expired_count + summary.expiring_soon_count : 0);
</script>

<svelte:head>
	<title>Trang chủ</title>
</svelte:head>

<div class="dashboard">
	<SectionCard class="hero-card">
		<div class="hero-top">
			<div>
				<p class="hero-kicker">{data.dashboard?.household.name ?? 'Kho gia đình'}</p>
				<h1>Xin chào, {data.user.nickname}</h1>
			</div>
			<div class="hero-actions">
				<Button href={resolve('/(app)/inventory')} size="sm">Mở kho đồ</Button>
				<Button href={resolve('/(app)/inventory?add=1')} variant="secondary" size="sm">
					+ Thêm món
				</Button>
			</div>
		</div>
	</SectionCard>

	{#if data.error}
		<Alert variant="error">{data.error}</Alert>
	{:else if data.dashboard && summary}
		<div class="stats-grid">
			<a href={resolve('/(app)/inventory?status=need_buy')} class="stat-card stat-warn">
				<span class="stat-label">Cần mua sớm</span>
				<strong class="stat-value">{needBuyCount}</strong>
				<span class="stat-sub">
					{summary.out_of_stock_count} hết hàng · {summary.low_stock_count} sắp hết
				</span>
			</a>

			<a href={resolve('/(app)/inventory?status=expiring')} class="stat-card stat-danger">
				<span class="stat-label">Hạn sử dụng</span>
				<strong class="stat-value">{expiringCount}</strong>
				<span class="stat-sub">
					{summary.expired_count} quá hạn · {summary.expiring_soon_count} sắp hết hạn
				</span>
			</a>

			<a href={resolve('/(app)/inventory')} class="stat-card">
				<span class="stat-label">Tổng số món</span>
				<strong class="stat-value">{summary.total_items}</strong>
				<span class="stat-sub">Quản lý toàn bộ đồ trong nhà</span>
			</a>
		</div>

		<SectionCard>
			<div class="section-head">
				<h2>Cần mua sớm</h2>
				<a href={resolve('/(app)/inventory?status=need_buy')} class="section-link">Xem tất cả</a>
			</div>

			{#if data.dashboard.urgent_items.length === 0}
				<p class="empty-text">
					{#if summary.total_items === 0}
						Kho đồ chưa có món nào. Hãy bấm <strong>Mở kho đồ</strong> để thêm món đầu tiên!
					{:else}
						Tuyệt vời! Hiện không có món nào hết hoặc sắp hết.
					{/if}
				</p>
			{:else}
				<ul class="item-list">
					{#each data.dashboard.urgent_items.slice(0, 8) as item (item.id)}
						<li class="item-row">
							<div class="item-info">
								<div class="item-title-line">
									<span class="item-name">{item.name}</span>
									<StatusBadge variant={getStockStatus(item) === 'out' ? 'danger' : 'warning'}>
										{getStockStatus(item) === 'out' ? 'Hết hàng' : 'Sắp hết'}
									</StatusBadge>
								</div>
								<p class="item-meta">
									{item.location_name ?? 'Chưa gán vị trí'} · Ngưỡng: {formatQuantity(
										item.min_quantity
									)}
									{item.unit}
								</p>
							</div>
							<div class="urgent-right">
								<div class="item-qty">
									<strong>{formatQuantity(item.quantity)}</strong>
									<span>{item.unit}</span>
								</div>
								<form
									method="post"
									action="?/quickRestock"
									{@attach enhance(makeRestockEnhance(item.id))}
								>
									<input type="hidden" name="item_id" value={item.id} />
									<input type="hidden" name="quantity" value="1" />
									<Button type="submit" variant="secondary" loading={restockingId === item.id}>
										Đã mua +1
									</Button>
								</form>
							</div>
						</li>
					{/each}
				</ul>
			{/if}
		</SectionCard>

		{#if data.dashboard.expiring_items.length > 0}
			<SectionCard>
				<div class="section-head">
					<h2>Sắp hết hạn & quá hạn (≤ 7 ngày)</h2>
					<a href={resolve('/(app)/inventory?status=expiring')} class="section-link">Xem tất cả</a>
				</div>

				<ul class="item-list">
					{#each data.dashboard.expiring_items.slice(0, 6) as item (item.id)}
						<li class="item-row">
							<div class="item-info">
								<div class="item-title-line">
									<span class="item-name">{item.name}</span>
									{#if item.expires_at && getExpiryInfo(item.expires_at)}
										<StatusBadge
											variant={getExpiryInfo(item.expires_at)?.status === 'expired'
												? 'danger'
												: 'warning'}
										>
											{formatExpiryLabel(getExpiryInfo(item.expires_at)!.daysLeft)}
										</StatusBadge>
									{/if}
								</div>
								<p class="item-meta">
									{item.location_name ?? 'Chưa gán vị trí'}
									{#if item.expires_at}
										· HSD: {formatDateVi(item.expires_at)}
									{/if}
								</p>
							</div>
							<div class="item-qty">
								<strong>{formatQuantity(item.quantity)}</strong>
								<span>{item.unit}</span>
							</div>
						</li>
					{/each}
				</ul>
			</SectionCard>
		{/if}
	{/if}

	<Toast notice={form?.notice} />
</div>

<style>
	.dashboard {
		width: 100%;
		max-width: 820px;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.hero-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		flex-wrap: wrap;
	}

	.hero-kicker {
		margin: 0 0 0.25rem;
		font-size: 0.85rem;
		font-weight: 600;
		color: #a5b4fc;
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}

	.hero-top h1 {
		margin: 0;
		font-size: 1.55rem;
		font-weight: 700;
		letter-spacing: -0.02em;
	}

	.hero-actions {
		display: flex;
		align-items: center;
		gap: 0.65rem;
		flex-wrap: wrap;
	}

	.stat-card:focus-visible,
	.section-link:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.stats-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 1rem;
	}

	.stat-card {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
		padding: 1.2rem;
		border-radius: var(--radius-lg);
		background: var(--bg-surface);
		border: 1px solid var(--border-subtle);
		box-shadow: var(--shadow-card);
		text-decoration: none;
		color: inherit;
		transition:
			border-color 140ms ease,
			transform 120ms ease;
	}

	.stat-card:hover {
		border-color: var(--border-strong);
		transform: translateY(-1px);
	}

	.stat-warn {
		border-color: rgba(251, 191, 36, 0.25);
	}

	.stat-danger {
		border-color: rgba(248, 113, 113, 0.25);
	}

	.stat-label {
		font-size: 0.85rem;
		font-weight: 600;
		color: var(--text-secondary);
	}

	.stat-value {
		font-size: 2rem;
		font-weight: 800;
		letter-spacing: -0.03em;
		line-height: 1.1;
		color: var(--text-primary);
	}

	.stat-sub {
		font-size: 0.8rem;
		color: var(--text-muted);
	}

	.section-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		margin-bottom: 1rem;
	}

	.section-head h2 {
		margin: 0;
		font-size: 1.15rem;
		font-weight: 700;
	}

	.section-link {
		font-size: 0.875rem;
		font-weight: 600;
		color: #a5b4fc;
		text-decoration: none;
	}

	.section-link:hover {
		text-decoration: underline;
	}

	.empty-text {
		margin: 0;
		font-size: 0.92rem;
		color: var(--text-secondary);
		line-height: 1.5;
	}

	.item-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.item-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 0.85rem 1rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
	}

	.item-info {
		min-width: 0;
	}

	.item-title-line {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.item-name {
		font-weight: 600;
		font-size: 0.96rem;
		color: var(--text-primary);
	}

	.item-meta {
		margin: 0.25rem 0 0;
		font-size: 0.82rem;
		color: var(--text-secondary);
	}

	.urgent-right {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		flex-shrink: 0;
	}

	.item-qty {
		display: flex;
		align-items: baseline;
		gap: 0.28rem;
		flex-shrink: 0;
		color: var(--text-secondary);
		font-size: 0.85rem;
	}

	.item-qty strong {
		font-size: 1.15rem;
		color: var(--text-primary);
	}

	@media (max-width: 680px) {
		.stats-grid {
			grid-template-columns: 1fr;
		}
		.item-row {
			flex-wrap: wrap;
		}
		.urgent-right {
			width: 100%;
			justify-content: space-between;
			padding-top: 0.5rem;
			border-top: 1px solid var(--border-subtle);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.stat-card {
			transition: none;
		}
	}
</style>
