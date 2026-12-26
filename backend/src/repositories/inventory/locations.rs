use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::inventory::Location;

pub struct NewDefaultLocation<'a> {
    pub household_id: Uuid,
    pub name: &'a str,
    pub sort_order: i32,
    pub floor: i32,
    pub map_x: i32,
    pub map_y: i32,
    pub map_w: i32,
    pub map_h: i32,
    pub map_color: &'a str,
}

pub struct LocationLayoutUpdate<'a> {
    pub household_id: Uuid,
    pub location_id: Uuid,
    pub floor: i32,
    pub map_x: Option<i32>,
    pub map_y: Option<i32>,
    pub map_w: i32,
    pub map_h: i32,
    pub map_color: &'a str,
}

pub async fn list_locations<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<Vec<Location>, sqlx::Error> {
    sqlx::query_as::<_, Location>(
        r#"
        SELECT id, household_id, name, sort_order, floor, map_x, map_y, map_w, map_h, map_color, created_at
        FROM locations
        WHERE household_id = $1
        ORDER BY sort_order ASC, created_at ASC
        "#,
    )
    .bind(household_id)
    .fetch_all(executor)
    .await
}

pub async fn find_location<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    location_id: Uuid,
) -> Result<Option<Location>, sqlx::Error> {
    sqlx::query_as::<_, Location>(
        r#"
        SELECT id, household_id, name, sort_order, floor, map_x, map_y, map_w, map_h, map_color, created_at
        FROM locations
        WHERE household_id = $1 AND id = $2
        "#,
    )
    .bind(household_id)
    .bind(location_id)
    .fetch_optional(executor)
    .await
}

pub async fn create_location<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    name: &str,
    sort_order: i32,
) -> Result<Location, sqlx::Error> {
    sqlx::query_as::<_, Location>(
        r#"
        INSERT INTO locations (household_id, name, sort_order)
        VALUES ($1, $2, $3)
        RETURNING id, household_id, name, sort_order, floor, map_x, map_y, map_w, map_h, map_color, created_at
        "#,
    )
    .bind(household_id)
    .bind(name)
    .bind(sort_order)
    .fetch_one(executor)
    .await
}

pub async fn create_location_with_layout<'e>(
    executor: impl PgExecutor<'e>,
    params: NewDefaultLocation<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO locations (
            household_id, name, sort_order, floor, map_x, map_y, map_w, map_h, map_color
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(params.household_id)
    .bind(params.name)
    .bind(params.sort_order)
    .bind(params.floor)
    .bind(params.map_x)
    .bind(params.map_y)
    .bind(params.map_w)
    .bind(params.map_h)
    .bind(params.map_color)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn update_location<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    location_id: Uuid,
    name: &str,
) -> Result<Option<Location>, sqlx::Error> {
    sqlx::query_as::<_, Location>(
        r#"
        UPDATE locations
        SET name = $3
        WHERE household_id = $1 AND id = $2
        RETURNING id, household_id, name, sort_order, floor, map_x, map_y, map_w, map_h, map_color, created_at
        "#,
    )
    .bind(household_id)
    .bind(location_id)
    .bind(name)
    .fetch_optional(executor)
    .await
}

pub async fn update_location_layout<'e>(
    executor: impl PgExecutor<'e>,
    params: LocationLayoutUpdate<'_>,
) -> Result<Option<Location>, sqlx::Error> {
    sqlx::query_as::<_, Location>(
        r#"
        UPDATE locations
        SET floor = $3, map_x = $4, map_y = $5, map_w = $6, map_h = $7, map_color = $8
        WHERE household_id = $1 AND id = $2
        RETURNING id, household_id, name, sort_order, floor, map_x, map_y, map_w, map_h, map_color, created_at
        "#,
    )
    .bind(params.household_id)
    .bind(params.location_id)
    .bind(params.floor)
    .bind(params.map_x)
    .bind(params.map_y)
    .bind(params.map_w)
    .bind(params.map_h)
    .bind(params.map_color)
    .fetch_optional(executor)
    .await
}

pub async fn delete_location<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    location_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM locations
        WHERE household_id = $1 AND id = $2
        "#,
    )
    .bind(household_id)
    .bind(location_id)
    .execute(executor)
    .await?;

    Ok(result.rows_affected() > 0)
}
