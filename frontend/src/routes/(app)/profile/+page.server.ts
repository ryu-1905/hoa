import { fail } from '@sveltejs/kit';
import { changePasswordSchema, parseFormData, updateProfileSchema } from '#lib/schemas/index.js';
import { apiPatch } from '#lib/server/api.js';
import type { MeResponse } from '#lib/server/auth.js';
import type { Actions } from './$types';

export const actions: Actions = {
	updateProfile: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(updateProfileSchema, data);

		if (!parsed.success) {
			return fail(400, {
				section: 'profile' as const,
				errors: { nickname: parsed.fieldErrors.nickname ?? '' },
				notice: {
					type: 'error' as const,
					text: 'Vui lòng kiểm tra lại biệt danh.'
				}
			});
		}

		const res = await apiPatch<MeResponse>(
			'/api/auth/profile',
			{ nickname: parsed.data.nickname },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, {
				section: 'profile' as const,
				errors: { nickname: '' },
				notice: {
					type: 'error' as const,
					text: res.message
				}
			});
		}

		return {
			section: 'profile' as const,
			notice: {
				type: 'success' as const,
				text: 'Đã cập nhật hồ sơ thành công.'
			}
		};
	},

	changePassword: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(changePasswordSchema, data);

		if (!parsed.success) {
			return fail(400, {
				section: 'password' as const,
				errors: {
					currentPassword: parsed.fieldErrors.currentPassword ?? '',
					newPassword: parsed.fieldErrors.newPassword ?? '',
					confirmPassword: parsed.fieldErrors.confirmPassword ?? ''
				},
				notice: {
					type: 'error' as const,
					text: 'Vui lòng kiểm tra lại thông tin đổi mật khẩu.'
				}
			});
		}

		const res = await apiPatch(
			'/api/auth/password',
			{
				current_password: parsed.data.currentPassword,
				new_password: parsed.data.newPassword
			},
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, {
				section: 'password' as const,
				errors: {
					currentPassword: '',
					newPassword: '',
					confirmPassword: ''
				},
				notice: {
					type: 'error' as const,
					text: res.message
				}
			});
		}

		return {
			section: 'password' as const,
			notice: {
				type: 'success' as const,
				text: 'Đã đổi mật khẩu thành công. Các thiết bị khác đã được đăng xuất.'
			}
		};
	}
};
