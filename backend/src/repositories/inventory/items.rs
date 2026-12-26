use chrono::NaiveDate;
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::inventory::ItemRow;

pub struct ItemWrite<'a> {
    pub household_id: Uuid,
    pub location_id: Option<Uuid>,
    pub name: &'a str,
    pub category: &'a str,
    pub quantity: f64,
    pub unit: &'a str,
    pub min_quantity: f64,
    pub expires_at: Option<NaiveDate>,
    pub note: &'a str,
}

pub async fn list_items<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<Vec<ItemRow>, sqlx::Error> {
    sqlx::query_as::<_, ItemRow>(
        r#"
        SELECT
            id, household_id, location_id, name, category, quantity, unit,
            min_quantity, expires_at, note, created_at, updated_at
        FROM items
        WHERE household_id = $1
        "#,
    )
    .bind(household_id)
    .fetch_all(executor)
    .await
}

pub async fn find_item<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    item_id: Uuid,
) -> Result<Option<ItemRow>, sqlx::Error> {
    sqlx::query_as::<_, ItemRow>(
        r#"
        SELECT
            id, household_id, location_id, name, category, quantity, unit,
            min_quantity, expires_at, note, created_at, updated_at
        FROM items
        WHERE household_id = $1 AND id = $2
        "#,
    )
    .bind(household_id)
    .bind(item_id)
    .fetch_optional(executor)
    .await
}

pub async fn find_item_for_update<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    item_id: Uuid,
) -> Result<Option<ItemRow>, sqlx::Error> {
    sqlx::query_as::<_, ItemRow>(
        r#"
        SELECT
            id, household_id, location_id, name, category, quantity, unit,
            min_quantity, expires_at, note, created_at, updated_at
        FROM items
        WHERE household_id = $1 AND id = $2
        FOR UPDATE
        "#,
    )
    .bind(household_id)
    .bind(item_id)
    .fetch_optional(executor)
    .await
}

pub async fn create_item<'e>(
    executor: impl PgExecutor<'e>,
    params: ItemWrite<'_>,
) -> Result<ItemRow, sqlx::Error> {
    sqlx::query_as::<_, ItemRow>(
        r#"
        INSERT INTO items (
            household_id, location_id, name, category, quantity, unit, min_quantity, expires_at, note
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING
            id, household_id, location_id, name, category, quantity, unit,
            min_quantity, expires_at, note, created_at, updated_at
        "#,
    )
    .bind(params.household_id)
    .bind(params.location_id)
    .bind(params.name)
    .bind(params.category)
    .bind(params.quantity)
    .bind(params.unit)
    .bind(params.min_quantity)
    .bind(params.expires_at)
    .bind(params.note)
    .fetch_one(executor)
    .await
}

pub async fn update_item<'e>(
    executor: impl PgExecutor<'e>,
    item_id: Uuid,
    params: ItemWrite<'_>,
) -> Result<Option<ItemRow>, sqlx::Error> {
    sqlx::query_as::<_, ItemRow>(
        r#"
        UPDATE items
        SET
            location_id = $3,
            name = $4,
            category = $5,
            quantity = $6,
            unit = $7,
            min_quantity = $8,
            expires_at = $9,
            note = $10,
            updated_at = NOW()
        WHERE household_id = $1 AND id = $2
        RETURNING
            id, household_id, location_id, name, category, quantity, unit,
            min_quantity, expires_at, note, created_at, updated_at
        "#,
    )
    .bind(params.household_id)
    .bind(item_id)
    .bind(params.location_id)
    .bind(params.name)
    .bind(params.category)
    .bind(params.quantity)
    .bind(params.unit)
    .bind(params.min_quantity)
    .bind(params.expires_at)
    .bind(params.note)
    .fetch_optional(executor)
    .await
}

pub async fn update_item_quantity<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    item_id: Uuid,
    new_quantity: f64,
) -> Result<Option<ItemRow>, sqlx::Error> {
    sqlx::query_as::<_, ItemRow>(
        r#"
        UPDATE items
        SET quantity = $3, updated_at = NOW()
        WHERE household_id = $1 AND id = $2
        RETURNING
            id, household_id, location_id, name, category, quantity, unit,
            min_quantity, expires_at, note, created_at, updated_at
        "#,
    )
    .bind(household_id)
    .bind(item_id)
    .bind(new_quantity)
    .fetch_optional(executor)
    .await
}

pub async fn delete_item<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    item_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM items
        WHERE household_id = $1 AND id = $2
        "#,
    )
    .bind(household_id)
    .bind(item_id)
    .execute(executor)
    .await?;

    Ok(result.rows_affected() > 0)
}
