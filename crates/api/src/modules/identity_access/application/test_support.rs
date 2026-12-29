use std::sync::Mutex;

use async_trait::async_trait;
use shared_kernel::vo::Email;
use shared_kernel::Entity;
use shared_kernel::{EntityId, Result};

use crate::modules::identity_access::domain::entity::AdminUser;
use crate::modules::identity_access::domain::ports::{
    AdminUserRepository, MailerPort, PasswordResetTokenRepository, SessionRepository,
};
use crate::modules::identity_access::domain::value_objects::{
    PasswordHash, PasswordResetToken, SessionToken,
};

#[derive(Default)]
pub struct InMemoryAdminUserRepository {
    pub users: Mutex<Vec<AdminUser>>,
}

impl InMemoryAdminUserRepository {
    pub fn with_user(user: AdminUser) -> Self {
        Self {
            users: Mutex::new(vec![user]),
        }
    }
}

#[async_trait]
impl AdminUserRepository for InMemoryAdminUserRepository {
    async fn find_by_email(&self, email: &Email) -> Result<Option<AdminUser>> {
        let users = self.users.lock().unwrap();
        Result::ok(users.iter().find(|user| user.email() == email).cloned())
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<AdminUser>> {
        let users = self.users.lock().unwrap();
        Result::ok(users.iter().find(|user| *user.id() == id).cloned())
    }

    async fn find_active(&self) -> Result<Option<AdminUser>> {
        let users = self.users.lock().unwrap();
        Result::ok(users.iter().find(|user| user.is_active()).cloned())
    }

    async fn save(&self, user: &AdminUser) -> Result<()> {
        let mut users = self.users.lock().unwrap();
        users.retain(|existing| existing.id() != user.id());
        users.push(user.clone());
        Result::ok(())
    }

    async fn update_password(&self, id: EntityId, hash: &PasswordHash) -> Result<()> {
        let mut users = self.users.lock().unwrap();
        if let Some(user) = users.iter_mut().find(|user| *user.id() == id) {
            if user.reset_token().is_some() {
                let _ = user.confirm_reset(hash.clone());
            } else {
                user.change_password(hash.clone());
            }
        }
        Result::ok(())
    }

    async fn attach_reset_token(&self, id: EntityId, token: &PasswordResetToken) -> Result<()> {
        let mut users = self.users.lock().unwrap();
        if let Some(user) = users.iter_mut().find(|user| *user.id() == id) {
            user.request_reset(token.clone());
        }
        Result::ok(())
    }
}

pub struct FailingAdminUserRepository;

#[async_trait]
impl AdminUserRepository for FailingAdminUserRepository {
    async fn find_by_email(&self, _email: &Email) -> Result<Option<AdminUser>> {
        Result::err("db error")
    }

    async fn find_by_id(&self, _id: EntityId) -> Result<Option<AdminUser>> {
        Result::err("db error")
    }

    async fn find_active(&self) -> Result<Option<AdminUser>> {
        Result::err("db error")
    }

    async fn save(&self, _user: &AdminUser) -> Result<()> {
        Result::err("db error")
    }

    async fn update_password(&self, _id: EntityId, _hash: &PasswordHash) -> Result<()> {
        Result::err("db error")
    }

    async fn attach_reset_token(&self, _id: EntityId, _token: &PasswordResetToken) -> Result<()> {
        Result::err("db error")
    }
}

#[derive(Default)]
pub struct InMemorySessionRepository {
    pub sessions: Mutex<Vec<(String, EntityId, bool)>>,
}

#[async_trait]
impl SessionRepository for InMemorySessionRepository {
    async fn create(&self, token: &SessionToken, admin_user_id: EntityId) -> Result<()> {
        self.sessions
            .lock()
            .unwrap()
            .push((token.hash().to_string(), admin_user_id, false));
        Result::ok(())
    }

    async fn find_valid(&self, token_hash: &str) -> Result<Option<EntityId>> {
        let sessions = self.sessions.lock().unwrap();
        Result::ok(
            sessions
                .iter()
                .find(|(hash, _, revoked)| hash.as_str() == token_hash && !*revoked)
                .map(|(_, id, _)| *id),
        )
    }

    async fn revoke(&self, token_hash: &str) -> Result<()> {
        let mut sessions = self.sessions.lock().unwrap();
        for (hash, _, revoked) in sessions.iter_mut() {
            if hash.as_str() == token_hash {
                *revoked = true;
            }
        }
        Result::ok(())
    }

    async fn revoke_others(&self, admin_user_id: EntityId, keep_token_hash: &str) -> Result<()> {
        let mut sessions = self.sessions.lock().unwrap();
        for (hash, id, revoked) in sessions.iter_mut() {
            if *id == admin_user_id && hash.as_str() != keep_token_hash {
                *revoked = true;
            }
        }
        Result::ok(())
    }
}

pub struct FailingSessionRepository;

#[async_trait]
impl SessionRepository for FailingSessionRepository {
    async fn create(&self, _token: &SessionToken, _admin_user_id: EntityId) -> Result<()> {
        Result::err("db error")
    }

    async fn find_valid(&self, _token_hash: &str) -> Result<Option<EntityId>> {
        Result::err("db error")
    }

    async fn revoke(&self, _token_hash: &str) -> Result<()> {
        Result::err("db error")
    }

    async fn revoke_others(&self, _admin_user_id: EntityId, _keep_token_hash: &str) -> Result<()> {
        Result::err("db error")
    }
}

#[derive(Default)]
pub struct InMemoryPasswordResetTokenRepository {
    pub tokens: Mutex<Vec<(String, EntityId, bool)>>,
}

#[async_trait]
impl PasswordResetTokenRepository for InMemoryPasswordResetTokenRepository {
    async fn store(&self, token: &PasswordResetToken, admin_user_id: EntityId) -> Result<()> {
        self.tokens
            .lock()
            .unwrap()
            .push((token.hash().to_string(), admin_user_id, false));
        Result::ok(())
    }

    async fn consume(&self, token_hash: &str) -> Result<Option<EntityId>> {
        let mut tokens = self.tokens.lock().unwrap();
        for (hash, id, used) in tokens.iter_mut() {
            if hash.as_str() == token_hash && !*used {
                *used = true;
                return Result::ok(Some(*id));
            }
        }
        Result::ok(None)
    }

    async fn invalidate_pending(&self, admin_user_id: EntityId) -> Result<()> {
        let mut tokens = self.tokens.lock().unwrap();
        for (_, id, used) in tokens.iter_mut() {
            if *id == admin_user_id {
                *used = true;
            }
        }
        Result::ok(())
    }
}

pub struct FailingPasswordResetTokenRepository;

#[async_trait]
impl PasswordResetTokenRepository for FailingPasswordResetTokenRepository {
    async fn store(&self, _token: &PasswordResetToken, _admin_user_id: EntityId) -> Result<()> {
        Result::err("db error")
    }

    async fn consume(&self, _token_hash: &str) -> Result<Option<EntityId>> {
        Result::err("db error")
    }

    async fn invalidate_pending(&self, _admin_user_id: EntityId) -> Result<()> {
        Result::err("db error")
    }
}

#[derive(Default)]
pub struct RecordingMailer {
    pub sent: Mutex<Vec<(String, String)>>,
}

impl RecordingMailer {
    pub fn sent(&self) -> Vec<(String, String)> {
        self.sent.lock().unwrap().clone()
    }
}

#[async_trait]
impl MailerPort for RecordingMailer {
    async fn send_password_reset(&self, to: &Email, reset_link: &str) -> Result<()> {
        self.sent
            .lock()
            .unwrap()
            .push((to.value().to_string(), reset_link.to_string()));
        Result::ok(())
    }
}

pub struct FailingMailer;

#[async_trait]
impl MailerPort for FailingMailer {
    async fn send_password_reset(&self, _to: &Email, _reset_link: &str) -> Result<()> {
        Result::err("smtp error")
    }
}

pub struct FailingUpdateAdminUserRepository {
    pub user: AdminUser,
}

#[async_trait]
impl AdminUserRepository for FailingUpdateAdminUserRepository {
    async fn find_by_email(&self, email: &Email) -> Result<Option<AdminUser>> {
        if self.user.email() == email {
            Result::ok(Some(self.user.clone()))
        } else {
            Result::ok(None)
        }
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<AdminUser>> {
        if *self.user.id() == id {
            Result::ok(Some(self.user.clone()))
        } else {
            Result::ok(None)
        }
    }

    async fn find_active(&self) -> Result<Option<AdminUser>> {
        if self.user.is_active() {
            Result::ok(Some(self.user.clone()))
        } else {
            Result::ok(None)
        }
    }

    async fn save(&self, _user: &AdminUser) -> Result<()> {
        Result::ok(())
    }

    async fn update_password(&self, _id: EntityId, _hash: &PasswordHash) -> Result<()> {
        Result::err("db error")
    }

    async fn attach_reset_token(&self, _id: EntityId, _token: &PasswordResetToken) -> Result<()> {
        Result::ok(())
    }
}

pub struct FailingAttachAdminUserRepository {
    pub user: AdminUser,
}

#[async_trait]
impl AdminUserRepository for FailingAttachAdminUserRepository {
    async fn find_by_email(&self, email: &Email) -> Result<Option<AdminUser>> {
        if self.user.email() == email {
            Result::ok(Some(self.user.clone()))
        } else {
            Result::ok(None)
        }
    }

    async fn find_by_id(&self, id: EntityId) -> Result<Option<AdminUser>> {
        if *self.user.id() == id {
            Result::ok(Some(self.user.clone()))
        } else {
            Result::ok(None)
        }
    }

    async fn find_active(&self) -> Result<Option<AdminUser>> {
        if self.user.is_active() {
            Result::ok(Some(self.user.clone()))
        } else {
            Result::ok(None)
        }
    }

    async fn save(&self, _user: &AdminUser) -> Result<()> {
        Result::ok(())
    }

    async fn update_password(&self, _id: EntityId, _hash: &PasswordHash) -> Result<()> {
        Result::ok(())
    }

    async fn attach_reset_token(&self, _id: EntityId, _token: &PasswordResetToken) -> Result<()> {
        Result::err("db error")
    }
}

pub struct FailingActiveLookupAdminUserRepository;

#[async_trait]
impl AdminUserRepository for FailingActiveLookupAdminUserRepository {
    async fn find_by_email(&self, _email: &Email) -> Result<Option<AdminUser>> {
        Result::ok(None)
    }

    async fn find_by_id(&self, _id: EntityId) -> Result<Option<AdminUser>> {
        Result::ok(None)
    }

    async fn find_active(&self) -> Result<Option<AdminUser>> {
        Result::err("db error")
    }

    async fn save(&self, _user: &AdminUser) -> Result<()> {
        Result::ok(())
    }

    async fn update_password(&self, _id: EntityId, _hash: &PasswordHash) -> Result<()> {
        Result::ok(())
    }

    async fn attach_reset_token(&self, _id: EntityId, _token: &PasswordResetToken) -> Result<()> {
        Result::ok(())
    }
}

pub struct FailingSaveAdminUserRepository;

#[async_trait]
impl AdminUserRepository for FailingSaveAdminUserRepository {
    async fn find_by_email(&self, _email: &Email) -> Result<Option<AdminUser>> {
        Result::ok(None)
    }

    async fn find_by_id(&self, _id: EntityId) -> Result<Option<AdminUser>> {
        Result::ok(None)
    }

    async fn find_active(&self) -> Result<Option<AdminUser>> {
        Result::ok(None)
    }

    async fn save(&self, _user: &AdminUser) -> Result<()> {
        Result::err("db error")
    }

    async fn update_password(&self, _id: EntityId, _hash: &PasswordHash) -> Result<()> {
        Result::ok(())
    }

    async fn attach_reset_token(&self, _id: EntityId, _token: &PasswordResetToken) -> Result<()> {
        Result::ok(())
    }
}

pub struct StoreFailingPasswordResetTokenRepository;

#[async_trait]
impl PasswordResetTokenRepository for StoreFailingPasswordResetTokenRepository {
    async fn store(&self, _token: &PasswordResetToken, _admin_user_id: EntityId) -> Result<()> {
        Result::err("db error")
    }

    async fn consume(&self, _token_hash: &str) -> Result<Option<EntityId>> {
        Result::ok(None)
    }

    async fn invalidate_pending(&self, _admin_user_id: EntityId) -> Result<()> {
        Result::ok(())
    }
}
