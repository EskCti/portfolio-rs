use async_trait::async_trait;
use shared_kernel::vo::Email;
use shared_kernel::Entity;
use shared_kernel::{EntityId, Result};
use sqlx::PgPool;

use super::rows::AdminUserRow;
use crate::modules::identity_access::domain::entity::AdminUser;
use crate::modules::identity_access::domain::ports::AdminUserRepository;
use crate::modules::identity_access::domain::value_objects::{PasswordHash, PasswordResetToken};

pub struct AdminUserRepositorySqlx {
    pool: PgPool,
}

impl AdminUserRepositorySqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AdminUserRepository for AdminUserRepositorySqlx {
    async fn find_by_email(&self, email: &Email) -> Result<Option<AdminUser>> {
        let row = match sqlx::query_as::<_, AdminUserRow>(
            "SELECT id, email, password_hash, reset_token_hash, reset_expires_at, status \
             FROM identity_access.admin_user WHERE email = $1",
        )
        .bind(email.value())
        .fetch_optional(&self.pool)
        .await
        {
            Ok(row) => row,
            Err(error) => {
                tracing::error!("falha ao buscar administrador por e-mail: {error}");
                return Result::err("erro interno");
            }
        };

        match row {
            Some(row) => match row.to_domain() {
                Result::Ok(user) => Result::ok(Some(user)),
                Result::Err(errors) => Result::Err(errors),
            },
            None => Result::ok(None),
        }
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<AdminUser>> {
        let row = match sqlx::query_as::<_, AdminUserRow>(
            "SELECT id, email, password_hash, reset_token_hash, reset_expires_at, status \
             FROM identity_access.admin_user WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        {
            Ok(row) => row,
            Err(error) => {
                tracing::error!("falha ao buscar administrador por id: {error}");
                return Result::err("erro interno");
            }
        };

        match row {
            Some(row) => match row.to_domain() {
                Result::Ok(user) => Result::ok(Some(user)),
                Result::Err(errors) => Result::Err(errors),
            },
            None => Result::ok(None),
        }
    }

    async fn find_active(&self) -> Result<Option<AdminUser>> {
        let row = match sqlx::query_as::<_, AdminUserRow>(
            "SELECT id, email, password_hash, reset_token_hash, reset_expires_at, status \
             FROM identity_access.admin_user WHERE status = 'active' LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await
        {
            Ok(row) => row,
            Err(error) => {
                tracing::error!("falha ao buscar administrador ativo: {error}");
                return Result::err("erro interno");
            }
        };

        match row {
            Some(row) => match row.to_domain() {
                Result::Ok(user) => Result::ok(Some(user)),
                Result::Err(errors) => Result::Err(errors),
            },
            None => Result::ok(None),
        }
    }

    async fn save(&self, user: &AdminUser) -> Result<()> {
        let result = sqlx::query(
            "INSERT INTO identity_access.admin_user \
             (id, email, password_hash, reset_token_hash, reset_expires_at, status) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (id) DO UPDATE SET \
             email = EXCLUDED.email, password_hash = EXCLUDED.password_hash, \
             reset_token_hash = EXCLUDED.reset_token_hash, \
             reset_expires_at = EXCLUDED.reset_expires_at, \
             status = EXCLUDED.status, updated_at = now()",
        )
        .bind(*user.id())
        .bind(user.email().value())
        .bind(user.password_hash().value())
        .bind(user.reset_token().map(PasswordResetToken::hash))
        .bind(user.reset_expires_at())
        .bind(user.status().as_str())
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => Result::ok(()),
            Err(error) => {
                if let Some(db_error) = error.as_database_error() {
                    match db_error.constraint() {
                        Some("admin_user_single_active") => {
                            return Result::err("já existe administrador ativo");
                        }
                        Some("admin_user_email_key") => {
                            return Result::err("e-mail já cadastrado");
                        }
                        _ => {}
                    }
                }
                tracing::error!("falha ao salvar administrador: {error}");
                Result::err("erro interno")
            }
        }
    }

    async fn update_password(&self, id: EntityId, hash: &PasswordHash) -> Result<()> {
        let result = sqlx::query(
            "UPDATE identity_access.admin_user \
             SET password_hash = $2, reset_token_hash = NULL, reset_expires_at = NULL, \
             updated_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(hash.value())
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => Result::ok(()),
            Err(error) => {
                tracing::error!("falha ao atualizar senha: {error}");
                Result::err("erro interno")
            }
        }
    }

    async fn attach_reset_token(&self, id: EntityId, token: &PasswordResetToken) -> Result<()> {
        let result = sqlx::query(
            "UPDATE identity_access.admin_user \
             SET reset_token_hash = $2, reset_expires_at = $3, updated_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(token.hash())
        .bind(token.expires_at())
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => Result::ok(()),
            Err(error) => {
                tracing::error!("falha ao anexar token de recuperação: {error}");
                Result::err("erro interno")
            }
        }
    }
}
