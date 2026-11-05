use std::sync::Arc;

use axum::extract::{Form, Request};
use axum::http::{header, HeaderMap, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use serde::Deserialize;
use shared_kernel::{Result, UseCase};
use urlencoding::encode;

use super::entity::{ChangePasswordVm, LoginVm, PasswordResetConfirmVm, PasswordResetRequestVm};
use super::http_repository::{verify_session_cookie, AuthHttpRepository};
use super::usecase::{
    ChangePasswordInput, ChangePasswordUseCase, ConfirmPasswordResetUseCase, LoginUseCase,
    LogoutUseCase, RequestPasswordResetUseCase,
};

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct ResetRequestForm {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct ResetConfirmForm {
    pub token: String,
    pub new_password: String,
    pub confirm_password: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordForm {
    pub current_password: String,
    pub new_password: String,
    pub confirm_password: String,
}

fn redirect(path: &str) -> Response {
    Redirect::to(path).into_response()
}

fn redirect_with_cookie(path: &str, set_cookie: Option<String>) -> Response {
    let mut response = Redirect::to(path).into_response();
    if let Some(cookie) = set_cookie {
        if let Ok(value) = HeaderValue::from_str(&cookie) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    response
}

fn redirect_error(path: &str, message: &str) -> Response {
    Redirect::to(&format!("{path}?error={}", encode(message))).into_response()
}

pub async fn login(Form(form): Form<LoginForm>) -> Response {
    let vm = match LoginVm::try_new(form.email, form.password) {
        Result::Ok(vm) => vm,
        Result::Err(errors) => {
            return redirect_error("/sistema/", &Result::<()>::fail(errors).errors_message())
        }
    };

    let use_case = LoginUseCase::new(Arc::new(AuthHttpRepository::new()));
    match use_case.execute(vm).await {
        Result::Ok(session) => redirect_with_cookie("/sistema/painel", session.set_cookie),
        Result::Err(errors) => {
            redirect_error("/sistema/", &Result::<()>::fail(errors).errors_message())
        }
    }
}

pub async fn logout(headers: HeaderMap) -> Response {
    let cookie = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let use_case = LogoutUseCase::new(Arc::new(AuthHttpRepository::new()));

    match use_case.execute(cookie).await {
        Result::Ok(clear_cookie) => redirect_with_cookie("/sistema/", clear_cookie),
        Result::Err(errors) => {
            redirect_error("/sistema/", &Result::<()>::fail(errors).errors_message())
        }
    }
}

pub async fn request_password_reset(Form(form): Form<ResetRequestForm>) -> Response {
    let vm = match PasswordResetRequestVm::try_new(form.email) {
        Result::Ok(vm) => vm,
        Result::Err(errors) => {
            return redirect_error("/sistema/", &Result::<()>::fail(errors).errors_message())
        }
    };

    let use_case = RequestPasswordResetUseCase::new(Arc::new(AuthHttpRepository::new()));
    let _ = use_case.execute(vm).await;
    redirect("/sistema/?reset=generic")
}

pub async fn confirm_password_reset(Form(form): Form<ResetConfirmForm>) -> Response {
    let token = form.token.clone();
    let vm =
        match PasswordResetConfirmVm::try_new(form.token, form.new_password, form.confirm_password)
        {
            Result::Ok(vm) => vm,
            Result::Err(errors) => {
                return redirect_error(
                    &format!("/sistema/recuperar/{token}"),
                    &Result::<()>::fail(errors).errors_message(),
                )
            }
        };

    let use_case = ConfirmPasswordResetUseCase::new(Arc::new(AuthHttpRepository::new()));
    match use_case.execute(vm).await {
        Result::Ok(()) => redirect("/sistema/?reset=success"),
        Result::Err(errors) => redirect_error(
            &format!("/sistema/recuperar/{token}"),
            &Result::<()>::fail(errors).errors_message(),
        ),
    }
}

pub async fn change_password(headers: HeaderMap, Form(form): Form<ChangePasswordForm>) -> Response {
    let cookie = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let vm = match ChangePasswordVm::try_new(
        form.current_password,
        form.new_password,
        form.confirm_password,
    ) {
        Result::Ok(vm) => vm,
        Result::Err(errors) => {
            return redirect_error(
                "/sistema/painel/security",
                &Result::<()>::fail(errors).errors_message(),
            )
        }
    };

    let use_case = ChangePasswordUseCase::new(Arc::new(AuthHttpRepository::new()));
    match use_case.execute(ChangePasswordInput { cookie, vm }).await {
        Result::Ok(()) => redirect("/sistema/painel/security?success=1"),
        Result::Err(errors) => redirect_error(
            "/sistema/painel/security",
            &Result::<()>::fail(errors).errors_message(),
        ),
    }
}

pub async fn guard(request: Request, next: Next) -> Response {
    if request.uri().path().starts_with("/sistema/painel") {
        let valid = match cookie_value(request.headers(), "rs_session") {
            Some(cookie) => verify_session_cookie(&cookie).await,
            None => false,
        };
        if !valid {
            return Redirect::to("/sistema/").into_response();
        }
    }

    next.run(request).await
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|pair| {
            let mut parts = pair.trim().splitn(2, '=');
            let key = parts.next()?;
            if key == name {
                parts.next().map(str::to_string)
            } else {
                None
            }
        })
}
