use std::sync::Arc;

use async_trait::async_trait;
use chrono::Duration;
use shared_kernel::vo::Email;
use shared_kernel::Entity;
use shared_kernel::{Result, UseCase};

use super::dto::{LoginInput, LoginOutput};
use crate::modules::identity_access::domain::ports::{AdminUserRepository, SessionRepository};
use crate::modules::identity_access::domain::value_objects::{PasswordHash, SessionToken};

pub struct AuthenticateAdmin {
    users: Arc<dyn AdminUserRepository>,
    sessions: Arc<dyn SessionRepository>,
    ttl_hours: i64,
}

impl AuthenticateAdmin {
    pub fn new(
        users: Arc<dyn AdminUserRepository>,
        sessions: Arc<dyn SessionRepository>,
        ttl_hours: i64,
    ) -> Self {
        Self {
            users,
            sessions,
            ttl_hours,
        }
    }
}

#[async_trait]
impl UseCase<LoginInput, LoginOutput> for AuthenticateAdmin {
    async fn execute(&self, input: LoginInput) -> Result<LoginOutput> {
        if let Result::Err(errors) = input.validate() {
            return Result::Err(errors);
        }
        let email = match Email::try_new(&input.email) {
            Result::Ok(email) => email,
            Result::Err(errors) => return Result::Err(errors),
        };

        let mut user = match self.users.find_by_email(&email).await {
            Result::Ok(Some(user)) => user,
            Result::Ok(None) => return Result::err("Dados Incorretos"),
            Result::Err(errors) => return Result::Err(errors),
        };

        if !user.is_active() || !user.verify_password(&input.password) {
            return Result::err("Dados Incorretos");
        }

        if user.password_hash().needs_rehash() {
            let new_hash = match PasswordHash::hash_password(&input.password) {
                Result::Ok(hash) => hash,
                Result::Err(errors) => return Result::Err(errors),
            };
            if let Result::Err(errors) = user.upgrade_legacy_hash(new_hash.clone()) {
                return Result::Err(errors);
            }
            if let Result::Err(errors) = self.users.update_password(*user.id(), &new_hash).await {
                return Result::Err(errors);
            }
        }

        let token = match SessionToken::generate(Duration::hours(self.ttl_hours)) {
            Result::Ok(token) => token,
            Result::Err(errors) => return Result::Err(errors),
        };
        let raw = token.raw().unwrap_or_default().to_string();
        let expires_at = token.expires_at();

        if let Result::Err(errors) = self.sessions.create(&token, *user.id()).await {
            return Result::Err(errors);
        }

        Result::ok(LoginOutput {
            admin_user_id: *user.id(),
            session_token: raw,
            expires_at,
        })
    }
}
