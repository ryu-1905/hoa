use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Serialize)]
struct ErrorBody {
    message: String,
}

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    Conflict(String),
    NotFound(String),
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(msg) => {
                tracing::debug!(status = 400, message = %msg, "client error");
                (StatusCode::BAD_REQUEST, msg)
            }
            Self::Unauthorized(msg) => {
                tracing::debug!(status = 401, message = %msg, "unauthorized request");
                (StatusCode::UNAUTHORIZED, msg)
            }
            Self::Forbidden(msg) => {
                tracing::warn!(status = 403, message = %msg, "forbidden request");
                (StatusCode::FORBIDDEN, msg)
            }
            Self::Conflict(msg) => {
                tracing::debug!(status = 409, message = %msg, "client error");
                (StatusCode::CONFLICT, msg)
            }
            Self::NotFound(msg) => {
                tracing::debug!(status = 404, message = %msg, "client error");
                (StatusCode::NOT_FOUND, msg)
            }
            Self::Internal(msg) => {
                tracing::error!(status = 500, message = %msg, "internal server error");
                (StatusCode::INTERNAL_SERVER_ERROR, msg)
            }
        };

        (status, Json(ErrorBody { message })).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        tracing::error!(error = %err, "database query failed");
        Self::Internal("Lỗi máy chủ nội bộ.".to_string())
    }
}
