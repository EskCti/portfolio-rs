use axum::routing::{get, post};
use axum::Router;

use super::handlers::{
    change_password, confirm_password_reset, login, logout, request_password_reset, verify_session,
};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route(
            "/api/auth/password-reset/request",
            post(request_password_reset),
        )
        .route(
            "/api/auth/password-reset/confirm",
            post(confirm_password_reset),
        )
        .route("/api/auth/change-password", post(change_password))
        .route("/api/auth/session/verify", get(verify_session))
}
