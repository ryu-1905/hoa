use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: Option<PgPool>,
}

impl AppState {
    pub fn new(config: &Config) -> Self {
        let db = config.database_url.as_deref().and_then(|url| {
            match PgPoolOptions::new()
                .max_connections(config.db_max_connections)
                .acquire_timeout(Duration::from_secs(5))
                .idle_timeout(Duration::from_secs(300))
                .connect_lazy(url)
            {
                Ok(pool) => Some(pool),
                Err(err) => {
                    tracing::error!(error = %err, "invalid DATABASE_URL");
                    None
                }
            }
        });

        Self { db }
    }
}
