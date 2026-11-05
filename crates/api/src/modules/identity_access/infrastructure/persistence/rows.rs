use chrono::{DateTime, Utc};
use shared_kernel::vo::Email;
use shared_kernel::Result;
use uuid::Uuid;

use crate::modules::identity_access::domain::entity::{AdminUser, AdminUserStatus};
use crate::modules::identity_access::domain::value_objects::{PasswordHash, PasswordResetToken};

#[derive(Debug, sqlx::FromRow)]
pub struct AdminUserRow {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub reset_token_hash: Option<String>,
    pub reset_expires_at: Option<DateTime<Utc>>,
    pub status: String,
}

impl AdminUserRow {
    pub fn to_domain(&self) -> Result<AdminUser> {
        let email = match Email::try_new(&self.email) {
            Result::Ok(email) => email,
            Result::Err(errors) => return Result::Err(errors),
        };

        let password_hash = match PasswordHash::from_argon2_phc(&self.password_hash) {
            Result::Ok(hash) => hash,
            Result::Err(_) => match PasswordHash::from_legacy_bcrypt(&self.password_hash) {
                Result::Ok(hash) => hash,
                Result::Err(errors) => return Result::Err(errors),
            },
        };

        let status = match AdminUserStatus::parse(&self.status) {
            Result::Ok(status) => status,
            Result::Err(errors) => return Result::Err(errors),
        };

        let reset_token = match (&self.reset_token_hash, self.reset_expires_at) {
            (Some(hash), Some(expires_at)) => Some(PasswordResetToken::from_hash(hash, expires_at)),
            _ => None,
        };

        Result::ok(AdminUser::restore(
            self.id,
            email,
            password_hash,
            reset_token,
            status,
        ))
    }
}
