use std::sync::Arc;

use axum::extract::State;
use axum::http::header::{HeaderValue, SET_COOKIE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use axum_extra::extract::cookie::{Cookie, SameSite};
use axum_extra::extract::CookieJar;
use cookie::time::Duration as CookieDuration;
use shared_kernel::{Result, UseCase};
use subtle::ConstantTimeEq;

use super::error::{domain_errors, unauthorized};
use super::session_extractor::AuthSession;
use crate::modules::identity_access::application::authenticate_admin::AuthenticateAdmin;
use crate::modules::identity_access::application::change_password::ChangePassword;
use crate::modules::identity_access::application::confirm_password_reset::ConfirmPasswordReset;
use crate::modules::identity_access::application::dto::{
    ChangePasswordInput, ChangePasswordRequest, LoginInput, PasswordResetConfirmInput,
    PasswordResetRequestInput,
};
use crate::modules::identity_access::application::logout::Logout;
use crate::modules::identity_access::application::request_password_reset::RequestPasswordReset;
use crate::modules::identity_access::domain::ports::{AdminUserRepository, SessionRepository};
use crate::modules::identity_access::domain::value_objects::SessionToken;
use crate::modules::identity_access::infrastructure::persistence::admin_user_repository_sqlx::AdminUserRepositorySqlx;
use crate::modules::identity_access::infrastructure::persistence::password_reset_token_repository_sqlx::PasswordResetTokenRepositorySqlx;
use crate::modules::identity_access::infrastructure::persistence::session_repository_sqlx::SessionRepositorySqlx;
use crate::AppState;

fn session_cookie(value: String, state: &AppState) -> Cookie<'static> {
    Cookie::build(("rs_session", value))
        .http_only(true)
        .secure(state.cookie_secure)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(CookieDuration::hours(state.session_ttl_hours))
        .build()
}

fn append_cookie(response: &mut Response, cookie: Cookie<'static>) {
    if let Ok(value) = HeaderValue::from_str(&cookie.to_string()) {
        response.headers_mut().append(SET_COOKIE, value);
    }
}

pub async fn login(State(state): State<AppState>, Json(input): Json<LoginInput>) -> Response {
    let users = Arc::new(AdminUserRepositorySqlx::new(state.db.clone()));
    let sessions = Arc::new(SessionRepositorySqlx::new(state.db.clone()));
    let use_case = AuthenticateAdmin::new(users, sessions, state.session_ttl_hours);

    match use_case.execute(input).await {
        Result::Ok(output) => {
            let cookie = session_cookie(output.session_token, &state);
            let mut response =
                Json(serde_json::json!({ "expires_at": output.expires_at })).into_response();
            append_cookie(&mut response, cookie);
            response
        }
        Result::Err(errors) => domain_errors(&errors),
    }
}

pub async fn logout(State(state): State<AppState>, session: AuthSession) -> Response {
    let use_case = Logout::new(Arc::new(SessionRepositorySqlx::new(state.db.clone())));
    let _ = use_case.execute(session.token_hash).await;

    let mut response = StatusCode::NO_CONTENT.into_response();
    let cookie = Cookie::build(("rs_session", ""))
        .http_only(true)
        .secure(state.cookie_secure)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(CookieDuration::ZERO)
        .build();
    append_cookie(&mut response, cookie);
    response
}

pub async fn change_password(
    State(state): State<AppState>,
    session: AuthSession,
    Json(request): Json<ChangePasswordRequest>,
) -> Response {
    let users = Arc::new(AdminUserRepositorySqlx::new(state.db.clone()));
    let sessions = Arc::new(SessionRepositorySqlx::new(state.db.clone()));
    let use_case = ChangePassword::new(users, sessions);
    let input = ChangePasswordInput {
        admin_user_id: session.admin_user_id,
        current_session_hash: session.token_hash,
        current_password: request.current_password,
        new_password: request.new_password,
    };

    match use_case.execute(input).await {
        Result::Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Result::Err(errors) => domain_errors(&errors),
    }
}

pub async fn request_password_reset(
    State(state): State<AppState>,
    Json(input): Json<PasswordResetRequestInput>,
) -> Response {
    let users = Arc::new(AdminUserRepositorySqlx::new(state.db.clone()));
    let tokens = Arc::new(PasswordResetTokenRepositorySqlx::new(state.db.clone()));
    let use_case = RequestPasswordReset::new(
        users,
        tokens,
        state.mailer.clone(),
        state.app_base_url.clone(),
        30,
    );

    let _ = use_case.execute(input).await;
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "message": "Se o e-mail existir, você receberá instruções"
        })),
    )
        .into_response()
}

pub async fn confirm_password_reset(
    State(state): State<AppState>,
    Json(input): Json<PasswordResetConfirmInput>,
) -> Response {
    let users = Arc::new(AdminUserRepositorySqlx::new(state.db.clone()));
    let tokens = Arc::new(PasswordResetTokenRepositorySqlx::new(state.db.clone()));
    let use_case = ConfirmPasswordReset::new(users, tokens);

    match use_case.execute(input).await {
        Result::Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Result::Err(errors) => domain_errors(&errors),
    }
}

pub async fn verify_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Response {
    let provided = headers
        .get("x-bridge-secret")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");

    if state.bridge_secret.is_empty()
        || !bool::from(provided.as_bytes().ct_eq(state.bridge_secret.as_bytes()))
    {
        return unauthorized("segredo inválido");
    }

    let raw = match jar.get("rs_session") {
        Some(cookie) => cookie.value().to_string(),
        None => return unauthorized("não autenticado"),
    };

    let token_hash = SessionToken::hash_raw(&raw);
    let sessions = SessionRepositorySqlx::new(state.db.clone());
    let admin_user_id = match sessions.find_valid(&token_hash).await {
        Result::Ok(Some(admin_user_id)) => admin_user_id,
        _ => return unauthorized("não autenticado"),
    };

    let users = AdminUserRepositorySqlx::new(state.db.clone());
    match users.find_by_id(admin_user_id).await {
        Result::Ok(Some(user)) => (
            StatusCode::OK,
            Json(serde_json::json!({ "email": user.email().value() })),
        )
            .into_response(),
        _ => unauthorized("não autenticado"),
    }
}
