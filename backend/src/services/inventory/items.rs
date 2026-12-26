use chrono::{NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    extractors::HouseholdContext,
    models::inventory::{
        AdjustItemQuantityRequest, CreateItemRequest, DashboardResponse, Item, ItemsResponse,
        UpdateItemRequest,
    },
    repositories::inventory::{
        items::{self as item_repo, ItemWrite},
        locations,
        logs::{self as log_repo, NewStockLog},
    },
    services::inventory::{
        attach_locations_and_sort, compute_summary, is_expiring_or_expired, is_urgent, round2,
    },
};

struct NormalizedItemInput {
    location_id: Option<Uuid>,
    location_name: Option<String>,
    name: String,
    category: String,
    quantity: f64,
    unit: String,
    min_quantity: f64,
    expires_at: Option<NaiveDate>,
    note: String,
}

#[allow(clippy::too_many_arguments)]
async fn normalize_and_verify_item(
    pool: &PgPool,
    household_id: Uuid,
    name: String,
    location_id: Option<Uuid>,
    category: Option<String>,
    quantity: f64,
    unit: String,
    min_quantity: f64,
    expires_at: Option<NaiveDate>,
    note: Option<String>,
) -> Result<NormalizedItemInput, AppError> {
    let name = name.trim().to_string();
    let name_len = name.chars().count();
    if !(1..=100).contains(&name_len) {
        return Err(AppError::BadRequest(
            "Tên món đồ cần từ 1 đến 100 ký tự.".to_string(),
        ));
    }

    let unit = unit.trim().to_string();
    let unit_len = unit.chars().count();
    if !(1..=30).contains(&unit_len) {
        return Err(AppError::BadRequest(
            "Đơn vị tính cần từ 1 đến 30 ký tự.".to_string(),
        ));
    }

    let category = category
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "Khác".to_string());
    if category.chars().count() > 40 {
        return Err(AppError::BadRequest(
            "Danh mục tối đa 40 ký tự.".to_string(),
        ));
    }

    let note = note.map(|n| n.trim().to_string()).unwrap_or_default();
    if note.chars().count() > 500 {
        return Err(AppError::BadRequest(
            "Ghi chú tối đa 500 ký tự.".to_string(),
        ));
    }

    if !quantity.is_finite() || quantity < 0.0 {
        return Err(AppError::BadRequest(
            "Số lượng phải là số không âm.".to_string(),
        ));
    }

    if !min_quantity.is_finite() || min_quantity < 0.0 {
        return Err(AppError::BadRequest(
            "Ngưỡng sắp hết phải là số không âm.".to_string(),
        ));
    }

    let location_name = match location_id {
        Some(loc_id) => {
            let loc = locations::find_location(pool, household_id, loc_id)
                .await?
                .ok_or_else(|| AppError::BadRequest("Vị trí cất đồ không hợp lệ.".to_string()))?;
            Some(loc.name)
        }
        None => None,
    };

    Ok(NormalizedItemInput {
        location_id,
        location_name,
        name,
        category,
        quantity: round2(quantity),
        unit,
        min_quantity: round2(min_quantity),
        expires_at,
        note,
    })
}

pub(crate) async fn resolve_location_name(
    pool: &PgPool,
    household_id: Uuid,
    location_id: Option<Uuid>,
) -> Result<Option<String>, AppError> {
    match location_id {
        Some(loc_id) => Ok(locations::find_location(pool, household_id, loc_id)
            .await?
            .map(|l| l.name)),
        None => Ok(None),
    }
}

pub async fn get_dashboard(ctx: &HouseholdContext) -> Result<DashboardResponse, AppError> {
    let (item_rows, location_list) = tokio::try_join!(
        item_repo::list_items(&ctx.pool, ctx.household.id),
        locations::list_locations(&ctx.pool, ctx.household.id),
    )?;

    let items = attach_locations_and_sort(item_rows, &location_list);
    let today = Utc::now().date_naive();
    let summary = compute_summary(&items, today);

    let urgent_items: Vec<Item> = items.iter().filter(|i| is_urgent(i)).cloned().collect();
    let mut expiring_items: Vec<Item> = items
        .iter()
        .filter(|i| is_expiring_or_expired(i, today))
        .cloned()
        .collect();
    expiring_items.sort_by_key(|i| i.expires_at);

    Ok(DashboardResponse {
        household: ctx.household.clone(),
        summary,
        urgent_items,
        expiring_items,
    })
}

pub async fn list_inventory(ctx: &HouseholdContext) -> Result<ItemsResponse, AppError> {
    let (item_rows, location_list) = tokio::try_join!(
        item_repo::list_items(&ctx.pool, ctx.household.id),
        locations::list_locations(&ctx.pool, ctx.household.id),
    )?;

    let items = attach_locations_and_sort(item_rows, &location_list);
    let summary = compute_summary(&items, Utc::now().date_naive());

    Ok(ItemsResponse {
        household: ctx.household.clone(),
        items,
        locations: location_list,
        summary,
    })
}

pub async fn create_item(ctx: &HouseholdContext, req: CreateItemRequest) -> Result<Item, AppError> {
    let input = normalize_and_verify_item(
        &ctx.pool,
        ctx.household.id,
        req.name,
        req.location_id,
        req.category,
        req.quantity,
        req.unit,
        req.min_quantity,
        req.expires_at,
        req.note,
    )
    .await?;

    let mut tx = ctx.pool.begin().await?;
    let row = item_repo::create_item(
        &mut *tx,
        ItemWrite {
            household_id: ctx.household.id,
            location_id: input.location_id,
            name: &input.name,
            category: &input.category,
            quantity: input.quantity,
            unit: &input.unit,
            min_quantity: input.min_quantity,
            expires_at: input.expires_at,
            note: &input.note,
        },
    )
    .await?;

    log_repo::insert_stock_log(
        &mut *tx,
        NewStockLog {
            household_id: ctx.household.id,
            item_id: Some(row.id),
            item_name: &row.name,
            unit: &row.unit,
            delta: row.quantity,
            quantity_after: row.quantity,
            reason: "created",
            actor_id: ctx.user.id,
            actor_nickname: &ctx.user.nickname,
            note: "",
        },
    )
    .await?;

    tx.commit().await?;
    tracing::info!(
        household_id = %ctx.household.id,
        item_id = %row.id,
        user_id = %ctx.user.id,
        quantity = row.quantity,
        "item created"
    );
    Ok(Item::from_row(row, input.location_name))
}

pub async fn update_item(
    ctx: &HouseholdContext,
    item_id: Uuid,
    req: UpdateItemRequest,
) -> Result<Item, AppError> {
    let input = normalize_and_verify_item(
        &ctx.pool,
        ctx.household.id,
        req.name,
        req.location_id,
        req.category,
        req.quantity,
        req.unit,
        req.min_quantity,
        req.expires_at,
        req.note,
    )
    .await?;

    let mut tx = ctx.pool.begin().await?;
    let old = item_repo::find_item_for_update(&mut *tx, ctx.household.id, item_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy món đồ.".to_string()))?;

    let updated = item_repo::update_item(
        &mut *tx,
        item_id,
        ItemWrite {
            household_id: ctx.household.id,
            location_id: input.location_id,
            name: &input.name,
            category: &input.category,
            quantity: input.quantity,
            unit: &input.unit,
            min_quantity: input.min_quantity,
            expires_at: input.expires_at,
            note: &input.note,
        },
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy món đồ.".to_string()))?;

    let delta = round2(updated.quantity - old.quantity);
    if delta.abs() > f64::EPSILON {
        log_repo::insert_stock_log(
            &mut *tx,
            NewStockLog {
                household_id: ctx.household.id,
                item_id: Some(updated.id),
                item_name: &updated.name,
                unit: &updated.unit,
                delta,
                quantity_after: updated.quantity,
                reason: "adjusted",
                actor_id: ctx.user.id,
                actor_nickname: &ctx.user.nickname,
                note: "",
            },
        )
        .await?;
    }

    tx.commit().await?;
    tracing::info!(
        household_id = %ctx.household.id,
        item_id = %updated.id,
        user_id = %ctx.user.id,
        delta,
        "item updated"
    );
    Ok(Item::from_row(updated, input.location_name))
}

pub async fn adjust_item_quantity(
    ctx: &HouseholdContext,
    item_id: Uuid,
    req: AdjustItemQuantityRequest,
) -> Result<Item, AppError> {
    if !req.delta.is_finite() || req.delta == 0.0 {
        return Err(AppError::BadRequest(
            "Giá trị điều chỉnh số lượng không hợp lệ.".to_string(),
        ));
    }

    let mut tx = ctx.pool.begin().await?;
    let old = item_repo::find_item_for_update(&mut *tx, ctx.household.id, item_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy món đồ.".to_string()))?;

    let new_quantity = round2((old.quantity + req.delta).max(0.0));
    let actual_delta = round2(new_quantity - old.quantity);

    let updated =
        item_repo::update_item_quantity(&mut *tx, ctx.household.id, item_id, new_quantity)
            .await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy món đồ.".to_string()))?;

    if actual_delta.abs() > f64::EPSILON {
        let reason = if actual_delta > 0.0 {
            "purchased"
        } else {
            "used"
        };
        log_repo::insert_stock_log(
            &mut *tx,
            NewStockLog {
                household_id: ctx.household.id,
                item_id: Some(updated.id),
                item_name: &updated.name,
                unit: &updated.unit,
                delta: actual_delta,
                quantity_after: updated.quantity,
                reason,
                actor_id: ctx.user.id,
                actor_nickname: &ctx.user.nickname,
                note: "",
            },
        )
        .await?;
    }

    tx.commit().await?;
    tracing::info!(
        household_id = %ctx.household.id,
        item_id = %updated.id,
        user_id = %ctx.user.id,
        delta = actual_delta,
        quantity_after = updated.quantity,
        "item quantity adjusted"
    );
    let location_name =
        resolve_location_name(&ctx.pool, ctx.household.id, updated.location_id).await?;
    Ok(Item::from_row(updated, location_name))
}

pub async fn delete_item(ctx: &HouseholdContext, item_id: Uuid) -> Result<(), AppError> {
    let mut tx = ctx.pool.begin().await?;
    let old = item_repo::find_item_for_update(&mut *tx, ctx.household.id, item_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy món đồ.".to_string()))?;

    let deleted = item_repo::delete_item(&mut *tx, ctx.household.id, item_id).await?;
    if !deleted {
        return Err(AppError::NotFound("Không tìm thấy món đồ.".to_string()));
    }

    log_repo::insert_stock_log(
        &mut *tx,
        NewStockLog {
            household_id: ctx.household.id,
            item_id: None,
            item_name: &old.name,
            unit: &old.unit,
            delta: -old.quantity,
            quantity_after: 0.0,
            reason: "deleted",
            actor_id: ctx.user.id,
            actor_nickname: &ctx.user.nickname,
            note: "",
        },
    )
    .await?;

    tx.commit().await?;
    tracing::info!(
        household_id = %ctx.household.id,
        item_id = %item_id,
        user_id = %ctx.user.id,
        "item deleted"
    );
    Ok(())
}
