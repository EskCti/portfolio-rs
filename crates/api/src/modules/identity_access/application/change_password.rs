use std::sync::Arc;

use async_trait::async_trait;
use shared_kernel::{Result, UseCase};

use super::dto::ChangePasswordInput;
use crate::modules::identity_access::domain::ports::{AdminUserRepository, SessionRepository};
use crate::modules::identity_access::domain::value_objects::PasswordHash;

pub struct ChangePassword {
    users: Arc<dyn AdminUserRepository>,
    sessions: Arc<dyn SessionRepository>,
}

impl ChangePassword {
    pub fn new(users: Arc<dyn AdminUserRepository>, sessions: Arc<dyn SessionRepository>) -> Self {
        Self { users, sessions }
    }
}

#[async_trait]
impl UseCase<ChangePasswordInput, ()> for ChangePassword {
    async fn execute(&self, input: ChangePasswordInput) -> Result<()> {
        if let Result::Err(errors) = input.validate() {
            return Result::Err(errors);
        }

        let mut user = match self.users.find_by_id(input.admin_user_id).await {
            Result::Ok(Some(user)) => user,
            Result::Ok(None) => return Result::err("administrador não encontrado"),
            Result::Err(errors) => return Result::Err(errors),
        };

        if !user.verify_password(&input.current_password) {
            return Result::err("senha atual incorreta");
        }

        let new_hash = match PasswordHash::hash_password(&input.new_password) {
            Result::Ok(hash) => hash,
            Result::Err(errors) => return Result::Err(errors),
        };

        let event = user.change_password(new_hash.clone());

        if let Result::Err(errors) = self
            .users
            .update_password(input.admin_user_id, &new_hash)
            .await
        {
            return Result::Err(errors);
        }
        if let Result::Err(errors) = self
            .sessions
            .revoke_others(input.admin_user_id, &input.current_session_hash)
            .await
        {
            return Result::Err(errors);
        }

        tracing::info!(?event, "domain event");
        Result::ok(())
    }
}
