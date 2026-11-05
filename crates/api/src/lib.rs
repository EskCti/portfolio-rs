pub mod modules;

use std::sync::Arc;

use axum::Router;
use modules::identity_access::domain::ports::MailerPort;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub mailer: Arc<dyn MailerPort>,
    pub session_ttl_hours: i64,
    pub cookie_secure: bool,
    pub bridge_secret: String,
    pub app_base_url: String,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(modules::health::routes())
        .merge(modules::identity_access::interfaces::http::routes())
        .with_state(state)
}
