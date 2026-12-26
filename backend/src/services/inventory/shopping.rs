use std::collections::HashSet;

use uuid::Uuid;

use crate::{
    error::AppError,
    extractors::HouseholdContext,
    models::inventory::{
        CompleteCheckedRequest, CompleteCheckedResponse, CreateShoppingItemRequest, Item,
        QuickRestockRequest, ShoppingItem, ShoppingListResponse, ToggleShoppingItemRequest,
    },
    repositories::inventory::{
        items::{self as item_repo, ItemWrite},
        locations,
        logs::{self as log_repo, NewStockLog},
        shopping::{self as shop_repo, NewShoppingItem},
    },
    services::inventory::{
        attach_locations_and_sort, is_urgent, items::resolve_location_name, round2,
    },
};

pub async fn get_shopping_list(ctx: &HouseholdContext) -> Result<ShoppingListResponse, AppError> {
    let (shopping_items, item_rows, location_list) = tokio::try_join!(
        shop_repo::list_shopping_items(&ctx.pool, ctx.household.id),
        item_repo::list_items(&ctx.pool, ctx.household.id),
        locations::list_locations(&ctx.pool, ctx.household.id),
    )?;

    let items = attach_locations_and_sort(item_rows, &location_list);
    let queued_item_ids: HashSet<Uuid> = shopping_items
        .iter()
        .filter(|s| !s.is_checked)
        .filter_map(|s| s.item_id)
        .collect();

    let suggested_items: Vec<Item> = items
        .into_iter()
        .filter(|item| is_urgent(item) && !queued_item_ids.contains(&item.id))
        .collect();

    Ok(ShoppingListResponse {
        household: ctx.household.clone(),
        shopping_items,
        suggested_items,
    })
}

pub async fn create_shopping_item(
    ctx: &HouseholdContext,
    req: CreateShoppingItemRequest,
) -> Result<ShoppingItem, AppError> {
    let name = req.name.trim().to_string();
    let unit = req.unit.trim().to_string();
    let note = req.note.map(|n| n.trim().to_string()).unwrap_or_default();

    if !(1..=100).contains(&name.chars().count()) {
        return Err(AppError::BadRequest(
            "Tên món cần mua từ 1 đến 100 ký tự.".to_string(),
        ));
    }
    if !(1..=30).contains(&unit.chars().count()) {
        return Err(AppError::BadRequest(
            "Đơn vị tính cần từ 1 đến 30 ký tự.".to_string(),
        ));
    }
    if !req.quantity.is_finite() || req.quantity <= 0.0 {
        return Err(AppError::BadRequest(
            "Số lượng cần mua phải lớn hơn 0.".to_string(),
        ));
    }
    if note.chars().count() > 300 {
        return Err(AppError::BadRequest(
            "Ghi chú tối đa 300 ký tự.".to_string(),
        ));
    }

    if let Some(item_id) = req.item_id
        && item_repo::find_item(&ctx.pool, ctx.household.id, item_id)
            .await?
            .is_none()
    {
        return Err(AppError::BadRequest(
            "Món đồ liên kết không tồn tại trong kho.".to_string(),
        ));
    }

    let created = shop_repo::create_shopping_item(
        &ctx.pool,
        NewShoppingItem {
            household_id: ctx.household.id,
            item_id: req.item_id,
            name: &name,
            quantity: round2(req.quantity),
            unit: &unit,
            note: &note,
            created_by: ctx.user.id,
        },
    )
    .await?;

    Ok(created)
}

pub async fn toggle_shopping_item(
    ctx: &HouseholdContext,
    id: Uuid,
    req: ToggleShoppingItemRequest,
) -> Result<ShoppingItem, AppError> {
    shop_repo::toggle_shopping_item(&ctx.pool, ctx.household.id, id, req.is_checked)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy món trong danh sách đi chợ.".to_string()))
}

pub async fn delete_shopping_item(ctx: &HouseholdContext, id: Uuid) -> Result<(), AppError> {
    let deleted = shop_repo::delete_shopping_item(&ctx.pool, ctx.household.id, id).await?;
    if !deleted {
        return Err(AppError::NotFound(
            "Không tìm thấy món trong danh sách đi chợ.".to_string(),
        ));
    }
    Ok(())
}

pub async fn quick_restock(
    ctx: &HouseholdContext,
    req: QuickRestockRequest,
) -> Result<Item, AppError> {
    if !req.quantity.is_finite() || req.quantity <= 0.0 {
        return Err(AppError::BadRequest(
            "Số lượng mua thêm phải lớn hơn 0.".to_string(),
        ));
    }

    let delta = round2(req.quantity);
    let note = req.note.map(|n| n.trim().to_string()).unwrap_or_default();

    let mut tx = ctx.pool.begin().await?;
    let old = item_repo::find_item_for_update(&mut *tx, ctx.household.id, req.item_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy món đồ trong kho.".to_string()))?;

    let new_quantity = round2(old.quantity + delta);
    let updated =
        item_repo::update_item_quantity(&mut *tx, ctx.household.id, req.item_id, new_quantity)
            .await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy món đồ trong kho.".to_string()))?;

    log_repo::insert_stock_log(
        &mut *tx,
        NewStockLog {
            household_id: ctx.household.id,
            item_id: Some(updated.id),
            item_name: &updated.name,
            unit: &updated.unit,
            delta,
            quantity_after: updated.quantity,
            reason: "purchased",
            actor_id: ctx.user.id,
            actor_nickname: &ctx.user.nickname,
            note: &note,
        },
    )
    .await?;

    shop_repo::delete_shopping_items_by_item_id(&mut *tx, ctx.household.id, updated.id).await?;
    tx.commit().await?;
    tracing::info!(
        household_id = %ctx.household.id,
        item_id = %updated.id,
        user_id = %ctx.user.id,
        delta,
        quantity_after = updated.quantity,
        "quick restock completed"
    );

    let location_name =
        resolve_location_name(&ctx.pool, ctx.household.id, updated.location_id).await?;
    Ok(Item::from_row(updated, location_name))
}

pub async fn complete_checked_shopping(
    ctx: &HouseholdContext,
    req: CompleteCheckedRequest,
) -> Result<CompleteCheckedResponse, AppError> {
    let create_missing = req.create_missing_items.unwrap_or(true);
    let mut tx = ctx.pool.begin().await?;
    let checked =
        shop_repo::list_checked_shopping_items_for_update(&mut *tx, ctx.household.id).await?;

    let mut synced_count = 0usize;
    for row in &checked {
        if let Some(item_id) = row.item_id
            && let Some(old) =
                item_repo::find_item_for_update(&mut *tx, ctx.household.id, item_id).await?
        {
            let new_quantity = round2(old.quantity + row.quantity);
            if let Some(updated) =
                item_repo::update_item_quantity(&mut *tx, ctx.household.id, item_id, new_quantity)
                    .await?
            {
                log_repo::insert_stock_log(
                    &mut *tx,
                    NewStockLog {
                        household_id: ctx.household.id,
                        item_id: Some(updated.id),
                        item_name: &updated.name,
                        unit: &updated.unit,
                        delta: row.quantity,
                        quantity_after: updated.quantity,
                        reason: "purchased",
                        actor_id: ctx.user.id,
                        actor_nickname: &ctx.user.nickname,
                        note: "Nhập từ danh sách đi chợ",
                    },
                )
                .await?;
                synced_count += 1;
                continue;
            }
        }

        if create_missing {
            let created = item_repo::create_item(
                &mut *tx,
                ItemWrite {
                    household_id: ctx.household.id,
                    location_id: None,
                    name: &row.name,
                    category: "Khác",
                    quantity: row.quantity,
                    unit: &row.unit,
                    min_quantity: 1.0,
                    expires_at: None,
                    note: &row.note,
                },
            )
            .await?;

            log_repo::insert_stock_log(
                &mut *tx,
                NewStockLog {
                    household_id: ctx.household.id,
                    item_id: Some(created.id),
                    item_name: &created.name,
                    unit: &created.unit,
                    delta: created.quantity,
                    quantity_after: created.quantity,
                    reason: "purchased",
                    actor_id: ctx.user.id,
                    actor_nickname: &ctx.user.nickname,
                    note: "Thêm mới từ danh sách đi chợ",
                },
            )
            .await?;
            synced_count += 1;
        }
    }

    shop_repo::delete_checked_shopping_items(&mut *tx, ctx.household.id).await?;
    tx.commit().await?;
    tracing::info!(
        household_id = %ctx.household.id,
        user_id = %ctx.user.id,
        synced_count,
        "completed checked shopping items"
    );

    Ok(CompleteCheckedResponse { synced_count })
}
