import { fail } from '@sveltejs/kit';
import {
	adjustQuantitySchema,
	parseFormData,
	saveLocationLayoutSchema,
	unplaceLocationSchema
} from '#lib/schemas/index.js';
import { apiGet, apiPatch } from '#lib/server/api.js';
import type { ItemResponse, ItemsResponse, LocationResponse } from '#lib/types/inventory.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, fetch }) => {
	const res = await apiGet<ItemsResponse>('/api/inventory/items', {
		token: locals.sessionToken ?? undefined,
		fetch
	});

	if (!res.ok) {
		return { inventory: null, error: res.message };
	}

	return { inventory: res.data, error: null };
};

export const actions: Actions = {
	saveLayout: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(saveLocationLayoutSchema, data);

		if (!parsed.success) {
			return fail(400, {
				notice: { type: 'error' as const, text: parsed.firstError }
			});
		}

		const { id, ...layout } = parsed.data;
		const res = await apiPatch<LocationResponse>(`/api/inventory/locations/${id}/layout`, layout, {
			token: locals.sessionToken ?? undefined,
			fetch
		});

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã lưu vị trí "${res.data.location.name}" trên sơ đồ Tầng ${res.data.location.floor}.`
			}
		};
	},

	unplaceLocation: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(unplaceLocationSchema, data);

		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const { id, ...layout } = parsed.data;
		const res = await apiPatch<LocationResponse>(
			`/api/inventory/locations/${id}/layout`,
			{ ...layout, map_x: null, map_y: null },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã gỡ "${res.data.location.name}" khỏi sơ đồ 2D (vẫn giữ nguyên danh sách đồ).`
			}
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
	}
};
