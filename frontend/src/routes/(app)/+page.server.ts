import { fail } from '@sveltejs/kit';
import { parseFormData, quickRestockSchema } from '#lib/schemas/index.js';
import { apiGet, apiPost } from '#lib/server/api.js';
import type { DashboardResponse, ItemResponse } from '#lib/types/inventory.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, fetch }) => {
	const res = await apiGet<DashboardResponse>('/api/inventory/dashboard', {
		token: locals.sessionToken ?? undefined,
		fetch
	});

	if (!res.ok) {
		return {
			dashboard: null,
			error: res.message
		};
	}

	return {
		dashboard: res.data,
		error: null
	};
};

export const actions: Actions = {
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
				note: 'Mua nhanh từ Trang chủ'
			},
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, {
				notice: { type: 'error' as const, text: res.message }
			});
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã nhập thêm ${parsed.data.quantity} ${res.data.item.unit} "${res.data.item.name}" vào kho.`
			}
		};
	}
};
