use std::sync::Arc;

use async_trait::async_trait;
use chrono::Duration;
use shared_kernel::vo::Email;
use shared_kernel::Entity;
use shared_kernel::{Result, UseCase};

use super::dto::PasswordResetRequestInput;
use crate::modules::identity_access::domain::ports::{
    AdminUserRepository, MailerPort, PasswordResetTokenRepository,
};
use crate::modules::identity_access::domain::value_objects::PasswordResetToken;

pub struct RequestPasswordReset {
    users: Arc<dyn AdminUserRepository>,
    tokens: Arc<dyn PasswordResetTokenRepository>,
    mailer: Arc<dyn MailerPort>,
    app_base_url: String,
    ttl_minutes: i64,
}

impl RequestPasswordReset {
    pub fn new(
        users: Arc<dyn AdminUserRepository>,
        tokens: Arc<dyn PasswordResetTokenRepository>,
        mailer: Arc<dyn MailerPort>,
        app_base_url: String,
        ttl_minutes: i64,
    ) -> Self {
        Self {
            users,
            tokens,
            mailer,
            app_base_url,
            ttl_minutes,
        }
    }
}

#[async_trait]
impl UseCase<PasswordResetRequestInput, ()> for RequestPasswordReset {
    async fn execute(&self, input: PasswordResetRequestInput) -> Result<()> {
        let email = match Email::try_new(&input.email) {
            Result::Ok(email) => email,
            Result::Err(_) => return Result::ok(()),
        };

        let mut user = match self.users.find_by_email(&email).await {
            Result::Ok(Some(user)) => user,
            Result::Ok(None) => return Result::ok(()),
            Result::Err(errors) => {
                tracing::error!(
                    "falha ao buscar administrador: {}",
                    Result::<()>::fail(errors).errors_message()
                );
                return Result::ok(());
            }
        };

        if let Result::Err(errors) = self.tokens.invalidate_pending(*user.id()).await {
            tracing::error!(
                "falha ao invalidar tokens pendentes: {}",
                Result::<()>::fail(errors).errors_message()
            );
            return Result::ok(());
        }

        let token = match PasswordResetToken::generate(Duration::minutes(self.ttl_minutes)) {
            Result::Ok(token) => token,
            Result::Err(errors) => {
                tracing::error!(
                    "falha ao gerar token de recuperação: {}",
                    Result::<()>::fail(errors).errors_message()
                );
                return Result::ok(());
            }
        };
        let raw = token.raw().unwrap_or_default().to_string();

        let event = user.request_reset(token.clone());
        tracing::info!(?event, "domain event");

        if let Result::Err(errors) = self.users.attach_reset_token(*user.id(), &token).await {
            tracing::error!(
                "falha ao persistir token no administrador: {}",
                Result::<()>::fail(errors).errors_message()
            );
            return Result::ok(());
        }
        if let Result::Err(errors) = self.tokens.store(&token, *user.id()).await {
            tracing::error!(
                "falha ao persistir token de recuperação: {}",
                Result::<()>::fail(errors).errors_message()
            );
            return Result::ok(());
        }

        let link = format!(
            "{}/sistema/recuperar/{}",
            self.app_base_url.trim_end_matches('/'),
            raw
        );
        if let Result::Err(errors) = self.mailer.send_password_reset(user.email(), &link).await {
            tracing::error!(
                "falha ao enviar e-mail de recuperação: {}",
                Result::<()>::fail(errors).errors_message()
            );
        }

        Result::ok(())
    }
}
