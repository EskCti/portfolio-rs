use async_trait::async_trait;
use reqwest::header::{COOKIE, SET_COOKIE};
use reqwest::{Client, Response};
use shared_kernel::{DomainError, Result};

use super::repository::{AuthRepository, LoginSession};
use crate::shared::config::api_base_url;

pub struct AuthHttpRepository {
    client: Client,
    base_url: String,
}

impl AuthHttpRepository {
    pub fn new() -> Self {
        Self::with_base_url(api_base_url())
    }

    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.into(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url.trim_end_matches('/'), path)
    }

    async fn errors(response: Response) -> Vec<DomainError> {
        match response.json::<serde_json::Value>().await {
            Ok(json) => {
                let errors: Vec<DomainError> = json
                    .get("errors")
                    .and_then(|value| value.as_array())
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|item| item.as_str())
                            .map(DomainError::new)
                            .collect()
                    })
                    .unwrap_or_default();
                if errors.is_empty() {
                    vec![DomainError::new("falha na autenticação")]
                } else {
                    errors
                }
            }
            Err(_) => vec![DomainError::new("falha na autenticação")],
        }
    }

    fn set_cookie(response: &Response) -> Option<String> {
        response
            .headers()
            .get(SET_COOKIE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string)
    }
}

impl Default for AuthHttpRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AuthRepository for AuthHttpRepository {
    async fn login(&self, email: &str, password: &str) -> Result<LoginSession> {
        let response = match self
            .client
            .post(self.url("/api/auth/login"))
            .json(&serde_json::json!({ "email": email, "password": password }))
            .send()
            .await
        {
            Ok(response) => response,
            Err(_) => return Result::err("serviço indisponível"),
        };

        if response.status().is_success() {
            return Result::ok(LoginSession {
                set_cookie: Self::set_cookie(&response),
            });
        }
        Result::Err(Self::errors(response).await)
    }

    async fn logout(&self, cookie: Option<&str>) -> Result<Option<String>> {
        let mut request = self.client.post(self.url("/api/auth/logout"));
        if let Some(cookie) = cookie {
            request = request.header(COOKIE, cookie);
        }

        let response = match request.send().await {
            Ok(response) => response,
            Err(_) => return Result::err("serviço indisponível"),
        };

        if response.status().is_success() {
            Result::ok(Self::set_cookie(&response))
        } else {
            Result::Err(Self::errors(response).await)
        }
    }

    async fn request_password_reset(&self, email: &str) -> Result<()> {
        let response = match self
            .client
            .post(self.url("/api/auth/password-reset/request"))
            .json(&serde_json::json!({ "email": email }))
            .send()
            .await
        {
            Ok(response) => response,
            Err(_) => return Result::err("serviço indisponível"),
        };

        if response.status().is_success() {
            Result::ok(())
        } else {
            Result::Err(Self::errors(response).await)
        }
    }

    async fn confirm_password_reset(&self, token: &str, new_password: &str) -> Result<()> {
        let response = match self
            .client
            .post(self.url("/api/auth/password-reset/confirm"))
            .json(&serde_json::json!({ "token": token, "new_password": new_password }))
            .send()
            .await
        {
            Ok(response) => response,
            Err(_) => return Result::err("serviço indisponível"),
        };

        if response.status().is_success() {
            Result::ok(())
        } else {
            Result::Err(Self::errors(response).await)
        }
    }

    async fn change_password(
        &self,
        cookie: Option<&str>,
        current_password: &str,
        new_password: &str,
    ) -> Result<()> {
        let mut request = self
            .client
            .post(self.url("/api/auth/change-password"))
            .json(&serde_json::json!({
                "current_password": current_password,
                "new_password": new_password
            }));
        if let Some(cookie) = cookie {
            request = request.header(COOKIE, cookie);
        }

        let response = match request.send().await {
            Ok(response) => response,
            Err(_) => return Result::err("serviço indisponível"),
        };

        if response.status().is_success() {
            Result::ok(())
        } else {
            Result::Err(Self::errors(response).await)
        }
    }
}

pub async fn verify_session_cookie(cookie: &str) -> bool {
    let secret = std::env::var("BRIDGE_SECRET").unwrap_or_default();
    let client = match Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .build()
    {
        Ok(client) => client,
        Err(_) => return false,
    };

    client
        .get(format!(
            "{}/api/auth/session/verify",
            api_base_url().trim_end_matches('/')
        ))
        .header("x-bridge-secret", secret)
        .header(COOKIE, format!("rs_session={cookie}"))
        .send()
        .await
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}
