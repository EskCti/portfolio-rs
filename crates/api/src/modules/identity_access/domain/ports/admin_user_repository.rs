use async_trait::async_trait;
use shared_kernel::vo::Email;
use shared_kernel::{EntityId, Result};

use crate::modules::identity_access::domain::entity::AdminUser;
use crate::modules::identity_access::domain::value_objects::{PasswordHash, PasswordResetToken};

#[async_trait]
pub trait AdminUserRepository: Send + Sync {
    async fn find_by_email(&self, email: &Email) -> Result<Option<AdminUser>>;
    async fn find_by_id(&self, id: EntityId) -> Result<Option<AdminUser>>;
    async fn find_active(&self) -> Result<Option<AdminUser>>;
    async fn save(&self, user: &AdminUser) -> Result<()>;
    async fn update_password(&self, id: EntityId, hash: &PasswordHash) -> Result<()>;
    async fn attach_reset_token(&self, id: EntityId, token: &PasswordResetToken) -> Result<()>;
}
