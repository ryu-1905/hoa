import type { Handle } from '@sveltejs/kit/hooks';
import { apiGet } from '#lib/server/api.js';
import { clearSessionCookie, SESSION_COOKIE, type MeResponse } from '#lib/server/auth.js';

export const handle: Handle = async ({ event, resolve }) => {
	const token = event.cookies.get(SESSION_COOKIE) ?? null;
	event.locals.user = null;
	event.locals.sessionToken = null;

	if (token) {
		const res = await apiGet<MeResponse>('/api/auth/me', {
			token,
			fetch: event.fetch
		});

		if (res.ok) {
			event.locals.user = res.data.user;
			event.locals.sessionToken = token;
		} else if (res.status === 401) {
			clearSessionCookie(event.cookies);
		}
	}

	return resolve(event);
};
