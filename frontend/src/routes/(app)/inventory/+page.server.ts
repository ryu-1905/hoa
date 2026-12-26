import { fail } from '@sveltejs/kit';
import {
	adjustQuantitySchema,
	deleteItemSchema,
	itemFormSchema,
	parseFormData,
	updateItemFormSchema
} from '#lib/schemas/index.js';
import { apiDelete, apiGet, apiPatch, apiPost } from '#lib/server/api.js';
import type { ItemResponse, ItemsResponse } from '#lib/types/inventory.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, fetch }) => {
	const res = await apiGet<ItemsResponse>('/api/inventory/items', {
		token: locals.sessionToken ?? undefined,
		fetch
	});

	if (!res.ok) {
		return {
			inventory: null,
			error: res.message
		};
	}

	return {
		inventory: res.data,
		error: null
	};
};

export const actions: Actions = {
	createItem: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(itemFormSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiPost<ItemResponse>('/api/inventory/items', parsed.data, {
			token: locals.sessionToken ?? undefined,
			fetch
		});

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: { type: 'success' as const, text: `Đã thêm "${res.data.item.name}" vào kho.` }
		};
	},

	updateItem: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(updateItemFormSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const { id, ...payload } = parsed.data;
		const res = await apiPatch<ItemResponse>(`/api/inventory/items/${id}`, payload, {
			token: locals.sessionToken ?? undefined,
			fetch
		});

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: { type: 'success' as const, text: `Đã cập nhật "${res.data.item.name}".` }
		};
	},

	adjustQuantity: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(adjustQuantitySchema, data);
		if (!parsed.success) {
			return fail(400, {
				notice: { type: 'error' as const, text: parsed.firstError }
			});
		}

		const res = await apiPatch<ItemResponse>(
			`/api/inventory/items/${parsed.data.id}/adjust`,
			{ delta: parsed.data.delta },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return { notice: null };
	},

	deleteItem: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(deleteItemSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiDelete(`/api/inventory/items/${parsed.data.id}`, {
			token: locals.sessionToken ?? undefined,
			fetch
		});

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: { type: 'success' as const, text: 'Đã xóa món đồ khỏi kho.' }
		};
	}
};
