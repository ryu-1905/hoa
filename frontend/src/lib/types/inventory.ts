export interface Household {
	id: string;
	name: string;
	created_at: string;
}

export interface Location {
	id: string;
	household_id: string;
	name: string;
	sort_order: number;
	floor: number;
	map_x: number | null;
	map_y: number | null;
	map_w: number;
	map_h: number;
	map_color: string;
	created_at: string;
}

export const MAP_GRID_SIZE = 8;

export interface LocationMapStats {
	total: number;
	out: number;
	low: number;
	expiring: number;
}

export const MAP_COLORS = [
	{ id: 'indigo', label: 'Chàm', hex: '#6366f1' },
	{ id: 'sky', label: 'Xanh trời', hex: '#0ea5e9' },
	{ id: 'cyan', label: 'Xanh ngọc', hex: '#06b6d4' },
	{ id: 'teal', label: 'Xanh rêu', hex: '#14b8a6' },
	{ id: 'emerald', label: 'Lục bảo', hex: '#10b981' },
	{ id: 'amber', label: 'Hổ phách', hex: '#f59e0b' },
	{ id: 'rose', label: 'Hồng đỏ', hex: '#f43f5e' },
	{ id: 'violet', label: 'Tím', hex: '#8b5cf6' }
] as const;

export interface InventoryItem {
	id: string;
	household_id: string;
	location_id: string | null;
	location_name: string | null;
	name: string;
	category: string;
	quantity: number;
	unit: string;
	min_quantity: number;
	expires_at: string | null;
	note: string;
	created_at: string;
	updated_at: string;
}

export interface InventorySummary {
	total_items: number;
	out_of_stock_count: number;
	low_stock_count: number;
	expiring_soon_count: number;
	expired_count: number;
}

export interface DashboardResponse {
	household: Household;
	summary: InventorySummary;
	urgent_items: InventoryItem[];
	expiring_items: InventoryItem[];
}

export interface ItemsResponse {
	household: Household;
	items: InventoryItem[];
	locations: Location[];
	summary: InventorySummary;
}

export interface ItemResponse {
	item: InventoryItem;
}

export interface LocationsResponse {
	household: Household;
	locations: Location[];
}

export interface LocationResponse {
	location: Location;
}

// --- Phase 2: Shopping List ---

export interface ShoppingItem {
	id: string;
	household_id: string;
	item_id: string | null;
	name: string;
	quantity: number;
	unit: string;
	is_checked: boolean;
	note: string;
	created_at: string;
	updated_at: string;
}

export interface ShoppingListResponse {
	household: Household;
	shopping_items: ShoppingItem[];
	suggested_items: InventoryItem[];
}

export interface ShoppingItemResponse {
	shopping_item: ShoppingItem;
}

export interface CompleteCheckedResponse {
	synced_count: number;
}

// --- Phase 2: Stock Logs ---

export interface StockLog {
	id: string;
	household_id: string;
	item_id: string | null;
	item_name: string;
	unit: string;
	delta: number;
	quantity_after: number;
	reason: string;
	actor_id: string | null;
	actor_nickname: string;
	note: string;
	created_at: string;
}

export interface StockLogsResponse {
	household: Household;
	logs: StockLog[];
}

// --- Phase 2: Household Sharing & Invites ---

export interface HouseholdMember {
	user_id: string;
	nickname: string;
	email: string;
	role: string;
	joined_at: string;
}

export interface HouseholdInvite {
	code: string;
	expires_at: string;
	created_at: string;
}

export interface HouseholdDetailResponse {
	household: Household;
	current_user_role: string;
	members: HouseholdMember[];
	invites: HouseholdInvite[];
}

export interface InviteResponse {
	invite: HouseholdInvite;
}

export interface HouseholdResponse {
	household: Household;
}

export const DEFAULT_CATEGORIES = [
	'Thực phẩm',
	'Đồ uống',
	'Gia vị',
	'Hóa mỹ phẩm',
	'Y tế',
	'Khác'
] as const;

export const EXPIRING_SOON_DAYS = 7;

export function getStockStatus(item: InventoryItem): 'out' | 'low' | 'ok' {
	if (item.quantity <= 0) return 'out';
	if (item.min_quantity > 0 && item.quantity <= item.min_quantity) return 'low';
	return 'ok';
}

export function getExpiryInfo(
	expiresAt: string | null
): { status: 'expired' | 'soon' | 'ok'; daysLeft: number } | null {
	if (!expiresAt) return null;

	const now = new Date();
	const todayUtc = Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate());
	const parts = expiresAt.split('-').map(Number);
	if (parts.length !== 3 || parts.some(Number.isNaN)) return null;

	const targetUtc = Date.UTC(parts[0], parts[1] - 1, parts[2]);
	const daysLeft = Math.round((targetUtc - todayUtc) / 86_400_000);

	if (daysLeft < 0) return { status: 'expired', daysLeft };
	if (daysLeft <= EXPIRING_SOON_DAYS) return { status: 'soon', daysLeft };
	return { status: 'ok', daysLeft };
}

export function formatQuantity(value: number): string {
	if (Number.isInteger(value)) return String(value);
	return Number(value.toFixed(2)).toString();
}

export function formatExpiryLabel(daysLeft: number): string {
	if (daysLeft < 0) return `Quá hạn ${Math.abs(daysLeft)} ngày`;
	if (daysLeft === 0) return 'Hết hạn hôm nay';
	return `Còn ${daysLeft} ngày`;
}

export function formatDateVi(isoDate: string): string {
	if (!/^\d{4}-\d{2}-\d{2}$/.test(isoDate)) return isoDate;
	const parts = isoDate.split('-');
	return `${parts[2]}/${parts[1]}/${parts[0]}`;
}

export function formatDateTimeVi(isoDateTime: string): string {
	const date = new Date(isoDateTime);
	if (Number.isNaN(date.getTime())) return isoDateTime;
	return date.toLocaleString('vi-VN', {
		hour: '2-digit',
		minute: '2-digit',
		day: '2-digit',
		month: '2-digit',
		year: 'numeric'
	});
}

export function formatReasonLabel(reason: string): string {
	switch (reason) {
		case 'created':
			return 'Tạo mới';
		case 'purchased':
			return 'Mua thêm';
		case 'used':
			return 'Đã dùng';
		case 'adjusted':
			return 'Điều chỉnh';
		case 'expired':
			return 'Hết hạn';
		case 'deleted':
			return 'Đã xóa';
		default:
			return reason;
	}
}

export function getReasonBadgeVariant(
	reason: string
): 'danger' | 'warning' | 'success' | 'neutral' {
	switch (reason) {
		case 'purchased':
		case 'created':
			return 'success';
		case 'used':
			return 'warning';
		case 'expired':
		case 'deleted':
			return 'danger';
		default:
			return 'neutral';
	}
}
