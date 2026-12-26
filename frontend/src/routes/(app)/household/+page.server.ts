import { fail } from '@sveltejs/kit';
import {
	inviteCodeSchema,
	parseFormData,
	removeMemberSchema,
	renameHouseholdSchema
} from '#lib/schemas/index.js';
import { apiDelete, apiGet, apiPatch, apiPost } from '#lib/server/api.js';
import type {
	HouseholdDetailResponse,
	HouseholdResponse,
	InviteResponse
} from '#lib/types/inventory.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, fetch }) => {
	const res = await apiGet<HouseholdDetailResponse>('/api/inventory/household', {
		token: locals.sessionToken ?? undefined,
		fetch
	});

	if (!res.ok) {
		return { detail: null, error: res.message };
	}

	return { detail: res.data, error: null };
};

export const actions: Actions = {
	renameHousehold: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(renameHouseholdSchema, data);
		if (!parsed.success) {
			return fail(400, {
				notice: { type: 'error' as const, text: parsed.firstError }
			});
		}

		const res = await apiPatch<HouseholdResponse>(
			'/api/inventory/household',
			{ name: parsed.data.name },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: { type: 'success' as const, text: `Đã đổi tên thành "${res.data.household.name}".` }
		};
	},

	createInvite: async ({ locals, fetch }) => {
		const res = await apiPost<InviteResponse>('/api/inventory/household/invites', undefined, {
			token: locals.sessionToken ?? undefined,
			fetch
		});

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã tạo mã mời mới: ${res.data.invite.code} (có hiệu lực 7 ngày).`
			}
		};
	},

	deleteInvite: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(inviteCodeSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: 'Thiếu mã mời.' } });
		}

		const res = await apiDelete(
			`/api/inventory/household/invites/${encodeURIComponent(parsed.data.code)}`,
			{
				token: locals.sessionToken ?? undefined,
				fetch
			}
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return { notice: { type: 'success' as const, text: 'Đã thu hồi mã mời.' } };
	},

	joinHousehold: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(inviteCodeSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiPost<HouseholdResponse>(
			'/api/inventory/household/join',
			{ code: parsed.data.code },
			{ token: locals.sessionToken ?? undefined, fetch }
		);

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text: `Đã tham gia hộ gia đình "${res.data.household.name}"!`
			}
		};
	},

	removeMember: async ({ request, locals, fetch }) => {
		const data = await request.formData();
		const parsed = parseFormData(removeMemberSchema, data);
		if (!parsed.success) {
			return fail(400, { notice: { type: 'error' as const, text: parsed.firstError } });
		}

		const res = await apiDelete(`/api/inventory/household/members/${parsed.data.user_id}`, {
			token: locals.sessionToken ?? undefined,
			fetch
		});

		if (!res.ok) {
			return fail(res.status, { notice: { type: 'error' as const, text: res.message } });
		}

		return {
			notice: {
				type: 'success' as const,
				text:
					parsed.data.user_id === locals.user?.id
						? 'Bạn đã rời hộ gia đình cũ và được tạo kho riêng mới.'
						: 'Đã xóa thành viên khỏi hộ gia đình.'
			}
		};
	}
};
