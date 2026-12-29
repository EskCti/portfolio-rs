use std::env;
use std::net::SocketAddr;
use std::sync::Arc;

use api::modules::identity_access::application::dto::{SeedAdminInput, SeedAdminOutput};
use api::modules::identity_access::application::seed_admin::SeedAdmin;
use api::modules::identity_access::domain::ports::MailerPort;
use api::modules::identity_access::infrastructure::mailer::{LogMailer, SmtpMailer};
use api::modules::identity_access::infrastructure::persistence::admin_user_repository_sqlx::AdminUserRepositorySqlx;
use api::{router, AppState};
use clap::{Parser, Subcommand};
use shared_kernel::UseCase;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;

#[derive(Debug, Parser)]
#[command(name = "api", about = "API do portfólio e comandos de bootstrap")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Cria o administrador inicial (seed) a partir de SEED_ADMIN_EMAIL e SEED_ADMIN_PASSWORD.
    SeedAdmin,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cli = Cli::parse();
    match cli.command {
        Some(Command::SeedAdmin) => run_seed_admin().await,
        None => run_server().await,
    }
}

async fn run_server() -> anyhow::Result<()> {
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

async fn run_seed_admin() -> anyhow::Result<()> {
    let seed_email = env::var("SEED_ADMIN_EMAIL")
        .map_err(|_| anyhow::anyhow!("SEED_ADMIN_EMAIL is required"))?;
    let seed_password = env::var("SEED_ADMIN_PASSWORD")
        .map_err(|_| anyhow::anyhow!("SEED_ADMIN_PASSWORD is required"))?;
    let input = SeedAdminInput {
        email: seed_email,
        password: seed_password,
    };

    if let shared_kernel::Result::Err(errors) = input.validate() {
        return Err(anyhow::anyhow!(
            "{}",
            shared_kernel::Result::<()>::fail(errors).errors_message()
        ));
    }

    let settings = config::Settings::from_env()?;
    let db = sqlx::PgPool::connect(&settings.database_url).await?;
    sqlx::migrate!("../../migrations").run(&db).await?;

    let users = Arc::new(AdminUserRepositorySqlx::new(db));
    let use_case = SeedAdmin::new(users);
    let output = match use_case.execute(input).await {
        shared_kernel::Result::Ok(output) => output,
        shared_kernel::Result::Err(errors) => {
            return Err(anyhow::anyhow!(
                "{}",
                shared_kernel::Result::<()>::fail(errors).errors_message()
            ));
        }
    };

    match output {
        SeedAdminOutput::Created { email, .. } => {
            println!("administrador criado: {email}");
        }
        SeedAdminOutput::AlreadyExists { email } => {
            println!("administrador já existe: {email} (seed ignorado)");
        }
        SeedAdminOutput::ActiveAdminExists => {
            println!("já existe administrador ativo (seed ignorado)");
        }
    }

    Ok(())
}
