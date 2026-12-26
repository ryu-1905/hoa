import { apiGet } from '#lib/server/api.js';
import type { StockLogsResponse } from '#lib/types/inventory.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, fetch }) => {
	const res = await apiGet<StockLogsResponse>('/api/inventory/logs?limit=80', {
		token: locals.sessionToken ?? undefined,
		fetch
	});

	if (!res.ok) {
		return { history: null, error: res.message };
	}

	return { history: res.data, error: null };
};
