use chrono::{DateTime, Utc};
use shared_kernel::vo::Email;
use shared_kernel::{Entity, EntityId, Result};

use super::events::AdminUserEvent;
use super::value_objects::{PasswordHash, PasswordResetToken};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdminUserStatus {
    Active,
    Inactive,
}

impl AdminUserStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "active" => Result::ok(Self::Active),
            "inactive" => Result::ok(Self::Inactive),
            _ => Result::err("status de administrador inválido"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminUser {
    id: EntityId,
    email: Email,
    password_hash: PasswordHash,
    reset_token: Option<PasswordResetToken>,
    status: AdminUserStatus,
}

impl Entity for AdminUser {
    fn id(&self) -> &EntityId {
        &self.id
    }
}

impl AdminUser {
    pub fn create(id: EntityId, email: Email, password_hash: PasswordHash) -> Result<Self> {
        Result::ok(Self {
            id,
            email,
            password_hash,
            reset_token: None,
            status: AdminUserStatus::Active,
        })
    }

    pub fn restore(
        id: EntityId,
        email: Email,
        password_hash: PasswordHash,
        reset_token: Option<PasswordResetToken>,
        status: AdminUserStatus,
    ) -> Self {
        Self {
            id,
            email,
            password_hash,
            reset_token,
            status,
        }
    }

    pub fn request_reset(&mut self, token: PasswordResetToken) -> AdminUserEvent {
        self.reset_token = Some(token);
        AdminUserEvent::PasswordResetRequested {
            admin_user_id: self.id,
        }
    }

    pub fn confirm_reset(&mut self, new_hash: PasswordHash) -> Result<AdminUserEvent> {
        if self.reset_token.is_none() {
            return Result::err("token de redefinição ausente");
        }
        self.password_hash = new_hash;
        self.reset_token = None;
        Result::ok(AdminUserEvent::PasswordResetCompleted {
            admin_user_id: self.id,
        })
    }

    pub fn change_password(&mut self, new_hash: PasswordHash) -> AdminUserEvent {
        self.password_hash = new_hash;
        AdminUserEvent::PasswordChanged {
            admin_user_id: self.id,
        }
    }

    pub fn upgrade_legacy_hash(&mut self, new_hash: PasswordHash) -> Result<bool> {
        if !self.password_hash.needs_rehash() {
            return Result::ok(false);
        }
        self.password_hash = new_hash;
        Result::ok(true)
    }

    pub fn verify_password(&self, plain: &str) -> bool {
        self.password_hash.verify(plain)
    }

    pub fn email(&self) -> &Email {
        &self.email
    }

    pub fn password_hash(&self) -> &PasswordHash {
        &self.password_hash
    }

    pub fn reset_token(&self) -> Option<&PasswordResetToken> {
        self.reset_token.as_ref()
    }

    pub fn reset_expires_at(&self) -> Option<DateTime<Utc>> {
        self.reset_token
            .as_ref()
            .map(PasswordResetToken::expires_at)
    }

    pub fn status(&self) -> AdminUserStatus {
        self.status
    }

    pub fn is_active(&self) -> bool {
        self.status == AdminUserStatus::Active
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use shared_kernel::Result;
    use uuid::Uuid;

    fn user() -> AdminUser {
        let email = Email::try_new("admin@example.com").unwrap();
        let hash = PasswordHash::hash_password("senha-forte-123").unwrap();
        AdminUser::create(Uuid::new_v4(), email, hash).unwrap()
    }

    #[test]
    fn creates_active_user() {
        let user = user();
        assert!(user.is_active());
        assert_eq!(user.email().value(), "admin@example.com");
        assert_eq!(user.status().as_str(), "active");
    }

    #[test]
    fn request_reset_stores_token_and_emits_event() {
        let mut user = user();
        let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
        let event = user.request_reset(token.clone());
        assert_eq!(user.reset_token(), Some(&token));
        assert_eq!(user.reset_expires_at(), Some(token.expires_at()));
        assert!(matches!(
            event,
            AdminUserEvent::PasswordResetRequested { .. }
        ));
    }

    #[test]
    fn confirm_reset_without_token_fails() {
        let mut user = user();
        let new_hash = PasswordHash::hash_password("nova-senha-123").unwrap();
        assert!(user.confirm_reset(new_hash).is_err());
    }

    #[test]
    fn confirm_reset_changes_password_and_clears_token() {
        let mut user = user();
        let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
        user.request_reset(token);
        let new_hash = PasswordHash::hash_password("nova-senha-123").unwrap();
        let event = user.confirm_reset(new_hash).unwrap();
        assert!(user.reset_token().is_none());
        assert!(user.verify_password("nova-senha-123"));
        assert!(matches!(
            event,
            AdminUserEvent::PasswordResetCompleted { .. }
        ));
    }

    #[test]
    fn change_password_emits_event() {
        let mut user = user();
        let new_hash = PasswordHash::hash_password("outra-senha-123").unwrap();
        let event = user.change_password(new_hash);
        assert!(user.verify_password("outra-senha-123"));
        assert!(matches!(event, AdminUserEvent::PasswordChanged { .. }));
    }

    #[test]
    fn upgrade_legacy_hash_only_when_needed() {
        let bcrypt_hash = bcrypt::hash("legada-123", 4).unwrap();
        let email = Email::try_new("admin@example.com").unwrap();
        let legacy = PasswordHash::from_legacy_bcrypt(bcrypt_hash).unwrap();
        let mut user = AdminUser::create(Uuid::new_v4(), email, legacy).unwrap();
        let argon = PasswordHash::hash_password("legada-123").unwrap();
        assert!(user.upgrade_legacy_hash(argon.clone()).unwrap());
        assert!(!user.password_hash().needs_rehash());
        assert!(!user.upgrade_legacy_hash(argon).unwrap());
    }

    #[test]
    fn restore_preserves_state() {
        let user = user();
        let restored = AdminUser::restore(
            *user.id(),
            user.email().clone(),
            user.password_hash().clone(),
            None,
            AdminUserStatus::Inactive,
        );
        assert!(!restored.is_active());
        assert_eq!(restored.email(), user.email());
    }

    #[test]
    fn status_from_str_validates() {
        assert!(matches!(
            AdminUserStatus::parse("active"),
            Result::Ok(AdminUserStatus::Active)
        ));
        assert!(AdminUserStatus::parse("other").is_err());
    }
}
