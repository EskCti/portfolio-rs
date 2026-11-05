use std::net::SocketAddr;
use std::sync::Arc;

use api::modules::identity_access::domain::ports::MailerPort;
use api::modules::identity_access::infrastructure::mailer::{LogMailer, SmtpMailer};
use api::{router, AppState};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let settings = config::Settings::from_env()?;
    let db = sqlx::PgPool::connect(&settings.database_url).await?;

    sqlx::migrate!("../../migrations").run(&db).await?;
    tracing::info!("database migrations applied");

    let mailer: Arc<dyn MailerPort> = match SmtpMailer::from_env()? {
        Some(mailer) => Arc::new(mailer),
        None => Arc::new(LogMailer),
    };

    let state = AppState {
        db,
        mailer,
        session_ttl_hours: settings.session_ttl_hours,
        cookie_secure: settings.session_cookie_secure,
        bridge_secret: settings.bridge_secret,
        app_base_url: settings.app_base_url,
    };
    let app = router(state);

    let addr: SocketAddr = settings.bind_addr.parse()?;
    tracing::info!("listening on {addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
