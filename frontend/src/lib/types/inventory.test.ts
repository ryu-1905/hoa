import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import {
	formatDateVi,
	formatExpiryLabel,
	formatQuantity,
	formatReasonLabel,
	getExpiryInfo,
	getReasonBadgeVariant,
	getStockStatus,
	type InventoryItem
} from './inventory.ts';

function makeItem(quantity: number, minQuantity: number): InventoryItem {
	return {
		id: 'item-1',
		household_id: 'hh-1',
		location_id: null,
		location_name: null,
		name: 'Món thử',
		category: 'Khác',
		quantity,
		unit: 'cái',
		min_quantity: minQuantity,
		expires_at: null,
		note: '',
		created_at: '2026-12-26T00:00:00Z',
		updated_at: '2026-12-26T00:00:00Z'
	};
}

function isoDateOffset(days: number): string {
	const now = new Date();
	const utc = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate() + days));
	return utc.toISOString().slice(0, 10);
}

void describe('inventory helpers', () => {
	void it('computes stock status including disabled warning threshold', () => {
		assert.equal(getStockStatus(makeItem(0, 2)), 'out');
		assert.equal(getStockStatus(makeItem(0, 0)), 'out');
		assert.equal(getStockStatus(makeItem(2, 2)), 'low');
		assert.equal(getStockStatus(makeItem(1, 0)), 'ok');
		assert.equal(getStockStatus(makeItem(3, 2)), 'ok');
	});

	void it('computes expiry status relative to today UTC', () => {
		assert.equal(getExpiryInfo(null), null);
		assert.equal(getExpiryInfo('bad-date'), null);
		assert.deepEqual(getExpiryInfo(isoDateOffset(-2)), { status: 'expired', daysLeft: -2 });
		assert.deepEqual(getExpiryInfo(isoDateOffset(0)), { status: 'soon', daysLeft: 0 });
		assert.deepEqual(getExpiryInfo(isoDateOffset(7)), { status: 'soon', daysLeft: 7 });
		assert.deepEqual(getExpiryInfo(isoDateOffset(8)), { status: 'ok', daysLeft: 8 });
	});

	void it('formats quantities, dates, and expiry labels', () => {
		assert.equal(formatQuantity(3), '3');
		assert.equal(formatQuantity(1.5), '1.5');
		assert.equal(formatQuantity(1.234), '1.23');

		assert.equal(formatExpiryLabel(-3), 'Quá hạn 3 ngày');
		assert.equal(formatExpiryLabel(0), 'Hết hạn hôm nay');
		assert.equal(formatExpiryLabel(5), 'Còn 5 ngày');

		assert.equal(formatDateVi('2026-12-31'), '31/12/2026');
		assert.equal(formatDateVi('not-a-date'), 'not-a-date');
	});

	void it('maps stock log reasons to Vietnamese labels and badge variants', () => {
		assert.equal(formatReasonLabel('purchased'), 'Mua thêm');
		assert.equal(formatReasonLabel('used'), 'Đã dùng');
		assert.equal(formatReasonLabel('deleted'), 'Đã xóa');
		assert.equal(formatReasonLabel('custom'), 'custom');

		assert.equal(getReasonBadgeVariant('created'), 'success');
		assert.equal(getReasonBadgeVariant('purchased'), 'success');
		assert.equal(getReasonBadgeVariant('used'), 'warning');
		assert.equal(getReasonBadgeVariant('expired'), 'danger');
		assert.equal(getReasonBadgeVariant('deleted'), 'danger');
		assert.equal(getReasonBadgeVariant('adjusted'), 'neutral');
	});
});
