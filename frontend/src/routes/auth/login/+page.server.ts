import { fail, redirect } from '@sveltejs/kit';
import { loginSchema, parseFormData } from '#lib/schemas/index.js';
import { apiPost } from '#lib/server/api.js';
import { setSessionCookie, type AuthResponse } from '#lib/server/auth.js';
import { getFormString } from '#lib/utils/validation.js';
import type { Actions } from './$types';

export const actions: Actions = {
	default: async ({ request, cookies, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(loginSchema, data);

		if (!parsed.success) {
			return fail(400, {
				email: getFormString(data, 'email'),
				errors: {
					email: parsed.fieldErrors.email ?? '',
					password: parsed.fieldErrors.password ?? ''
				},
				notice: {
					type: 'error' as const,
					text: 'Vui lòng kiểm tra lại thông tin đăng nhập.'
				}
			});
		}

		const res = await apiPost<AuthResponse>('/api/auth/login', parsed.data, { fetch });

		if (!res.ok) {
			return fail(res.status, {
				email: parsed.data.email,
				errors: { email: '', password: '' },
				notice: {
					type: 'error' as const,
					text: res.message
				}
			});
		}

		setSessionCookie(cookies, res.data.session_token, res.data.expires_at);
		redirect(303, '/');
	}
};
