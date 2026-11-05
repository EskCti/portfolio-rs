use async_trait::async_trait;
use shared_kernel::vo::Email;
use shared_kernel::Result;

#[async_trait]
pub trait MailerPort: Send + Sync {
    async fn send_password_reset(&self, to: &Email, reset_link: &str) -> Result<()>;
}
