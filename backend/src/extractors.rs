use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use sqlx::PgPool;

use crate::{
    error::AppError,
    models::{auth::PublicUser, auth::UserRow, inventory::Household},
    services,
    state::AppState,
};

pub struct DbPool(pub PgPool);

impl FromRequestParts<AppState> for DbPool {
    type Rejection = AppError;

    async fn from_request_parts(
        _parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let pool = state
            .db
            .clone()
            .ok_or_else(|| AppError::Internal("Cơ sở dữ liệu chưa được cấu hình.".to_string()))?;
        Ok(Self(pool))
    }
}

pub struct BearerToken(pub String);

impl FromRequestParts<AppState> for BearerToken {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let value = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Thiếu thông tin xác thực.".to_string()))?;

        let token = value
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| AppError::Unauthorized("Định dạng token không hợp lệ.".to_string()))?;

        Ok(Self(token.to_string()))
    }
}

pub struct AuthSession {
    pub pool: PgPool,
    pub token_hash: String,
    pub user: UserRow,
}

impl FromRequestParts<AppState> for AuthSession {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let DbPool(pool) = DbPool::from_request_parts(parts, state).await?;
        let BearerToken(token) = BearerToken::from_request_parts(parts, state).await?;
        let (token_hash, user) = services::auth::authenticate_session(&pool, &token).await?;
        Ok(Self {
            pool,
            token_hash,
            user,
        })
    }
}

pub struct HouseholdContext {
    pub pool: PgPool,
    pub user: PublicUser,
    pub household: Household,
    pub role: String,
}

impl HouseholdContext {
    pub fn require_owner(&self) -> Result<(), AppError> {
        if self.role != "owner" {
            return Err(AppError::Forbidden(
                "Chỉ chủ hộ mới có quyền thực hiện thao tác này.".to_string(),
            ));
        }
        Ok(())
    }
}

impl FromRequestParts<AppState> for HouseholdContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let session = AuthSession::from_request_parts(parts, state).await?;
        let (household, role) = services::inventory::household::ensure_user_household(
            &session.pool,
            session.user.id,
            &session.user.nickname,
        )
        .await?;
        Ok(Self {
            pool: session.pool,
            user: session.user.into(),
            household,
            role,
        })
    }
}
