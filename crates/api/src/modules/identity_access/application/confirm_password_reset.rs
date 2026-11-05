use std::sync::Arc;

use async_trait::async_trait;
use shared_kernel::{Result, UseCase};

use super::dto::PasswordResetConfirmInput;
use crate::modules::identity_access::domain::ports::{
    AdminUserRepository, PasswordResetTokenRepository,
};
use crate::modules::identity_access::domain::value_objects::{PasswordHash, PasswordResetToken};

pub struct ConfirmPasswordReset {
    users: Arc<dyn AdminUserRepository>,
    tokens: Arc<dyn PasswordResetTokenRepository>,
}

impl ConfirmPasswordReset {
    pub fn new(
        users: Arc<dyn AdminUserRepository>,
        tokens: Arc<dyn PasswordResetTokenRepository>,
    ) -> Self {
        Self { users, tokens }
    }
}

#[async_trait]
impl UseCase<PasswordResetConfirmInput, ()> for ConfirmPasswordReset {
    async fn execute(&self, input: PasswordResetConfirmInput) -> Result<()> {
        if let Result::Err(errors) = input.validate() {
            return Result::Err(errors);
        }

        let token_hash = PasswordResetToken::hash_raw(&input.token);
        let admin_user_id = match self.tokens.consume(&token_hash).await {
            Result::Ok(Some(id)) => id,
            Result::Ok(None) => return Result::err("link inválido ou expirado"),
            Result::Err(errors) => return Result::Err(errors),
        };

        let mut user = match self.users.find_by_id(admin_user_id).await {
            Result::Ok(Some(user)) => user,
            Result::Ok(None) => return Result::err("link inválido ou expirado"),
            Result::Err(errors) => return Result::Err(errors),
        };

        let new_hash = match PasswordHash::hash_password(&input.new_password) {
            Result::Ok(hash) => hash,
            Result::Err(errors) => return Result::Err(errors),
        };

        let event = match user.confirm_reset(new_hash.clone()) {
            Result::Ok(event) => event,
            Result::Err(errors) => return Result::Err(errors),
        };

        if let Result::Err(errors) = self.users.update_password(admin_user_id, &new_hash).await {
            return Result::Err(errors);
        }

        tracing::info!(?event, "domain event");
        Result::ok(())
    }
}
