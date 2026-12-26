import { fail, redirect } from '@sveltejs/kit';
import { parseFormData, registerSchema } from '#lib/schemas/index.js';
import { apiPost } from '#lib/server/api.js';
import { setSessionCookie, type AuthResponse } from '#lib/server/auth.js';
import { getFormString } from '#lib/utils/validation.js';
import type { Actions } from './$types';

export const actions: Actions = {
	default: async ({ request, cookies, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(registerSchema, data);

		if (!parsed.success) {
			return fail(400, {
				nickname: getFormString(data, 'nickname'),
				email: getFormString(data, 'email'),
				errors: {
					nickname: parsed.fieldErrors.nickname ?? '',
					email: parsed.fieldErrors.email ?? '',
					password: parsed.fieldErrors.password ?? '',
					confirmPassword: parsed.fieldErrors.confirmPassword ?? ''
				},
				notice: {
					type: 'error' as const,
					text: 'Vui lòng kiểm tra lại thông tin đăng ký.'
				}
			});
		}

		const res = await apiPost<AuthResponse>(
			'/api/auth/register',
			{
				nickname: parsed.data.nickname,
				email: parsed.data.email,
				password: parsed.data.password
			},
			{ fetch }
		);

		if (!res.ok) {
			return fail(res.status, {
				nickname: parsed.data.nickname,
				email: parsed.data.email,
				errors: {
					nickname: '',
					email: '',
					password: '',
					confirmPassword: ''
				},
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
