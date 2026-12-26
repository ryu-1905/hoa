use axum::{Json, extract::State};

use crate::{models::health::HealthResponse, services, state::AppState};

pub async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(services::health::check_health(state.db.as_ref()).await)
}
