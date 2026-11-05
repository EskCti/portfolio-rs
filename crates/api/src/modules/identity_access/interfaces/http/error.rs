use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use shared_kernel::DomainError;

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub errors: Vec<String>,
}

pub fn domain_errors(errors: &[DomainError]) -> Response {
    let body = ErrorBody {
        errors: errors.iter().map(|error| error.0.clone()).collect(),
    };
    (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
}

pub fn unauthorized(message: &str) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(ErrorBody {
            errors: vec![message.to_string()],
        }),
    )
        .into_response()
}
