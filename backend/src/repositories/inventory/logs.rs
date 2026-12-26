use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::inventory::StockLog;

pub struct NewStockLog<'a> {
    pub household_id: Uuid,
    pub item_id: Option<Uuid>,
    pub item_name: &'a str,
    pub unit: &'a str,
    pub delta: f64,
    pub quantity_after: f64,
    pub reason: &'a str,
    pub actor_id: Uuid,
    pub actor_nickname: &'a str,
    pub note: &'a str,
}

pub async fn insert_stock_log<'e>(
    executor: impl PgExecutor<'e>,
    params: NewStockLog<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO stock_logs (
            household_id, item_id, item_name, unit, delta, quantity_after,
            reason, actor_id, actor_nickname, note
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(params.household_id)
    .bind(params.item_id)
    .bind(params.item_name)
    .bind(params.unit)
    .bind(params.delta)
    .bind(params.quantity_after)
    .bind(params.reason)
    .bind(params.actor_id)
    .bind(params.actor_nickname)
    .bind(params.note)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn list_stock_logs<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    limit: i64,
) -> Result<Vec<StockLog>, sqlx::Error> {
    sqlx::query_as::<_, StockLog>(
        r#"
        SELECT
            id, household_id, item_id, item_name, unit, delta, quantity_after,
            reason, actor_id, actor_nickname, note, created_at
        FROM stock_logs
        WHERE household_id = $1
        ORDER BY created_at DESC
        LIMIT $2
        "#,
    )
    .bind(household_id)
    .bind(limit)
    .fetch_all(executor)
    .await
}
