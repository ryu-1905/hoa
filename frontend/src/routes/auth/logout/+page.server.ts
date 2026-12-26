import { redirect } from '@sveltejs/kit';
import { apiPost } from '#lib/server/api.js';
import { clearSessionCookie } from '#lib/server/auth.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = () => {
	redirect(303, '/');
};

export const actions: Actions = {
	default: async ({ locals, cookies, fetch }) => {
		if (locals.sessionToken) {
			await apiPost('/api/auth/logout', undefined, {
				token: locals.sessionToken,
				fetch
			});
		}

		clearSessionCookie(cookies);
		redirect(303, '/auth/login');
	}
};
