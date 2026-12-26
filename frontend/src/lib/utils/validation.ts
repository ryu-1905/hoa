import { emailSchema, nicknameSchema, passwordSchema } from '../schemas/auth.ts';

function firstIssueMessage(result: {
	success: boolean;
	error?: { issues: Array<{ message: string }> };
}): string {
	return result.success ? '' : (result.error?.issues[0]?.message ?? 'Giá trị không hợp lệ.');
}

export function validateNickname(value: string): string {
	return firstIssueMessage(nicknameSchema.safeParse(value));
}

export function validateEmail(value: string): string {
	return firstIssueMessage(emailSchema.safeParse(value));
}

export function validatePassword(value: string): string {
	return firstIssueMessage(passwordSchema.safeParse(value));
}

export function getFormString(data: FormData, key: string): string {
	const value = data.get(key);
	return typeof value === 'string' ? value : '';
}

export function validateConfirmPassword(password: string, confirmPassword: string): string {
	if (!confirmPassword) return 'Vui lòng xác nhận mật khẩu.';
	if (confirmPassword !== password) return 'Mật khẩu xác nhận không khớp.';
	return '';
}
