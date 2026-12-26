import { dev } from '$app/env';
import type { Cookies } from '@sveltejs/kit';

export interface AuthUser {
	id: string;
	nickname: string;
	email: string;
	created_at: string;
}

export interface AuthResponse {
	user: AuthUser;
	session_token: string;
	expires_at: string;
}

export interface MeResponse {
	user: AuthUser;
}

export const SESSION_COOKIE = 'hoa_session';

export function setSessionCookie(cookies: Cookies, token: string, expiresAt: string): void {
	cookies.set(SESSION_COOKIE, token, {
		path: '/',
		httpOnly: true,
		sameSite: 'lax',
		secure: !dev,
		expires: new Date(expiresAt)
	});
}

export function clearSessionCookie(cookies: Cookies): void {
	cookies.delete(SESSION_COOKIE, { path: '/' });
}
