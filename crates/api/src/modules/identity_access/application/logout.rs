use std::sync::Arc;

use async_trait::async_trait;
use shared_kernel::{Result, UseCase};

use crate::modules::identity_access::domain::ports::SessionRepository;

pub struct Logout {
    sessions: Arc<dyn SessionRepository>,
}

impl Logout {
    pub fn new(sessions: Arc<dyn SessionRepository>) -> Self {
        Self { sessions }
    }
}

#[async_trait]
impl UseCase<String, ()> for Logout {
    async fn execute(&self, token_hash: String) -> Result<()> {
        self.sessions.revoke(&token_hash).await
    }
}
