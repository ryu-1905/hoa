use std::env;

fn parse_db_max_connections(raw: Option<&str>) -> u32 {
    raw.and_then(|v| v.trim().parse::<u32>().ok())
        .unwrap_or(15)
        .clamp(1, 100)
}

fn parse_cors_origins(raw: Option<&str>) -> Vec<String> {
    raw.map(|value| {
        value
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    })
    .unwrap_or_default()
}

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub database_url: Option<String>,
    pub db_max_connections: u32,
    pub cors_allowed_origins: Vec<String>,
}

impl Config {
    pub fn from_env() -> Self {
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(3000);

        let database_url = env::var("DATABASE_URL")
            .ok()
            .map(|url| url.trim().to_string())
            .filter(|url| !url.is_empty());

        let db_max_connections_raw = env::var("DB_MAX_CONNECTIONS").ok();
        let db_max_connections = parse_db_max_connections(db_max_connections_raw.as_deref());

        let cors_raw = env::var("CORS_ALLOWED_ORIGINS").ok();
        let cors_allowed_origins = parse_cors_origins(cors_raw.as_deref());

        Self {
            port,
            database_url,
            db_max_connections,
            cors_allowed_origins,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_db_max_connections_handles_defaults_and_clamping() {
        assert_eq!(parse_db_max_connections(None), 15);
        assert_eq!(parse_db_max_connections(Some("")), 15);
        assert_eq!(parse_db_max_connections(Some("abc")), 15);
        assert_eq!(parse_db_max_connections(Some("0")), 1);
        assert_eq!(parse_db_max_connections(Some("250")), 100);
        assert_eq!(parse_db_max_connections(Some(" 32 ")), 32);
    }

    #[test]
    fn parse_cors_origins_trims_and_ignores_empty_entries() {
        assert_eq!(parse_cors_origins(None), Vec::<String>::new());
        assert_eq!(parse_cors_origins(Some("   , , ")), Vec::<String>::new());
        assert_eq!(
            parse_cors_origins(Some(" http://localhost:5173 , , https://kho.nhaban.com ")),
            vec![
                "http://localhost:5173".to_string(),
                "https://kho.nhaban.com".to_string()
            ]
        );
    }
}
