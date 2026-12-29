use std::sync::Arc;

use async_trait::async_trait;
use shared_kernel::vo::Email;
use shared_kernel::{Entity, Result, UseCase};
use uuid::Uuid;

use super::dto::{SeedAdminInput, SeedAdminOutput};
use crate::modules::identity_access::domain::entity::AdminUser;
use crate::modules::identity_access::domain::ports::AdminUserRepository;
use crate::modules::identity_access::domain::value_objects::PasswordHash;

pub struct SeedAdmin {
    users: Arc<dyn AdminUserRepository>,
}

impl SeedAdmin {
    pub fn new(users: Arc<dyn AdminUserRepository>) -> Self {
        Self { users }
    }
}

#[async_trait]
impl UseCase<SeedAdminInput, SeedAdminOutput> for SeedAdmin {
    async fn execute(&self, input: SeedAdminInput) -> Result<SeedAdminOutput> {
        if let Result::Err(errors) = input.validate() {
            return Result::Err(errors);
        }

        let email = match Email::try_new(&input.email) {
            Result::Ok(email) => email,
            Result::Err(errors) => return Result::Err(errors),
        };

        match self.users.find_by_email(&email).await {
            Result::Ok(Some(_)) => {
                return Result::ok(SeedAdminOutput::AlreadyExists {
                    email: email.value().to_string(),
                });
            }
            Result::Ok(None) => {}
            Result::Err(errors) => return Result::Err(errors),
        }

        match self.users.find_active().await {
            Result::Ok(Some(_)) => return Result::ok(SeedAdminOutput::ActiveAdminExists),
            Result::Ok(None) => {}
            Result::Err(errors) => return Result::Err(errors),
        }

        let hash = match PasswordHash::hash_password(&input.password) {
            Result::Ok(hash) => hash,
            Result::Err(errors) => return Result::Err(errors),
        };

        let user = match AdminUser::create(Uuid::new_v4(), email.clone(), hash) {
            Result::Ok(user) => user,
            Result::Err(errors) => return Result::Err(errors),
        };

        if let Result::Err(errors) = self.users.save(&user).await {
            return Result::Err(errors);
        }

        Result::ok(SeedAdminOutput::Created {
            admin_user_id: *user.id(),
            email: email.value().to_string(),
        })
    }
}
