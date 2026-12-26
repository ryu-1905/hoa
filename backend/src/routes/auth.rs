use axum::{Json, http::StatusCode};

use crate::{
    error::AppError,
    extractors::{AuthSession, BearerToken, DbPool},
    models::auth::{
        AuthResponse, ChangePasswordRequest, LoginRequest, MeResponse, RegisterRequest,
        UpdateProfileRequest,
    },
    services,
};

pub async fn register(
    DbPool(pool): DbPool,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let res = services::auth::register(&pool, req).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn login(
    DbPool(pool): DbPool,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let res = services::auth::login(&pool, req).await?;
    Ok(Json(res))
}

pub async fn me(session: AuthSession) -> Json<MeResponse> {
    Json(MeResponse {
        user: session.user.into(),
    })
}

pub async fn logout(
    DbPool(pool): DbPool,
    BearerToken(token): BearerToken,
) -> Result<StatusCode, AppError> {
    services::auth::logout(&pool, &token).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_profile(
    session: AuthSession,
    Json(req): Json<UpdateProfileRequest>,
) -> Result<Json<MeResponse>, AppError> {
    let user = services::auth::update_profile(&session.pool, session.user.id, req).await?;
    Ok(Json(MeResponse { user }))
}

pub async fn change_password(
    session: AuthSession,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<StatusCode, AppError> {
    services::auth::change_password(&session.pool, session.user, &session.token_hash, req).await?;
    Ok(StatusCode::NO_CONTENT)
}
