use sqlx::PgPool;

use crate::{models::health::HealthResponse, repositories};

pub async fn check_health(db: Option<&PgPool>) -> HealthResponse {
    let database = match db {
        Some(pool) => match repositories::health::ping(pool).await {
            Ok(()) => "connected",
            Err(err) => {
                tracing::error!(error = %err, "health check database ping failed");
                "disconnected"
            }
        },
        None => "unconfigured",
    };

    HealthResponse {
        status: "ok",
        database,
    }
}
