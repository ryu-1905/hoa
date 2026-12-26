import { z } from 'zod';

function toNumberInput(val: unknown, defaultValue?: number): unknown {
	if (typeof val === 'number') return val;
	if (typeof val === 'string') {
		const trimmed = val.trim();
		if (!trimmed) return defaultValue;
		const parsed = Number(trimmed);
		return Number.isFinite(parsed) ? parsed : Number.NaN;
	}
	return defaultValue;
}

function requiredNonNegativeNumber(message: string) {
	return z.preprocess(
		(val: unknown) => toNumberInput(val),
		z.number({ error: message }).min(0, message)
	);
}

function optionalNonNegativeNumber(defaultValue: number, message: string) {
	return z.preprocess(
		(val: unknown) => toNumberInput(val, defaultValue),
		z.number({ error: message }).min(0, message)
	);
}

function positiveNumber(defaultValue: number | undefined, message: string) {
	return z.preprocess(
		(val: unknown) => toNumberInput(val, defaultValue),
		z.number({ error: message }).gt(0, message)
	);
}

function nonZeroNumber(message: string) {
	return z.preprocess(
		(val: unknown) => toNumberInput(val),
		z.number({ error: message }).refine((v) => v !== 0, { message })
	);
}

function intInRange(min: number, max: number, defaultValue: number | undefined, message: string) {
	return z.preprocess(
		(val: unknown) => toNumberInput(val, defaultValue),
		z.number({ error: message }).int(message).min(min, message).max(max, message)
	);
}

const optionalTrimmedString = z
	.string()
	.optional()
	.transform((v) => {
		const trimmed = (v ?? '').trim();
		return trimmed ? trimmed : null;
	});

const optionalDateSchema = z
	.string()
	.optional()
	.transform((v) => (v ?? '').trim())
	.refine((v) => v === '' || /^\d{4}-\d{2}-\d{2}$/.test(v), {
		message: 'Hạn sử dụng không đúng định dạng (YYYY-MM-DD).'
	})
	.transform((v) => (v === '' ? null : v));

const requiredId = (message: string) => z.string({ error: message }).trim().min(1, message);

export const itemFormSchema = z.object({
	name: z
		.string({ error: 'Vui lòng nhập tên món đồ.' })
		.trim()
		.min(1, 'Vui lòng nhập tên món đồ.')
		.max(100, 'Tên món đồ tối đa 100 ký tự.'),
	location_id: optionalTrimmedString,
	category: z
		.string()
		.optional()
		.transform((v) => (v ?? '').trim() || 'Khác')
		.refine((v) => v.length <= 40, { message: 'Danh mục tối đa 40 ký tự.' }),
	quantity: requiredNonNegativeNumber('Số lượng phải là số không âm.'),
	unit: z
		.string({ error: 'Vui lòng nhập đơn vị tính.' })
		.trim()
		.min(1, 'Vui lòng nhập đơn vị tính.')
		.max(30, 'Đơn vị tính tối đa 30 ký tự.'),
	min_quantity: optionalNonNegativeNumber(1, 'Ngưỡng sắp hết phải là số không âm.'),
	expires_at: optionalDateSchema,
	note: z
		.string()
		.optional()
		.transform((v) => (v ?? '').trim())
		.refine((v) => v.length <= 500, { message: 'Ghi chú tối đa 500 ký tự.' })
});

export const updateItemFormSchema = itemFormSchema.extend({
	id: requiredId('Thiếu mã món đồ.')
});

export const adjustQuantitySchema = z.object({
	id: requiredId('Yêu cầu điều chỉnh số lượng không hợp lệ.'),
	delta: nonZeroNumber('Yêu cầu điều chỉnh số lượng không hợp lệ.')
});

export const deleteItemSchema = z.object({
	id: requiredId('Thiếu mã món đồ.')
});

export const createLocationSchema = z.object({
	name: z
		.string({ error: 'Vui lòng nhập tên vị trí.' })
		.trim()
		.min(1, 'Vui lòng nhập tên vị trí.')
		.max(50, 'Tên vị trí tối đa 50 ký tự.')
});

export const updateLocationSchema = z.object({
	id: requiredId('Thiếu mã vị trí.'),
	name: z
		.string({ error: 'Tên vị trí không hợp lệ.' })
		.trim()
		.min(1, 'Tên vị trí không hợp lệ.')
		.max(50, 'Tên vị trí tối đa 50 ký tự.')
});

export const deleteLocationSchema = z.object({
	id: requiredId('Thiếu mã vị trí.')
});

const mapColorSchema = z
	.string()
	.optional()
	.transform((v) => (v ?? '').trim() || 'indigo');

export const saveLocationLayoutSchema = z.object({
	id: requiredId('Vui lòng chọn vị trí cần sắp xếp.'),
	floor: intInRange(1, 10, 1, 'Số tầng cần từ 1 đến 10.'),
	map_x: intInRange(0, 7, undefined, 'Vui lòng chạm vào ô trên lưới để chọn vị trí.'),
	map_y: intInRange(0, 7, undefined, 'Vui lòng chạm vào ô trên lưới để chọn vị trí.'),
	map_w: intInRange(1, 8, 2, 'Chiều rộng cần từ 1 đến 8 ô.'),
	map_h: intInRange(1, 8, 2, 'Chiều cao cần từ 1 đến 8 ô.'),
	map_color: mapColorSchema
});

export const unplaceLocationSchema = z.object({
	id: requiredId('Thiếu mã vị trí.'),
	floor: intInRange(1, 10, 1, 'Số tầng cần từ 1 đến 10.'),
	map_w: intInRange(1, 8, 2, 'Chiều rộng cần từ 1 đến 8 ô.'),
	map_h: intInRange(1, 8, 2, 'Chiều cao cần từ 1 đến 8 ô.'),
	map_color: mapColorSchema
});

export const addShoppingItemSchema = z.object({
	name: z
		.string({ error: 'Vui lòng nhập tên món.' })
		.trim()
		.min(1, 'Vui lòng nhập tên món.')
		.max(100, 'Tên món tối đa 100 ký tự.'),
	quantity: positiveNumber(1, 'Số lượng cần mua phải lớn hơn 0.'),
	unit: z
		.string()
		.optional()
		.transform((v) => (v ?? '').trim() || 'cái')
		.refine((v) => v.length <= 30, { message: 'Đơn vị tính tối đa 30 ký tự.' }),
	note: z
		.string()
		.optional()
		.transform((v) => (v ?? '').trim())
		.refine((v) => v.length <= 300, { message: 'Ghi chú tối đa 300 ký tự.' })
});

export const queueFromInventorySchema = z.object({
	item_id: requiredId('Thông tin món không hợp lệ.'),
	name: z
		.string({ error: 'Thông tin món không hợp lệ.' })
		.trim()
		.min(1, 'Thông tin món không hợp lệ.')
		.max(100, 'Tên món tối đa 100 ký tự.'),
	quantity: positiveNumber(1, 'Số lượng cần mua phải lớn hơn 0.'),
	unit: z
		.string()
		.optional()
		.transform((v) => (v ?? '').trim() || 'cái')
		.refine((v) => v.length <= 30, { message: 'Đơn vị tính tối đa 30 ký tự.' })
});

export const quickRestockSchema = z.object({
	item_id: requiredId('Số lượng mua thêm không hợp lệ.'),
	quantity: positiveNumber(1, 'Số lượng mua thêm phải lớn hơn 0.')
});

export const toggleShoppingItemSchema = z.object({
	id: requiredId('Thiếu mã món.'),
	is_checked: z
		.string()
		.optional()
		.transform((v) => v === 'true')
});

export const deleteShoppingItemSchema = z.object({
	id: requiredId('Thiếu mã món.')
});

export const renameHouseholdSchema = z.object({
	name: z
		.string({ error: 'Vui lòng nhập tên hộ gia đình.' })
		.trim()
		.min(1, 'Vui lòng nhập tên hộ gia đình.')
		.max(80, 'Tên hộ gia đình tối đa 80 ký tự.')
});

export const inviteCodeSchema = z.object({
	code: requiredId('Vui lòng nhập mã mời.')
});

export const removeMemberSchema = z.object({
	user_id: requiredId('Thiếu mã thành viên.')
});
