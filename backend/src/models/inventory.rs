use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Household {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Location {
    pub id: Uuid,
    pub household_id: Uuid,
    pub name: String,
    pub sort_order: i32,
    pub floor: i32,
    pub map_x: Option<i32>,
    pub map_y: Option<i32>,
    pub map_w: i32,
    pub map_h: i32,
    pub map_color: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ItemRow {
    pub id: Uuid,
    pub household_id: Uuid,
    pub location_id: Option<Uuid>,
    pub name: String,
    pub category: String,
    pub quantity: f64,
    pub unit: String,
    pub min_quantity: f64,
    pub expires_at: Option<NaiveDate>,
    pub note: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: Uuid,
    pub household_id: Uuid,
    pub location_id: Option<Uuid>,
    pub location_name: Option<String>,
    pub name: String,
    pub category: String,
    pub quantity: f64,
    pub unit: String,
    pub min_quantity: f64,
    pub expires_at: Option<NaiveDate>,
    pub note: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Item {
    pub fn from_row(row: ItemRow, location_name: Option<String>) -> Self {
        Self {
            id: row.id,
            household_id: row.household_id,
            location_id: row.location_id,
            location_name,
            name: row.name,
            category: row.category,
            quantity: row.quantity,
            unit: row.unit,
            min_quantity: row.min_quantity,
            expires_at: row.expires_at,
            note: row.note,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct InventorySummary {
    pub total_items: usize,
    pub out_of_stock_count: usize,
    pub low_stock_count: usize,
    pub expiring_soon_count: usize,
    pub expired_count: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateLocationRequest {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLocationRequest {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLocationLayoutRequest {
    pub floor: i32,
    pub map_x: Option<i32>,
    pub map_y: Option<i32>,
    pub map_w: i32,
    pub map_h: i32,
    pub map_color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateItemRequest {
    pub name: String,
    pub location_id: Option<Uuid>,
    pub category: Option<String>,
    pub quantity: f64,
    pub unit: String,
    pub min_quantity: f64,
    pub expires_at: Option<NaiveDate>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateItemRequest {
    pub name: String,
    pub location_id: Option<Uuid>,
    pub category: Option<String>,
    pub quantity: f64,
    pub unit: String,
    pub min_quantity: f64,
    pub expires_at: Option<NaiveDate>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AdjustItemQuantityRequest {
    pub delta: f64,
}

#[derive(Debug, Serialize)]
pub struct DashboardResponse {
    pub household: Household,
    pub summary: InventorySummary,
    pub urgent_items: Vec<Item>,
    pub expiring_items: Vec<Item>,
}

#[derive(Debug, Serialize)]
pub struct ItemsResponse {
    pub household: Household,
    pub items: Vec<Item>,
    pub locations: Vec<Location>,
    pub summary: InventorySummary,
}

#[derive(Debug, Serialize)]
pub struct ItemResponse {
    pub item: Item,
}

#[derive(Debug, Serialize)]
pub struct LocationsResponse {
    pub household: Household,
    pub locations: Vec<Location>,
}

#[derive(Debug, Serialize)]
pub struct LocationResponse {
    pub location: Location,
}

// --- Phase 2: Shopping List ---

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct ShoppingItem {
    pub id: Uuid,
    pub household_id: Uuid,
    pub item_id: Option<Uuid>,
    pub name: String,
    pub quantity: f64,
    pub unit: String,
    pub is_checked: bool,
    pub note: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateShoppingItemRequest {
    pub item_id: Option<Uuid>,
    pub name: String,
    pub quantity: f64,
    pub unit: String,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ToggleShoppingItemRequest {
    pub is_checked: bool,
}

#[derive(Debug, Deserialize)]
pub struct QuickRestockRequest {
    pub item_id: Uuid,
    pub quantity: f64,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CompleteCheckedRequest {
    pub create_missing_items: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ShoppingListResponse {
    pub household: Household,
    pub shopping_items: Vec<ShoppingItem>,
    pub suggested_items: Vec<Item>,
}

#[derive(Debug, Serialize)]
pub struct ShoppingItemResponse {
    pub shopping_item: ShoppingItem,
}

#[derive(Debug, Serialize)]
pub struct CompleteCheckedResponse {
    pub synced_count: usize,
}

// --- Phase 2: Stock Logs ---

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct StockLog {
    pub id: Uuid,
    pub household_id: Uuid,
    pub item_id: Option<Uuid>,
    pub item_name: String,
    pub unit: String,
    pub delta: f64,
    pub quantity_after: f64,
    pub reason: String,
    pub actor_id: Option<Uuid>,
    pub actor_nickname: String,
    pub note: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct StockLogsResponse {
    pub household: Household,
    pub logs: Vec<StockLog>,
}

// --- Phase 2: Household Sharing & Invites ---

#[derive(Debug, Clone, FromRow)]
pub struct HouseholdMemberRow {
    pub user_id: Uuid,
    pub role: String,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HouseholdMember {
    pub user_id: Uuid,
    pub nickname: String,
    pub email: String,
    pub role: String,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct HouseholdInvite {
    pub code: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct HouseholdDetailResponse {
    pub household: Household,
    pub current_user_role: String,
    pub members: Vec<HouseholdMember>,
    pub invites: Vec<HouseholdInvite>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateHouseholdRequest {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct JoinHouseholdRequest {
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct InviteResponse {
    pub invite: HouseholdInvite,
}

#[derive(Debug, Serialize)]
pub struct HouseholdResponse {
    pub household: Household,
}
