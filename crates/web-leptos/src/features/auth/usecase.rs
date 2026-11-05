use std::sync::Arc;

use async_trait::async_trait;
use shared_kernel::{Result, UseCase};

use super::entity::{ChangePasswordVm, LoginVm, PasswordResetConfirmVm, PasswordResetRequestVm};
use super::repository::{AuthRepository, LoginSession};

pub struct LoginUseCase {
    repository: Arc<dyn AuthRepository>,
}

impl LoginUseCase {
    pub fn new(repository: Arc<dyn AuthRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl UseCase<LoginVm, LoginSession> for LoginUseCase {
    async fn execute(&self, input: LoginVm) -> Result<LoginSession> {
        self.repository.login(&input.email, &input.password).await
    }
}

pub struct LogoutUseCase {
    repository: Arc<dyn AuthRepository>,
}

impl LogoutUseCase {
    pub fn new(repository: Arc<dyn AuthRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl UseCase<Option<String>, Option<String>> for LogoutUseCase {
    async fn execute(&self, input: Option<String>) -> Result<Option<String>> {
        self.repository.logout(input.as_deref()).await
    }
}

pub struct RequestPasswordResetUseCase {
    repository: Arc<dyn AuthRepository>,
}

impl RequestPasswordResetUseCase {
    pub fn new(repository: Arc<dyn AuthRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl UseCase<PasswordResetRequestVm, ()> for RequestPasswordResetUseCase {
    async fn execute(&self, input: PasswordResetRequestVm) -> Result<()> {
        self.repository.request_password_reset(&input.email).await
    }
}

pub struct ConfirmPasswordResetUseCase {
    repository: Arc<dyn AuthRepository>,
}

impl ConfirmPasswordResetUseCase {
    pub fn new(repository: Arc<dyn AuthRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl UseCase<PasswordResetConfirmVm, ()> for ConfirmPasswordResetUseCase {
    async fn execute(&self, input: PasswordResetConfirmVm) -> Result<()> {
        self.repository
            .confirm_password_reset(&input.token, &input.new_password)
            .await
    }
}

#[derive(Debug, Clone)]
pub struct ChangePasswordInput {
    pub cookie: Option<String>,
    pub vm: ChangePasswordVm,
}

pub struct ChangePasswordUseCase {
    repository: Arc<dyn AuthRepository>,
}

impl ChangePasswordUseCase {
    pub fn new(repository: Arc<dyn AuthRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl UseCase<ChangePasswordInput, ()> for ChangePasswordUseCase {
    async fn execute(&self, input: ChangePasswordInput) -> Result<()> {
        self.repository
            .change_password(
                input.cookie.as_deref(),
                &input.vm.current_password,
                &input.vm.new_password,
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeAuthRepository {
        login: Result<LoginSession>,
        logout: Result<Option<String>>,
        reset: Result<()>,
        confirm: Result<()>,
        change: Result<()>,
    }

    impl FakeAuthRepository {
        fn new(login: Result<LoginSession>) -> Self {
            Self {
                login,
                logout: Result::ok(Some("rs_session=; Max-Age=0".into())),
                reset: Result::ok(()),
                confirm: Result::ok(()),
                change: Result::ok(()),
            }
        }
    }

    #[async_trait]
    impl AuthRepository for FakeAuthRepository {
        async fn login(&self, _email: &str, _password: &str) -> Result<LoginSession> {
            self.login.clone()
        }

        async fn logout(&self, _cookie: Option<&str>) -> Result<Option<String>> {
            self.logout.clone()
        }

        async fn request_password_reset(&self, _email: &str) -> Result<()> {
            self.reset.clone()
        }

        async fn confirm_password_reset(&self, _token: &str, _new_password: &str) -> Result<()> {
            self.confirm.clone()
        }

        async fn change_password(
            &self,
            _cookie: Option<&str>,
            _current_password: &str,
            _new_password: &str,
        ) -> Result<()> {
            self.change.clone()
        }
    }

    #[tokio::test]
    async fn login_use_case_returns_session() {
        let repository = Arc::new(FakeAuthRepository::new(Result::ok(LoginSession {
            set_cookie: Some("rs_session=abc".into()),
        })));
        let use_case = LoginUseCase::new(repository);
        let vm = LoginVm::try_new("admin@example.com", "senha").unwrap();
        let session = use_case.execute(vm).await.unwrap();
        assert_eq!(session.set_cookie.as_deref(), Some("rs_session=abc"));
    }

    #[tokio::test]
    async fn login_use_case_propagates_errors() {
        let repository = Arc::new(FakeAuthRepository::new(Result::err("Dados Incorretos")));
        let use_case = LoginUseCase::new(repository);
        let vm = LoginVm::try_new("admin@example.com", "senha").unwrap();
        assert!(use_case.execute(vm).await.is_err());
    }

    #[tokio::test]
    async fn logout_use_case_returns_clear_cookie() {
        let repository = Arc::new(FakeAuthRepository::new(Result::ok(LoginSession {
            set_cookie: None,
        })));
        let use_case = LogoutUseCase::new(repository);
        let cookie = use_case
            .execute(Some("rs_session=abc".into()))
            .await
            .unwrap();
        assert!(cookie.is_some());
    }

    #[tokio::test]
    async fn reset_use_cases_delegate() {
        let repository = Arc::new(FakeAuthRepository::new(Result::ok(LoginSession {
            set_cookie: None,
        })));
        let request = RequestPasswordResetUseCase::new(repository.clone());
        let vm = PasswordResetRequestVm::try_new("admin@example.com").unwrap();
        assert!(request.execute(vm).await.is_ok());

        let confirm = ConfirmPasswordResetUseCase::new(repository);
        let vm = PasswordResetConfirmVm::try_new("token", "12345678", "12345678").unwrap();
        assert!(confirm.execute(vm).await.is_ok());
    }

    #[tokio::test]
    async fn change_password_use_case_delegates() {
        let repository = Arc::new(FakeAuthRepository::new(Result::ok(LoginSession {
            set_cookie: None,
        })));
        let use_case = ChangePasswordUseCase::new(repository);
        let vm = ChangePasswordVm::try_new("atual", "12345678", "12345678").unwrap();
        let input = ChangePasswordInput {
            cookie: Some("rs_session=abc".into()),
            vm,
        };
        assert!(use_case.execute(input).await.is_ok());
    }
}
