import { fail } from '@sveltejs/kit';
import {
	addShoppingItemSchema,
	deleteShoppingItemSchema,
	parseFormData,
	queueFromInventorySchema,
	quickRestockSchema,
	toggleShoppingItemSchema
} from '#lib/schemas/index.js';
import { apiDelete, apiGet, apiPatch, apiPost } from '#lib/server/api.js';
import type {
	CompleteCheckedResponse,
	ItemResponse,
	ShoppingItemResponse,
	ShoppingListResponse
} from '#lib/types/inventory.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, fetch }) => {
	const res = await apiGet<ShoppingListResponse>('/api/inventory/shopping', {
		token: locals.sessionToken ?? undefined,
		fetch
	});

	if (!res.ok) {
		return { shopping: null, error: res.message };
	}

	return { shopping: res.data, error: null };
};

export const actions: Actions = {
	addItem: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(addShoppingItemSchema, data);

		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiPost<ShoppingItemResponse>(
			'/api/inventory/shopping',
			{ item_id: null, ...parsed.data },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã thêm "${res.data.shopping_item.name}" vào danh sách đi chợ.`
			}
		};
	},

	queueFromInventory: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(queueFromInventorySchema, data);

		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiPost<ShoppingItemResponse>(
			'/api/inventory/shopping',
			{ ...parsed.data, note: '' },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã thêm "${parsed.data.name}" vào danh sách cần mua.`
			}
		};
	},

	quickRestock: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(quickRestockSchema, data);

		if (!parsed.success) {
			return fail(400, {
				notice: { type: 'error' as const, text: parsed.firstError }
			});
		}

		const res = await apiPost<ItemResponse>(
			'/api/inventory/shopping/restock',
			{
				item_id: parsed.data.item_id,
				quantity: parsed.data.quantity,
				note: 'Mua nhanh từ trang Đi chợ'
			},
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã nhập thêm ${parsed.data.quantity} ${res.data.item.unit} "${res.data.item.name}" vào kho.`
			}
		};
	},

	toggleItem: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(toggleShoppingItemSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiPatch<ShoppingItemResponse>(
			`/api/inventory/shopping/${parsed.data.id}/toggle`,
			{ is_checked: parsed.data.is_checked },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return { notice: null };
	},

	deleteItem: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(deleteShoppingItemSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiDelete(`/api/inventory/shopping/${parsed.data.id}`, {
			token: locals.sessionToken ?? undefined,
			fetch
		});

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return { notice: null };
	},

	completeChecked: async ({ locals, fetch }) => {
		const res = await apiPost<CompleteCheckedResponse>(
			'/api/inventory/shopping/complete-checked',
			{ create_missing_items: true },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã đồng bộ ${res.data.synced_count} món đã mua vào kho đồ!`
			}
		};
	}
};
