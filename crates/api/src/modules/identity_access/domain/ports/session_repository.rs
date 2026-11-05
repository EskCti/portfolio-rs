use async_trait::async_trait;
use shared_kernel::{EntityId, Result};

use crate::modules::identity_access::domain::value_objects::SessionToken;

#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn create(&self, token: &SessionToken, admin_user_id: EntityId) -> Result<()>;
    async fn find_valid(&self, token_hash: &str) -> Result<Option<EntityId>>;
    async fn revoke(&self, token_hash: &str) -> Result<()>;
    async fn revoke_others(&self, admin_user_id: EntityId, keep_token_hash: &str) -> Result<()>;
}
