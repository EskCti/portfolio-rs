use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use api::{router, AppState};

fn lazy_state() -> AppState {
    let db = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://unused:unused@127.0.0.1:5432/unused")
        .expect("lazy pool");
    AppState { db }
}

#[tokio::test]
async fn health_returns_200_with_status_ok() {
    let app = router(lazy_state());

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn unknown_route_returns_404() {
    let app = router(lazy_state());

    let response = app
        .oneshot(
            Request::builder()
                .uri("/nao-existe")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
