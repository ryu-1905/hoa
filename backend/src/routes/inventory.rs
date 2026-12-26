use axum::{
    Json,
    extract::{Path, Query},
    http::StatusCode,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    error::AppError,
    extractors::HouseholdContext,
    models::inventory::{
        AdjustItemQuantityRequest, CompleteCheckedRequest, CompleteCheckedResponse,
        CreateItemRequest, CreateLocationRequest, CreateShoppingItemRequest, DashboardResponse,
        HouseholdDetailResponse, HouseholdResponse, InviteResponse, ItemResponse, ItemsResponse,
        JoinHouseholdRequest, LocationResponse, LocationsResponse, QuickRestockRequest,
        ShoppingItemResponse, ShoppingListResponse, StockLogsResponse, ToggleShoppingItemRequest,
        UpdateHouseholdRequest, UpdateItemRequest, UpdateLocationLayoutRequest,
        UpdateLocationRequest,
    },
    services::inventory,
};

#[derive(Debug, Deserialize)]
pub struct LogsQuery {
    pub limit: Option<i64>,
}

pub async fn dashboard(ctx: HouseholdContext) -> Result<Json<DashboardResponse>, AppError> {
    let res = inventory::items::get_dashboard(&ctx).await?;
    Ok(Json(res))
}

pub async fn list_items(ctx: HouseholdContext) -> Result<Json<ItemsResponse>, AppError> {
    let res = inventory::items::list_inventory(&ctx).await?;
    Ok(Json(res))
}

pub async fn create_item(
    ctx: HouseholdContext,
    Json(req): Json<CreateItemRequest>,
) -> Result<(StatusCode, Json<ItemResponse>), AppError> {
    let item = inventory::items::create_item(&ctx, req).await?;
    Ok((StatusCode::CREATED, Json(ItemResponse { item })))
}

pub async fn update_item(
    ctx: HouseholdContext,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateItemRequest>,
) -> Result<Json<ItemResponse>, AppError> {
    let item = inventory::items::update_item(&ctx, id, req).await?;
    Ok(Json(ItemResponse { item }))
}

pub async fn adjust_item_quantity(
    ctx: HouseholdContext,
    Path(id): Path<Uuid>,
    Json(req): Json<AdjustItemQuantityRequest>,
) -> Result<Json<ItemResponse>, AppError> {
    let item = inventory::items::adjust_item_quantity(&ctx, id, req).await?;
    Ok(Json(ItemResponse { item }))
}

pub async fn delete_item(
    ctx: HouseholdContext,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    inventory::items::delete_item(&ctx, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_locations(ctx: HouseholdContext) -> Result<Json<LocationsResponse>, AppError> {
    let res = inventory::locations::list_locations(&ctx).await?;
    Ok(Json(res))
}

pub async fn create_location(
    ctx: HouseholdContext,
    Json(req): Json<CreateLocationRequest>,
) -> Result<(StatusCode, Json<LocationResponse>), AppError> {
    let location = inventory::locations::create_location(&ctx, req).await?;
    Ok((StatusCode::CREATED, Json(LocationResponse { location })))
}

pub async fn update_location(
    ctx: HouseholdContext,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateLocationRequest>,
) -> Result<Json<LocationResponse>, AppError> {
    let location = inventory::locations::update_location(&ctx, id, req).await?;
    Ok(Json(LocationResponse { location }))
}

pub async fn delete_location(
    ctx: HouseholdContext,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    inventory::locations::delete_location(&ctx, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_location_layout(
    ctx: HouseholdContext,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateLocationLayoutRequest>,
) -> Result<Json<LocationResponse>, AppError> {
    let location = inventory::locations::update_location_layout(&ctx, id, req).await?;
    Ok(Json(LocationResponse { location }))
}

// --- Phase 2: Shopping List ---

pub async fn list_shopping(ctx: HouseholdContext) -> Result<Json<ShoppingListResponse>, AppError> {
    let res = inventory::shopping::get_shopping_list(&ctx).await?;
    Ok(Json(res))
}

pub async fn create_shopping_item(
    ctx: HouseholdContext,
    Json(req): Json<CreateShoppingItemRequest>,
) -> Result<(StatusCode, Json<ShoppingItemResponse>), AppError> {
    let shopping_item = inventory::shopping::create_shopping_item(&ctx, req).await?;
    Ok((
        StatusCode::CREATED,
        Json(ShoppingItemResponse { shopping_item }),
    ))
}

pub async fn toggle_shopping_item(
    ctx: HouseholdContext,
    Path(id): Path<Uuid>,
    Json(req): Json<ToggleShoppingItemRequest>,
) -> Result<Json<ShoppingItemResponse>, AppError> {
    let shopping_item = inventory::shopping::toggle_shopping_item(&ctx, id, req).await?;
    Ok(Json(ShoppingItemResponse { shopping_item }))
}

pub async fn delete_shopping_item(
    ctx: HouseholdContext,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    inventory::shopping::delete_shopping_item(&ctx, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn quick_restock(
    ctx: HouseholdContext,
    Json(req): Json<QuickRestockRequest>,
) -> Result<Json<ItemResponse>, AppError> {
    let item = inventory::shopping::quick_restock(&ctx, req).await?;
    Ok(Json(ItemResponse { item }))
}

pub async fn complete_checked_shopping(
    ctx: HouseholdContext,
    Json(req): Json<CompleteCheckedRequest>,
) -> Result<Json<CompleteCheckedResponse>, AppError> {
    let res = inventory::shopping::complete_checked_shopping(&ctx, req).await?;
    Ok(Json(res))
}

// --- Phase 2: Stock Logs ---

pub async fn list_logs(
    ctx: HouseholdContext,
    Query(query): Query<LogsQuery>,
) -> Result<Json<StockLogsResponse>, AppError> {
    let res = inventory::logs::list_stock_logs(&ctx, query.limit).await?;
    Ok(Json(res))
}

// --- Phase 2: Household Sharing & Invites ---

pub async fn get_household(
    ctx: HouseholdContext,
) -> Result<Json<HouseholdDetailResponse>, AppError> {
    let res = inventory::household::get_household_detail(&ctx).await?;
    Ok(Json(res))
}

pub async fn update_household(
    ctx: HouseholdContext,
    Json(req): Json<UpdateHouseholdRequest>,
) -> Result<Json<HouseholdResponse>, AppError> {
    let household = inventory::household::update_household_name(&ctx, req).await?;
    Ok(Json(HouseholdResponse { household }))
}

pub async fn create_invite(
    ctx: HouseholdContext,
) -> Result<(StatusCode, Json<InviteResponse>), AppError> {
    let invite = inventory::household::create_invite(&ctx).await?;
    Ok((StatusCode::CREATED, Json(InviteResponse { invite })))
}

pub async fn delete_invite(
    ctx: HouseholdContext,
    Path(code): Path<String>,
) -> Result<StatusCode, AppError> {
    inventory::household::delete_invite(&ctx, &code).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn join_household(
    ctx: HouseholdContext,
    Json(req): Json<JoinHouseholdRequest>,
) -> Result<Json<HouseholdResponse>, AppError> {
    let household = inventory::household::join_household(&ctx, req).await?;
    Ok(Json(HouseholdResponse { household }))
}

pub async fn remove_member(
    ctx: HouseholdContext,
    Path(user_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    inventory::household::remove_or_leave_member(&ctx, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
