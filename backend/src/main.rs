use std::{net::SocketAddr, time::Duration};

use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use backend::{config, repositories, routes, state};

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("backend=info,tower_http=info,sqlx::query=warn"));

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_target(true))
        .init();
}

fn spawn_cleanup_task(pool: sqlx::PgPool) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(3600));
        loop {
            interval.tick().await;
            match repositories::auth::delete_expired_sessions(&pool).await {
                Ok(removed) if removed > 0 => {
                    tracing::info!(removed, "cleaned up expired sessions");
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::error!(error = %err, "cleanup error for expired sessions");
                }
            }
            match repositories::inventory::household::delete_expired_invites(&pool).await {
                Ok(removed) if removed > 0 => {
                    tracing::info!(removed, "cleaned up expired invites");
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::error!(error = %err, "cleanup error for expired invites");
                }
            }
        }
    });
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::error!(error = %err, "failed to listen for shutdown signal");
    }
    tracing::info!("shutdown signal received, stopping server");
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    init_tracing();

    let config = config::Config::from_env();
    let state = state::AppState::new(&config);

    if let Some(pool) = &state.db {
        sqlx::migrate!("./migrations")
            .run(pool)
            .await
            .expect("Failed to run database migrations");
        tracing::info!("database migrations applied");

        spawn_cleanup_task(pool.clone());
    } else {
        tracing::warn!("DATABASE_URL is not configured; running without database");
    }

    if config.cors_allowed_origins.is_empty() {
        tracing::info!("CORS allowed origins: none (server-to-server only)");
    } else {
        tracing::info!(
            origins = %config.cors_allowed_origins.join(", "),
            "CORS allowed origins configured"
        );
    }

    let app = routes::create_router(state, &config.cors_allowed_origins);

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!(address = %addr, "backend listening");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Server error");
}
