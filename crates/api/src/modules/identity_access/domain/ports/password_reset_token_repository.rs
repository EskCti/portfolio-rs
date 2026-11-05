use async_trait::async_trait;
use shared_kernel::{EntityId, Result};

use crate::modules::identity_access::domain::value_objects::PasswordResetToken;

#[async_trait]
pub trait PasswordResetTokenRepository: Send + Sync {
    async fn store(&self, token: &PasswordResetToken, admin_user_id: EntityId) -> Result<()>;
    async fn consume(&self, token_hash: &str) -> Result<Option<EntityId>>;
    async fn invalidate_pending(&self, admin_user_id: EntityId) -> Result<()>;
}
