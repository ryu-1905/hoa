use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::auth::UserRow;

pub async fn create_user<'e>(
    executor: impl PgExecutor<'e>,
    nickname: &str,
    email: &str,
    password_hash: &str,
) -> Result<UserRow, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        r#"
        INSERT INTO users (nickname, email, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, nickname, email, password_hash, created_at
        "#,
    )
    .bind(nickname)
    .bind(email)
    .bind(password_hash)
    .fetch_one(executor)
    .await
}

pub async fn find_user_by_email<'e>(
    executor: impl PgExecutor<'e>,
    email: &str,
) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, nickname, email, password_hash, created_at
        FROM users
        WHERE LOWER(email) = LOWER($1)
        "#,
    )
    .bind(email)
    .fetch_optional(executor)
    .await
}

pub async fn find_user_by_id<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, nickname, email, password_hash, created_at
        FROM users
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

pub async fn find_users_by_ids<'e>(
    executor: impl PgExecutor<'e>,
    user_ids: &[Uuid],
) -> Result<Vec<UserRow>, sqlx::Error> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }

    sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, nickname, email, password_hash, created_at
        FROM users
        WHERE id = ANY($1)
        "#,
    )
    .bind(user_ids)
    .fetch_all(executor)
    .await
}

pub async fn create_session<'e>(
    executor: impl PgExecutor<'e>,
    token_hash: &str,
    user_id: Uuid,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO sessions (token_hash, user_id, expires_at)
        VALUES ($1, $2, $3)
        "#,
    )
    .bind(token_hash)
    .bind(user_id)
    .bind(expires_at)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn find_session_user_id<'e>(
    executor: impl PgExecutor<'e>,
    token_hash: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"
        SELECT user_id
        FROM sessions
        WHERE token_hash = $1 AND expires_at > NOW()
        "#,
    )
    .bind(token_hash)
    .fetch_optional(executor)
    .await
}

pub async fn delete_session<'e>(
    executor: impl PgExecutor<'e>,
    token_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        DELETE FROM sessions
        WHERE token_hash = $1
        "#,
    )
    .bind(token_hash)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn update_user_nickname<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    nickname: &str,
) -> Result<UserRow, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        r#"
        UPDATE users
        SET nickname = $1, updated_at = NOW()
        WHERE id = $2
        RETURNING id, nickname, email, password_hash, created_at
        "#,
    )
    .bind(nickname)
    .bind(user_id)
    .fetch_one(executor)
    .await
}

pub async fn update_user_password<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE users
        SET password_hash = $1, updated_at = NOW()
        WHERE id = $2
        "#,
    )
    .bind(password_hash)
    .bind(user_id)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn delete_other_sessions<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    keep_token_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        DELETE FROM sessions
        WHERE user_id = $1 AND token_hash <> $2
        "#,
    )
    .bind(user_id)
    .bind(keep_token_hash)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn delete_expired_sessions<'e>(
    executor: impl PgExecutor<'e>,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM sessions
        WHERE expires_at <= NOW()
        "#,
    )
    .execute(executor)
    .await?;

    Ok(result.rows_affected())
}
