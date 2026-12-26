import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import {
	addShoppingItemSchema,
	changePasswordSchema,
	inviteCodeSchema,
	itemFormSchema,
	loginSchema,
	parseFormData,
	quickRestockSchema,
	registerSchema,
	renameHouseholdSchema,
	saveLocationLayoutSchema,
	toggleShoppingItemSchema,
	unplaceLocationSchema
} from './index.ts';

function toFormData(entries: Record<string, string>): FormData {
	const fd = new FormData();
	for (const [key, value] of Object.entries(entries)) {
		fd.set(key, value);
	}
	return fd;
}

void describe('Zod auth schemas', () => {
	void it('parses valid login and trims email', () => {
		const res = parseFormData(
			loginSchema,
			toFormData({ email: '  alice@example.com ', password: 'secret' })
		);
		assert.equal(res.success, true);
		if (res.success) {
			assert.equal(res.data.email, 'alice@example.com');
			assert.equal(res.data.password, 'secret');
		}
	});

	void it('reports field errors for register mismatch and blank confirm', () => {
		const blank = parseFormData(
			registerSchema,
			toFormData({
				nickname: 'a',
				email: 'bad',
				password: '123',
				confirmPassword: ''
			})
		);
		assert.equal(blank.success, false);
		if (!blank.success) {
			assert.equal(blank.fieldErrors.nickname, 'Biệt danh cần ít nhất 2 ký tự.');
			assert.equal(blank.fieldErrors.email, 'Email không đúng định dạng.');
			assert.equal(blank.fieldErrors.password, 'Mật khẩu cần ít nhất 6 ký tự.');
			assert.equal(blank.fieldErrors.confirmPassword, 'Vui lòng xác nhận mật khẩu.');
		}

		const mismatch = parseFormData(
			changePasswordSchema,
			toFormData({
				currentPassword: 'oldpass',
				newPassword: 'newpassword',
				confirmPassword: 'different'
			})
		);
		assert.equal(mismatch.success, false);
		if (!mismatch.success) {
			assert.equal(mismatch.fieldErrors.confirmPassword, 'Mật khẩu xác nhận không khớp.');
		}
	});
});

void describe('Zod inventory schemas', () => {
	void it('rejects blank required quantity instead of coercing to 0', () => {
		const res = parseFormData(
			itemFormSchema,
			toFormData({
				name: 'Sữa tươi',
				quantity: '   ',
				unit: 'hộp',
				min_quantity: ''
			})
		);
		assert.equal(res.success, false);
		if (!res.success) {
			assert.equal(res.fieldErrors.quantity, 'Số lượng phải là số không âm.');
		}
	});

	void it('defaults optional fields and rejects invalid expires_at', () => {
		const valid = parseFormData(
			itemFormSchema,
			toFormData({
				name: '  Sữa tươi  ',
				quantity: '2',
				unit: ' hộp ',
				min_quantity: '',
				category: '',
				location_id: '',
				expires_at: '',
				note: '  Ít đường '
			})
		);
		assert.equal(valid.success, true);
		if (valid.success) {
			assert.equal(valid.data.name, 'Sữa tươi');
			assert.equal(valid.data.unit, 'hộp');
			assert.equal(valid.data.category, 'Khác');
			assert.equal(valid.data.location_id, null);
			assert.equal(valid.data.min_quantity, 1);
			assert.equal(valid.data.expires_at, null);
			assert.equal(valid.data.note, 'Ít đường');
		}

		const badDate = parseFormData(
			itemFormSchema,
			toFormData({
				name: 'Sữa',
				quantity: '1',
				unit: 'hộp',
				expires_at: '26/12/2026'
			})
		);
		assert.equal(badDate.success, false);
		if (!badDate.success) {
			assert.equal(
				badDate.fieldErrors.expires_at,
				'Hạn sử dụng không đúng định dạng (YYYY-MM-DD).'
			);
		}
	});

	void it('validates 2D map layout bounds and unplace schema', () => {
		const outOfBounds = parseFormData(
			saveLocationLayoutSchema,
			toFormData({
				id: 'loc-1',
				floor: '1',
				map_x: '8',
				map_y: '0',
				map_w: '2',
				map_h: '2'
			})
		);
		assert.equal(outOfBounds.success, false);

		const ok = parseFormData(
			unplaceLocationSchema,
			toFormData({ id: 'loc-1', floor: '', map_w: '', map_h: '', map_color: '' })
		);
		assert.equal(ok.success, true);
		if (ok.success) {
			assert.equal(ok.data.floor, 1);
			assert.equal(ok.data.map_w, 2);
			assert.equal(ok.data.map_h, 2);
			assert.equal(ok.data.map_color, 'indigo');
		}
	});

	void it('validates shopping and household schemas', () => {
		const shop = parseFormData(
			addShoppingItemSchema,
			toFormData({ name: 'Hành lá', quantity: '0', unit: '' })
		);
		assert.equal(shop.success, false);

		const toggle = parseFormData(
			toggleShoppingItemSchema,
			toFormData({ id: 'shop-1', is_checked: 'true' })
		);
		assert.equal(toggle.success, true);
		if (toggle.success) {
			assert.equal(toggle.data.is_checked, true);
		}

		const restock = parseFormData(quickRestockSchema, toFormData({ item_id: 'i-1', quantity: '' }));
		assert.equal(restock.success, true);
		if (restock.success) {
			assert.equal(restock.data.quantity, 1);
		}

		assert.equal(parseFormData(renameHouseholdSchema, toFormData({ name: '   ' })).success, false);
		assert.equal(parseFormData(inviteCodeSchema, toFormData({ code: 'AB23-CD45' })).success, true);
	});
});
