import type { z } from 'zod';

export function formDataToObject(data: FormData): Record<string, string> {
	const result: Record<string, string> = {};
	for (const [key, value] of data.entries()) {
		if (typeof value === 'string') {
			result[key] = value;
		}
	}
	return result;
}

export function getFieldErrors(error: z.ZodError): Record<string, string> {
	const fieldErrors: Record<string, string> = {};
	for (const issue of error.issues) {
		const field = issue.path[0];
		if (field !== undefined) {
			const key = String(field);
			if (!(key in fieldErrors)) {
				fieldErrors[key] = issue.message;
			}
		}
	}
	return fieldErrors;
}

export function getFirstError(error: z.ZodError): string {
	return error.issues[0]?.message ?? 'Dữ liệu không hợp lệ.';
}

export type ParseResult<T> =
	| { success: true; data: T }
	| { success: false; fieldErrors: Record<string, string>; firstError: string };

export function parseFormData<T extends z.ZodType>(
	schema: T,
	data: FormData
): ParseResult<z.output<T>> {
	const parsed = schema.safeParse(formDataToObject(data));
	if (!parsed.success) {
		return {
			success: false,
			fieldErrors: getFieldErrors(parsed.error),
			firstError: getFirstError(parsed.error)
		};
	}
	return { success: true, data: parsed.data };
}
