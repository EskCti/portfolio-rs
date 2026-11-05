use async_trait::async_trait;
use shared_kernel::{EntityId, Result};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::identity_access::domain::ports::SessionRepository;
use crate::modules::identity_access::domain::value_objects::SessionToken;

pub struct SessionRepositorySqlx {
    pool: PgPool,
}

impl SessionRepositorySqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SessionRepository for SessionRepositorySqlx {
    async fn create(&self, token: &SessionToken, admin_user_id: EntityId) -> Result<()> {
        let result = sqlx::query(
            "INSERT INTO identity_access.session (id, admin_user_id, token_hash, expires_at) \
             VALUES ($1, $2, $3, $4)",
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
                tracing::error!("falha ao criar sessão: {error}");
                Result::err("erro interno")
            }
        }
    }

    async fn find_valid(&self, token_hash: &str) -> Result<Option<EntityId>> {
        let row = match sqlx::query_as::<_, (Uuid,)>(
            "SELECT admin_user_id FROM identity_access.session \
             WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > now()",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        {
            Ok(row) => row,
            Err(error) => {
                tracing::error!("falha ao validar sessão: {error}");
                return Result::err("erro interno");
            }
        };

        Result::ok(row.map(|(admin_user_id,)| admin_user_id))
    }

    async fn revoke(&self, token_hash: &str) -> Result<()> {
        let result = sqlx::query(
            "UPDATE identity_access.session SET revoked_at = now() \
             WHERE token_hash = $1 AND revoked_at IS NULL",
        )
        .bind(token_hash)
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => Result::ok(()),
            Err(error) => {
                tracing::error!("falha ao revogar sessão: {error}");
                Result::err("erro interno")
            }
        }
    }

    async fn revoke_others(&self, admin_user_id: EntityId, keep_token_hash: &str) -> Result<()> {
        let result = sqlx::query(
            "UPDATE identity_access.session SET revoked_at = now() \
             WHERE admin_user_id = $1 AND token_hash <> $2 AND revoked_at IS NULL",
        )
        .bind(admin_user_id)
        .bind(keep_token_hash)
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => Result::ok(()),
            Err(error) => {
                tracing::error!("falha ao revogar outras sessões: {error}");
                Result::err("erro interno")
            }
        }
    }
}
