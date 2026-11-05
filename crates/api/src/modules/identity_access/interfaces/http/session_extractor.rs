use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum_extra::extract::CookieJar;
use shared_kernel::Result;
use uuid::Uuid;

use super::error::unauthorized;
use crate::modules::identity_access::domain::ports::SessionRepository;
use crate::modules::identity_access::domain::value_objects::SessionToken;
use crate::modules::identity_access::infrastructure::persistence::session_repository_sqlx::SessionRepositorySqlx;
use crate::AppState;

pub struct AuthSession {
    pub admin_user_id: Uuid,
    pub token_hash: String,
}

pub struct AuthError;

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        unauthorized("não autenticado")
    }
}

impl FromRequestParts<AppState> for AuthSession {
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> std::result::Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let raw = match jar.get("rs_session") {
            Some(cookie) => cookie.value().to_string(),
            None => return std::result::Result::Err(AuthError),
        };

        let token_hash = SessionToken::hash_raw(&raw);
        let repository = SessionRepositorySqlx::new(state.db.clone());
        match repository.find_valid(&token_hash).await {
            Result::Ok(Some(admin_user_id)) => std::result::Result::Ok(Self {
                admin_user_id,
                token_hash,
            }),
            _ => std::result::Result::Err(AuthError),
        }
    }
}
