#![cfg(not(target_arch = "wasm32"))]

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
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
    assert!(
        body.contains("action=\"/auth/login\""),
        "login deve postar no handler SSR"
    );
}

#[tokio::test]
async fn sistema_painel_sem_sessao_redireciona() {
    let (app, _opts) = web_leptos::router();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/sistema/painel")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        response.headers().get(header::LOCATION).unwrap(),
        "/sistema/"
    );
}

#[tokio::test]
async fn sistema_recuperar_route_resolves() {
    let (app, _opts) = web_leptos::router();
    let (status, body) = get(app, "/sistema/recuperar/token-teste").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("Definir nova senha"),
        "página de reset deve renderizar o formulário"
    );
}
