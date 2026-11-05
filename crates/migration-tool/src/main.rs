use std::env;

use api::modules::identity_access::domain::entity::AdminUser;
use api::modules::identity_access::domain::ports::AdminUserRepository;
use api::modules::identity_access::infrastructure::persistence::admin_user_repository_sqlx::AdminUserRepositorySqlx;
use clap::Parser;
use migration_tool::{ImportReport, LegacyCredentialMapper};
use shared_kernel::Result as DomainResult;
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

#[derive(Debug, Parser)]
#[command(
    name = "legacy-import",
    about = "Importa dados do legado MySQL para o Postgres alvo"
)]
struct Cli {
    /// Fase do import (somente 1 nesta change).
    #[arg(long, default_value_t = 1)]
    phase: u8,

    /// Valida e relata sem gravar no Postgres.
    #[arg(long)]
    dry_run: bool,
}

#[derive(Debug)]
struct LegacySettings {
    host: String,
    port: u16,
    user: String,
    password: String,
    database: String,
}

impl LegacySettings {
    fn from_env() -> Self {
        Self {
            host: env::var("LEGACY_DB_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            port: env::var("LEGACY_DB_PORT")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(3306),
            user: env::var("LEGACY_DB_USER").unwrap_or_else(|_| "migrator".into()),
            password: env::var("LEGACY_DB_PASSWORD").unwrap_or_default(),
            database: env::var("LEGACY_DB_NAME").unwrap_or_else(|_| "portfolio_ka".into()),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().init();

    let cli = Cli::parse();
    anyhow::ensure!(cli.phase == 1, "somente a fase 1 é suportada nesta change");

    let legacy = LegacySettings::from_env();
    let database_url =
        env::var("DATABASE_URL").map_err(|_| anyhow::anyhow!("DATABASE_URL is required"))?;

    let mysql_options = MySqlConnectOptions::new()
        .host(&legacy.host)
        .port(legacy.port)
        .username(&legacy.user)
        .password(&legacy.password)
        .database(&legacy.database);
    let mysql = MySqlPoolOptions::new()
        .max_connections(2)
        .connect_with(mysql_options)
        .await?;
    let pg = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await?;

    sqlx::migrate!("../../migrations").run(&pg).await?;

    let mut report = ImportReport::default();
    let row = sqlx::query_as::<_, (String, String)>("SELECT email, senha FROM config LIMIT 1")
        .fetch_optional(&mysql)
        .await?;

    match row {
        Some((email, senha)) => match LegacyCredentialMapper::map(&email, &senha) {
            DomainResult::Ok(credential) => {
                if cli.dry_run {
                    report.imported += 1;
                    println!(
                        "dry-run: credencial válida para {}",
                        credential.email.value()
                    );
                } else {
                    import_credential(&pg, credential, &mut report).await;
                }
            }
            DomainResult::Err(errors) => {
                report.exception(format!(
                    "credencial inválida: {}",
                    DomainResult::<()>::fail(errors).errors_message()
                ));
            }
        },
        None => report.exception("tabela config sem linha para importar"),
    }

    let mode = if cli.dry_run { "dry-run" } else { "real" };
    println!(
        "import fase 1 ({mode}) — importados={} ignorados={} exceções={}",
        report.imported,
        report.skipped,
        report.exceptions.len()
    );
    for exception in &report.exceptions {
        println!("- {exception}");
    }

    Ok(())
}

async fn import_credential(
    pg: &sqlx::PgPool,
    credential: migration_tool::LegacyCredential,
    report: &mut ImportReport,
) {
    let repository = AdminUserRepositorySqlx::new(pg.clone());

    match repository.find_by_email(&credential.email).await {
        DomainResult::Ok(Some(_)) => report.skipped += 1,
        DomainResult::Ok(None) => {
            let user =
                match AdminUser::create(Uuid::new_v4(), credential.email, credential.password_hash)
                {
                    DomainResult::Ok(user) => user,
                    DomainResult::Err(errors) => {
                        report.exception(format!(
                            "falha ao criar administrador: {}",
                            DomainResult::<()>::fail(errors).errors_message()
                        ));
                        return;
                    }
                };

            match repository.save(&user).await {
                DomainResult::Ok(()) => report.imported += 1,
                DomainResult::Err(errors) => report.exception(format!(
                    "falha ao gravar administrador: {}",
                    DomainResult::<()>::fail(errors).errors_message()
                )),
            }
        }
        DomainResult::Err(errors) => report.exception(format!(
            "falha ao consultar administrador: {}",
            DomainResult::<()>::fail(errors).errors_message()
        )),
    }
}
