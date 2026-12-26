import { fail } from '@sveltejs/kit';
import {
	createLocationSchema,
	deleteLocationSchema,
	parseFormData,
	updateLocationSchema
} from '#lib/schemas/index.js';
import { apiDelete, apiGet, apiPatch, apiPost } from '#lib/server/api.js';
import type { LocationResponse, LocationsResponse } from '#lib/types/inventory.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, fetch }) => {
	const res = await apiGet<LocationsResponse>('/api/inventory/locations', {
		token: locals.sessionToken ?? undefined,
		fetch
	});

	if (!res.ok) {
		return {
			locationsData: null,
			error: res.message
		};
	}

	return {
		locationsData: res.data,
		error: null
	};
};

export const actions: Actions = {
	createLocation: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(createLocationSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiPost<LocationResponse>(
			'/api/inventory/locations',
			{ name: parsed.data.name },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: { type: 'success' as const, text: `Đã thêm vị trí "${res.data.location.name}".` }
		};
	},

	updateLocation: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(updateLocationSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiPatch<LocationResponse>(
			`/api/inventory/locations/${parsed.data.id}`,
			{ name: parsed.data.name },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: { type: 'success' as const, text: `Đã đổi tên thành "${res.data.location.name}".` }
		};
	},

	deleteLocation: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(deleteLocationSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiDelete(`/api/inventory/locations/${parsed.data.id}`, {
			token: locals.sessionToken ?? undefined,
			fetch
		});

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: 'Đã xóa vị trí (các món thuộc vị trí này vẫn được giữ nguyên).'
			}
		};
	}
};
