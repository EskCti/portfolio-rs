use async_trait::async_trait;
use shared_kernel::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginSession {
    pub set_cookie: Option<String>,
}

#[async_trait]
pub trait AuthRepository: Send + Sync {
    async fn login(&self, email: &str, password: &str) -> Result<LoginSession>;
    async fn logout(&self, cookie: Option<&str>) -> Result<Option<String>>;
    async fn request_password_reset(&self, email: &str) -> Result<()>;
    async fn confirm_password_reset(&self, token: &str, new_password: &str) -> Result<()>;
    async fn change_password(
        &self,
        cookie: Option<&str>,
        current_password: &str,
        new_password: &str,
    ) -> Result<()>;
}
