use std::env;

#[derive(Debug, Clone)]
pub struct Settings {
    pub bind_addr: String,
    pub database_url: String,
    pub session_ttl_hours: i64,
    pub session_cookie_secure: bool,
    pub bridge_secret: String,
    pub app_base_url: String,
}

impl Settings {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:4000".into()),
            database_url: env::var("DATABASE_URL")
                .map_err(|_| anyhow::anyhow!("DATABASE_URL is required"))?,
            session_ttl_hours: env::var("SESSION_TTL_HOURS")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(8),
            session_cookie_secure: env::var("SESSION_COOKIE_SECURE")
                .map(|value| value != "false" && value != "0")
                .unwrap_or(true),
            bridge_secret: env::var("BRIDGE_SECRET").unwrap_or_default(),
            app_base_url: env::var("APP_BASE_URL")
                .unwrap_or_else(|_| "http://localhost:3000".into()),
        })
    }
}
