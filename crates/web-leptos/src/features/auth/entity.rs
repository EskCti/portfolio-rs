use shared_kernel::vo::Email;
use shared_kernel::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginVm {
    pub email: String,
    pub password: String,
}

impl LoginVm {
    pub fn try_new(email: impl Into<String>, password: impl Into<String>) -> Result<Self> {
        let email = email.into();
        let password = password.into();
        let email = match Email::try_new(&email) {
            Result::Ok(email) => email,
            Result::Err(errors) => return Result::Err(errors),
        };
        if password.is_empty() {
            return Result::err("senha não pode ser vazia");
        }
        Result::ok(Self {
            email: email.value().to_string(),
            password,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordResetRequestVm {
    pub email: String,
}

impl PasswordResetRequestVm {
    pub fn try_new(email: impl Into<String>) -> Result<Self> {
        let email = email.into();
        match Email::try_new(&email) {
            Result::Ok(email) => Result::ok(Self {
                email: email.value().to_string(),
            }),
            Result::Err(errors) => Result::Err(errors),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordResetConfirmVm {
    pub token: String,
    pub new_password: String,
    pub confirm_password: String,
}

impl PasswordResetConfirmVm {
    pub fn try_new(
        token: impl Into<String>,
        new_password: impl Into<String>,
        confirm_password: impl Into<String>,
    ) -> Result<Self> {
        let token = token.into();
        let new_password = new_password.into();
        let confirm_password = confirm_password.into();

        if token.trim().is_empty() {
            return Result::err("token é obrigatório");
        }
        if new_password.len() < 8 {
            return Result::err("nova senha deve ter no mínimo 8 caracteres");
        }
        if new_password != confirm_password {
            return Result::err("confirmação de senha não confere");
        }

        Result::ok(Self {
            token,
            new_password,
            confirm_password,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangePasswordVm {
    pub current_password: String,
    pub new_password: String,
    pub confirm_password: String,
}

impl ChangePasswordVm {
    pub fn try_new(
        current_password: impl Into<String>,
        new_password: impl Into<String>,
        confirm_password: impl Into<String>,
    ) -> Result<Self> {
        let current_password = current_password.into();
        let new_password = new_password.into();
        let confirm_password = confirm_password.into();

        if current_password.is_empty() {
            return Result::err("senha atual é obrigatória");
        }
        if new_password.len() < 8 {
            return Result::err("nova senha deve ter no mínimo 8 caracteres");
        }
        if new_password != confirm_password {
            return Result::err("confirmação de senha não confere");
        }

        Result::ok(Self {
            current_password,
            new_password,
            confirm_password,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_vm_normalizes_email() {
        let vm = LoginVm::try_new(" Admin@Example.com ", "senha").unwrap();
        assert_eq!(vm.email, "admin@example.com");
    }

    #[test]
    fn login_vm_rejects_invalid_email_and_empty_password() {
        assert!(LoginVm::try_new("invalido", "senha").is_err());
        assert!(LoginVm::try_new("admin@example.com", "").is_err());
    }

    #[test]
    fn reset_request_vm_validates_email() {
        assert!(PasswordResetRequestVm::try_new("admin@example.com").is_ok());
        assert!(PasswordResetRequestVm::try_new("invalido").is_err());
    }

    #[test]
    fn reset_confirm_vm_validates_fields() {
        assert!(PasswordResetConfirmVm::try_new("token", "12345678", "12345678").is_ok());
        assert!(PasswordResetConfirmVm::try_new("", "12345678", "12345678").is_err());
        assert!(PasswordResetConfirmVm::try_new("token", "curta", "curta").is_err());
        assert!(PasswordResetConfirmVm::try_new("token", "12345678", "87654321").is_err());
    }

    #[test]
    fn change_password_vm_validates_fields() {
        assert!(ChangePasswordVm::try_new("atual", "12345678", "12345678").is_ok());
        assert!(ChangePasswordVm::try_new("", "12345678", "12345678").is_err());
        assert!(ChangePasswordVm::try_new("atual", "curta", "curta").is_err());
        assert!(ChangePasswordVm::try_new("atual", "12345678", "87654321").is_err());
    }
}
