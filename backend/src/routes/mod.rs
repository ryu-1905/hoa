use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use axum::{
    Router,
    http::{
        HeaderValue, Method, Request, Response,
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    },
    routing::{get, patch, post},
};
use tower_http::{
    classify::ServerErrorsFailureClass,
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};
use tracing::Span;

use crate::state::AppState;

pub mod auth;
pub mod health;
pub mod inventory;

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);

fn build_cors_layer(allowed_origins: &[String]) -> CorsLayer {
    let base = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE, ACCEPT]);

    if allowed_origins.iter().any(|o| o == "*") {
        return base.allow_origin(AllowOrigin::any());
    }

    let origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|origin| match HeaderValue::from_str(origin) {
            Ok(value) => Some(value),
            Err(err) => {
                tracing::warn!(origin = %origin, error = %err, "invalid CORS origin ignored");
                None
            }
        })
        .collect();

    if origins.is_empty() {
        base
    } else {
        base.allow_origin(AllowOrigin::list(origins))
    }
}

pub fn create_router(state: AppState, allowed_origins: &[String]) -> Router {
    let cors = build_cors_layer(allowed_origins);
    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(|request: &Request<_>| {
            let req_id = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            tracing::info_span!(
                "http",
                req_id,
                method = %request.method(),
                path = %request.uri().path()
            )
        })
        .on_response(|response: &Response<_>, latency: Duration, _span: &Span| {
            let status = response.status().as_u16();
            let latency_ms = latency.as_millis();
            if status >= 500 {
                tracing::error!(status, latency_ms, "response sent");
            } else if status >= 400 {
                tracing::warn!(status, latency_ms, "response sent");
            } else {
                tracing::info!(status, latency_ms, "response sent");
            }
        })
        .on_failure(
            |error: ServerErrorsFailureClass, latency: Duration, _span: &Span| {
                tracing::error!(
                    error = %error,
                    latency_ms = latency.as_millis(),
                    "request failed"
                );
            },
        );

    Router::new()
        .route("/health", get(health::health))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/me", get(auth::me))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/auth/profile", patch(auth::update_profile))
        .route("/api/auth/password", patch(auth::change_password))
        .route("/api/inventory/dashboard", get(inventory::dashboard))
        .route(
            "/api/inventory/items",
            get(inventory::list_items).post(inventory::create_item),
        )
        .route(
            "/api/inventory/items/{id}",
            patch(inventory::update_item).delete(inventory::delete_item),
        )
        .route(
            "/api/inventory/items/{id}/adjust",
            patch(inventory::adjust_item_quantity),
        )
        .route(
            "/api/inventory/locations",
            get(inventory::list_locations).post(inventory::create_location),
        )
        .route(
            "/api/inventory/locations/{id}",
            patch(inventory::update_location).delete(inventory::delete_location),
        )
        .route(
            "/api/inventory/locations/{id}/layout",
            patch(inventory::update_location_layout),
        )
        .route(
            "/api/inventory/shopping",
            get(inventory::list_shopping).post(inventory::create_shopping_item),
        )
        .route(
            "/api/inventory/shopping/{id}/toggle",
            patch(inventory::toggle_shopping_item),
        )
        .route(
            "/api/inventory/shopping/{id}",
            axum::routing::delete(inventory::delete_shopping_item),
        )
        .route(
            "/api/inventory/shopping/restock",
            post(inventory::quick_restock),
        )
        .route(
            "/api/inventory/shopping/complete-checked",
            post(inventory::complete_checked_shopping),
        )
        .route("/api/inventory/logs", get(inventory::list_logs))
        .route(
            "/api/inventory/household",
            get(inventory::get_household).patch(inventory::update_household),
        )
        .route(
            "/api/inventory/household/invites",
            post(inventory::create_invite),
        )
        .route(
            "/api/inventory/household/invites/{code}",
            axum::routing::delete(inventory::delete_invite),
        )
        .route(
            "/api/inventory/household/join",
            post(inventory::join_household),
        )
        .route(
            "/api/inventory/household/members/{user_id}",
            axum::routing::delete(inventory::remove_member),
        )
        .layer(cors)
        .layer(trace_layer)
        .with_state(state)
}
