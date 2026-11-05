use async_trait::async_trait;
use shared_kernel::{EntityId, Result};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::identity_access::domain::ports::PasswordResetTokenRepository;
use crate::modules::identity_access::domain::value_objects::PasswordResetToken;

pub struct PasswordResetTokenRepositorySqlx {
    pool: PgPool,
}

impl PasswordResetTokenRepositorySqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PasswordResetTokenRepository for PasswordResetTokenRepositorySqlx {
    async fn store(&self, token: &PasswordResetToken, admin_user_id: EntityId) -> Result<()> {
        let result = sqlx::query(
            "INSERT INTO identity_access.password_reset_token \
             (id, admin_user_id, token_hash, expires_at) VALUES ($1, $2, $3, $4)",
        )
        .bind(Uuid::new_v4())
        .bind(admin_user_id)
        .bind(token.hash())
        .bind(token.expires_at())
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => Result::ok(()),
            Err(error) => {
                tracing::error!("falha ao armazenar token de recuperação: {error}");
                Result::err("erro interno")
            }
        }
    }

    async fn consume(&self, token_hash: &str) -> Result<Option<EntityId>> {
        let row = match sqlx::query_as::<_, (Uuid,)>(
            "UPDATE identity_access.password_reset_token SET used_at = now() \
             WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now() \
             RETURNING admin_user_id",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        {
            Ok(row) => row,
            Err(error) => {
                tracing::error!("falha ao consumir token de recuperação: {error}");
                return Result::err("erro interno");
            }
        };

        Result::ok(row.map(|(admin_user_id,)| admin_user_id))
    }

    async fn invalidate_pending(&self, admin_user_id: EntityId) -> Result<()> {
        let result = sqlx::query(
            "UPDATE identity_access.password_reset_token SET used_at = now() \
             WHERE admin_user_id = $1 AND used_at IS NULL",
        )
        .bind(admin_user_id)
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => Result::ok(()),
            Err(error) => {
                tracing::error!("falha ao invalidar tokens pendentes: {error}");
                Result::err("erro interno")
            }
        }
    }
}
