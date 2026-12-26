import { z } from 'zod';

export const nicknameSchema = z
	.string()
	.trim()
	.min(1, 'Vui lòng nhập biệt danh.')
	.min(2, 'Biệt danh cần ít nhất 2 ký tự.')
	.max(50, 'Biệt danh tối đa 50 ký tự.');

export const emailSchema = z
	.string()
	.trim()
	.min(1, 'Vui lòng nhập email.')
	.pipe(z.email('Email không đúng định dạng.'));

export const passwordSchema = z
	.string()
	.min(1, 'Vui lòng nhập mật khẩu.')
	.min(6, 'Mật khẩu cần ít nhất 6 ký tự.')
	.max(128, 'Mật khẩu tối đa 128 ký tự.');

export const loginSchema = z.object({
	email: emailSchema,
	password: passwordSchema
});

export const registerSchema = z
	.object({
		nickname: nicknameSchema,
		email: emailSchema,
		password: passwordSchema,
		confirmPassword: z.string()
	})
	.superRefine((data, ctx) => {
		if (!data.confirmPassword) {
			ctx.addIssue({
				code: 'custom',
				path: ['confirmPassword'],
				message: 'Vui lòng xác nhận mật khẩu.'
			});
		} else if (data.confirmPassword !== data.password) {
			ctx.addIssue({
				code: 'custom',
				path: ['confirmPassword'],
				message: 'Mật khẩu xác nhận không khớp.'
			});
		}
	});

export const updateProfileSchema = z.object({
	nickname: nicknameSchema
});

export const changePasswordSchema = z
	.object({
		currentPassword: z.string().min(1, 'Vui lòng nhập mật khẩu hiện tại.'),
		newPassword: passwordSchema,
		confirmPassword: z.string()
	})
	.superRefine((data, ctx) => {
		if (!data.confirmPassword) {
			ctx.addIssue({
				code: 'custom',
				path: ['confirmPassword'],
				message: 'Vui lòng xác nhận mật khẩu.'
			});
		} else if (data.confirmPassword !== data.newPassword) {
			ctx.addIssue({
				code: 'custom',
				path: ['confirmPassword'],
				message: 'Mật khẩu xác nhận không khớp.'
			});
		}
	});
