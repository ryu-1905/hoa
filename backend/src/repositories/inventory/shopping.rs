use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::inventory::ShoppingItem;

pub struct NewShoppingItem<'a> {
    pub household_id: Uuid,
    pub item_id: Option<Uuid>,
    pub name: &'a str,
    pub quantity: f64,
    pub unit: &'a str,
    pub note: &'a str,
    pub created_by: Uuid,
}

pub async fn list_shopping_items<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<Vec<ShoppingItem>, sqlx::Error> {
    sqlx::query_as::<_, ShoppingItem>(
        r#"
        SELECT
            id, household_id, item_id, name, quantity, unit, is_checked, note, created_at, updated_at
        FROM shopping_items
        WHERE household_id = $1
        ORDER BY is_checked ASC, created_at DESC
        "#,
    )
    .bind(household_id)
    .fetch_all(executor)
    .await
}

pub async fn create_shopping_item<'e>(
    executor: impl PgExecutor<'e>,
    params: NewShoppingItem<'_>,
) -> Result<ShoppingItem, sqlx::Error> {
    sqlx::query_as::<_, ShoppingItem>(
        r#"
        INSERT INTO shopping_items (household_id, item_id, name, quantity, unit, note, created_by)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING
            id, household_id, item_id, name, quantity, unit, is_checked, note, created_at, updated_at
        "#,
    )
    .bind(params.household_id)
    .bind(params.item_id)
    .bind(params.name)
    .bind(params.quantity)
    .bind(params.unit)
    .bind(params.note)
    .bind(params.created_by)
    .fetch_one(executor)
    .await
}

pub async fn toggle_shopping_item<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    id: Uuid,
    is_checked: bool,
) -> Result<Option<ShoppingItem>, sqlx::Error> {
    sqlx::query_as::<_, ShoppingItem>(
        r#"
        UPDATE shopping_items
        SET is_checked = $3, updated_at = NOW()
        WHERE household_id = $1 AND id = $2
        RETURNING
            id, household_id, item_id, name, quantity, unit, is_checked, note, created_at, updated_at
        "#,
    )
    .bind(household_id)
    .bind(id)
    .bind(is_checked)
    .fetch_optional(executor)
    .await
}

pub async fn delete_shopping_item<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM shopping_items
        WHERE household_id = $1 AND id = $2
        "#,
    )
    .bind(household_id)
    .bind(id)
    .execute(executor)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn delete_shopping_items_by_item_id<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    item_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        DELETE FROM shopping_items
        WHERE household_id = $1 AND item_id = $2
        "#,
    )
    .bind(household_id)
    .bind(item_id)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn list_checked_shopping_items_for_update<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<Vec<ShoppingItem>, sqlx::Error> {
    sqlx::query_as::<_, ShoppingItem>(
        r#"
        SELECT
            id, household_id, item_id, name, quantity, unit, is_checked, note, created_at, updated_at
        FROM shopping_items
        WHERE household_id = $1 AND is_checked = TRUE
        ORDER BY created_at ASC
        FOR UPDATE
        "#,
    )
    .bind(household_id)
    .fetch_all(executor)
    .await
}

pub async fn delete_checked_shopping_items<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM shopping_items
        WHERE household_id = $1 AND is_checked = TRUE
        "#,
    )
    .bind(household_id)
    .execute(executor)
    .await?;

    Ok(result.rows_affected())
}
