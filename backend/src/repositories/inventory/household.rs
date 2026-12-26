use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::inventory::{Household, HouseholdInvite, HouseholdMemberRow};

pub async fn lock_user_household_creation<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(user_id.to_string())
        .execute(executor)
        .await?;

    Ok(())
}

pub async fn find_membership_by_user<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
) -> Result<Option<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as::<_, (Uuid, String)>(
        r#"
        SELECT household_id, role
        FROM household_members
        WHERE user_id = $1
        ORDER BY joined_at ASC
        LIMIT 1
        "#,
    )
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

pub async fn find_household_by_id<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<Option<Household>, sqlx::Error> {
    sqlx::query_as::<_, Household>(
        r#"
        SELECT id, name, created_at
        FROM households
        WHERE id = $1
        "#,
    )
    .bind(household_id)
    .fetch_optional(executor)
    .await
}

pub async fn create_household<'e>(
    executor: impl PgExecutor<'e>,
    name: &str,
) -> Result<Household, sqlx::Error> {
    sqlx::query_as::<_, Household>(
        r#"
        INSERT INTO households (name)
        VALUES ($1)
        RETURNING id, name, created_at
        "#,
    )
    .bind(name)
    .fetch_one(executor)
    .await
}

pub async fn insert_member<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    user_id: Uuid,
    role: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO household_members (household_id, user_id, role)
        VALUES ($1, $2, $3)
        "#,
    )
    .bind(household_id)
    .bind(user_id)
    .bind(role)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn list_members<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<Vec<HouseholdMemberRow>, sqlx::Error> {
    sqlx::query_as::<_, HouseholdMemberRow>(
        r#"
        SELECT user_id, role, joined_at
        FROM household_members
        WHERE household_id = $1
        ORDER BY joined_at ASC
        "#,
    )
    .bind(household_id)
    .fetch_all(executor)
    .await
}

pub async fn count_members<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM household_members
        WHERE household_id = $1
        "#,
    )
    .bind(household_id)
    .fetch_one(executor)
    .await
}

pub async fn list_user_household_ids<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"
        SELECT household_id
        FROM household_members
        WHERE user_id = $1
        "#,
    )
    .bind(user_id)
    .fetch_all(executor)
    .await
}

pub async fn delete_user_memberships<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        DELETE FROM household_members
        WHERE user_id = $1
        "#,
    )
    .bind(user_id)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn delete_household<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        DELETE FROM households
        WHERE id = $1
        "#,
    )
    .bind(household_id)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn remove_member<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    target_user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM household_members
        WHERE household_id = $1 AND user_id = $2
        "#,
    )
    .bind(household_id)
    .bind(target_user_id)
    .execute(executor)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn update_household_name<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    name: &str,
) -> Result<Household, sqlx::Error> {
    sqlx::query_as::<_, Household>(
        r#"
        UPDATE households
        SET name = $2, updated_at = NOW()
        WHERE id = $1
        RETURNING id, name, created_at
        "#,
    )
    .bind(household_id)
    .bind(name)
    .fetch_one(executor)
    .await
}

pub async fn list_active_invites<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
) -> Result<Vec<HouseholdInvite>, sqlx::Error> {
    sqlx::query_as::<_, HouseholdInvite>(
        r#"
        SELECT code, expires_at, created_at
        FROM household_invites
        WHERE household_id = $1 AND expires_at > NOW()
        ORDER BY created_at DESC
        "#,
    )
    .bind(household_id)
    .fetch_all(executor)
    .await
}

pub async fn create_invite<'e>(
    executor: impl PgExecutor<'e>,
    code: &str,
    household_id: Uuid,
    created_by: Uuid,
    expires_at: DateTime<Utc>,
) -> Result<HouseholdInvite, sqlx::Error> {
    sqlx::query_as::<_, HouseholdInvite>(
        r#"
        INSERT INTO household_invites (code, household_id, created_by, expires_at)
        VALUES ($1, $2, $3, $4)
        RETURNING code, expires_at, created_at
        "#,
    )
    .bind(code)
    .bind(household_id)
    .bind(created_by)
    .bind(expires_at)
    .fetch_one(executor)
    .await
}

pub async fn delete_invite<'e>(
    executor: impl PgExecutor<'e>,
    household_id: Uuid,
    code: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM household_invites
        WHERE household_id = $1 AND code = $2
        "#,
    )
    .bind(household_id)
    .bind(code)
    .execute(executor)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn find_active_invite_by_code<'e>(
    executor: impl PgExecutor<'e>,
    code: &str,
) -> Result<Option<(String, Uuid)>, sqlx::Error> {
    sqlx::query_as::<_, (String, Uuid)>(
        r#"
        SELECT code, household_id
        FROM household_invites
        WHERE code = $1 AND expires_at > NOW()
        "#,
    )
    .bind(code)
    .fetch_optional(executor)
    .await
}

pub async fn delete_expired_invites<'e>(executor: impl PgExecutor<'e>) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM household_invites
        WHERE expires_at <= NOW()
        "#,
    )
    .execute(executor)
    .await?;

    Ok(result.rows_affected())
}
