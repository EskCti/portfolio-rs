#![cfg(not(target_arch = "wasm32"))]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

async fn get(app: axum::Router, uri: &str) -> (StatusCode, String) {
    let response = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .expect("request");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn home_route_resolves() {
    let (app, _opts) = web_leptos::router();
    let (status, body) = get(app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("Portfólio EskCti"),
        "home SSR deve renderizar o título"
    );
}

#[tokio::test]
async fn sistema_login_route_resolves() {
    let (app, _opts) = web_leptos::router();
    let (status, body) = get(app, "/sistema").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("Entrar no sistema"),
        "login SSR deve renderizar o formulário"
    );
}

#[tokio::test]
async fn sistema_painel_route_uses_admin_shell() {
    let (app, _opts) = web_leptos::router();
    let (status, body) = get(app, "/sistema/painel").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("Application"),
        "painel deve renderizar o AdminShell"
    );
}
