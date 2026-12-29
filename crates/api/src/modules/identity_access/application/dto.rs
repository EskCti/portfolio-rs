use chrono::{DateTime, Utc};
use serde::Deserialize;
use shared_kernel::vo::Email;
use shared_kernel::{EntityId, Result};

#[derive(Debug, Clone, Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

impl LoginInput {
    pub fn validate(&self) -> Result<()> {
        if let Result::Err(errors) = Email::try_new(&self.email) {
            return Result::Err(errors);
        }
        if self.password.is_empty() {
            return Result::err("senha não pode ser vazia");
        }
        Result::ok(())
    }
}

#[derive(Debug, Clone)]
pub struct LoginOutput {
    pub admin_user_id: EntityId,
    pub session_token: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasswordResetRequestInput {
    pub email: String,
}

#[derive(Debug, Clone)]
pub struct SeedAdminInput {
    pub email: String,
    pub password: String,
}

impl SeedAdminInput {
    pub fn validate(&self) -> Result<()> {
        if let Result::Err(errors) = Email::try_new(&self.email) {
            return Result::Err(errors);
        }
        if self.password.trim().is_empty() {
            return Result::err("senha não pode ser vazia");
        }
        if self.password == "123" {
            return Result::err("senha padrão não é permitida");
        }
        if self.password.len() < 8 {
            return Result::err("senha deve ter no mínimo 8 caracteres");
        }
        Result::ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedAdminOutput {
    Created {
        admin_user_id: EntityId,
        email: String,
    },
    AlreadyExists {
        email: String,
    },
    ActiveAdminExists,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasswordResetConfirmInput {
    pub token: String,
    pub new_password: String,
}

impl PasswordResetConfirmInput {
    pub fn validate(&self) -> Result<()> {
        if self.token.trim().is_empty() {
            return Result::err("token é obrigatório");
        }
        if self.new_password.len() < 8 {
            return Result::err("nova senha deve ter no mínimo 8 caracteres");
        }
        Result::ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone)]
pub struct ChangePasswordInput {
    pub admin_user_id: EntityId,
    pub current_session_hash: String,
    pub current_password: String,
    pub new_password: String,
}

impl ChangePasswordInput {
    pub fn validate(&self) -> Result<()> {
        if self.current_password.is_empty() {
            return Result::err("senha atual é obrigatória");
        }
        if self.new_password.len() < 8 {
            return Result::err("nova senha deve ter no mínimo 8 caracteres");
        }
        Result::ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_validates_email_and_password() {
        let valid = LoginInput {
            email: "Admin@Example.com".into(),
            password: "senha".into(),
        };
        assert!(valid.validate().is_ok());

        let invalid_email = LoginInput {
            email: "invalido".into(),
            password: "senha".into(),
        };
        assert!(invalid_email.validate().is_err());

        let empty_password = LoginInput {
            email: "admin@example.com".into(),
            password: String::new(),
        };
        assert!(empty_password.validate().is_err());
    }

    #[test]
    fn reset_confirm_validates_token_and_password() {
        let valid = PasswordResetConfirmInput {
            token: "token".into(),
            new_password: "12345678".into(),
        };
        assert!(valid.validate().is_ok());

        let short = PasswordResetConfirmInput {
            token: "token".into(),
            new_password: "1234567".into(),
        };
        assert!(short.validate().is_err());

        let empty_token = PasswordResetConfirmInput {
            token: " ".into(),
            new_password: "12345678".into(),
        };
        assert!(empty_token.validate().is_err());
    }

    #[test]
    fn change_password_validates_fields() {
        let valid = ChangePasswordInput {
            admin_user_id: uuid::Uuid::new_v4(),
            current_session_hash: "hash".into(),
            current_password: "atual".into(),
            new_password: "12345678".into(),
        };
        assert!(valid.validate().is_ok());

        let short = ChangePasswordInput {
            new_password: "1234567".into(),
            ..valid.clone()
        };
        assert!(short.validate().is_err());
    }

    #[test]
    fn seed_admin_validates_email_and_password() {
        let valid = SeedAdminInput {
            email: "Admin@Example.com".into(),
            password: "senha-forte-123".into(),
        };
        assert!(valid.validate().is_ok());

        let invalid_email = SeedAdminInput {
            email: "invalido".into(),
            password: "senha-forte-123".into(),
        };
        assert!(invalid_email.validate().is_err());

        let default_password = SeedAdminInput {
            email: "admin@example.com".into(),
            password: "123".into(),
        };
        assert!(default_password.validate().is_err());

        let short = SeedAdminInput {
            email: "admin@example.com".into(),
            password: "curta".into(),
        };
        assert!(short.validate().is_err());

        let blank = SeedAdminInput {
            email: "admin@example.com".into(),
            password: "        ".into(),
        };
        assert!(blank.validate().is_err());
    }
}
