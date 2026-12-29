use std::sync::Arc;

use api::modules::identity_access::application::dto::{SeedAdminInput, SeedAdminOutput};
use api::modules::identity_access::application::seed_admin::SeedAdmin;
use api::modules::identity_access::domain::entity::AdminUser;
use api::modules::identity_access::domain::ports::{
    AdminUserRepository, PasswordResetTokenRepository, SessionRepository,
};
use api::modules::identity_access::domain::value_objects::{
    PasswordHash, PasswordResetToken, SessionToken,
};
use api::modules::identity_access::infrastructure::mailer::FakeMailer;
use api::modules::identity_access::infrastructure::persistence::admin_user_repository_sqlx::AdminUserRepositorySqlx;
use api::modules::identity_access::infrastructure::persistence::password_reset_token_repository_sqlx::PasswordResetTokenRepositorySqlx;
use api::modules::identity_access::infrastructure::persistence::session_repository_sqlx::SessionRepositorySqlx;
use api::{router, AppState};
use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use chrono::{Duration, Utc};
use shared_kernel::{vo::Email, Entity, UseCase};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

fn lazy_state() -> AppState {
    let db = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://unused:unused@127.0.0.1:5432/unused")
        .expect("lazy pool");
    AppState {
        db,
        mailer: Arc::new(FakeMailer::default()),
        session_ttl_hours: 8,
        cookie_secure: false,
        bridge_secret: "test-secret".into(),
        app_base_url: "http://localhost:3000".into(),
    }
}

fn test_state(pool: PgPool, mailer: Arc<FakeMailer>) -> AppState {
    AppState {
        db: pool,
        mailer,
        session_ttl_hours: 8,
        cookie_secure: false,
        bridge_secret: "test-secret".into(),
        app_base_url: "http://localhost:3000".into(),
    }
}

async fn create_admin(pool: &PgPool, email: &str, password: &str) -> AdminUser {
    let email = Email::try_new(email).unwrap();
    let hash = PasswordHash::hash_password(password).unwrap();
    let user = AdminUser::create(Uuid::new_v4(), email, hash).unwrap();
    AdminUserRepositorySqlx::new(pool.clone())
        .save(&user)
        .await
        .unwrap();
    user
}

async fn admin(pool: &PgPool, password: &str) -> AdminUser {
    create_admin(pool, "admin@example.com", password).await
}

async fn seed_admin(pool: &PgPool, email: &str, password: &str) -> SeedAdminOutput {
    let users = Arc::new(AdminUserRepositorySqlx::new(pool.clone()));
    let use_case = SeedAdmin::new(users);
    use_case
        .execute(SeedAdminInput {
            email: email.into(),
            password: password.into(),
        })
        .await
        .unwrap()
}

fn login_body(password: &str) -> String {
    serde_json::json!({
        "email": "admin@example.com",
        "password": password
    })
    .to_string()
}

fn request(
    method: &str,
    uri: &str,
    body: Option<String>,
    cookie: Option<&str>,
    bridge_secret: Option<&str>,
) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(body) = &body {
        builder = builder
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::CONTENT_LENGTH, body.len());
    }
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    if let Some(bridge_secret) = bridge_secret {
        builder = builder.header("x-bridge-secret", bridge_secret);
    }
    builder
        .body(body.map(Body::from).unwrap_or_else(Body::empty))
        .unwrap()
}

async fn body_json(response: axum::response::Response) -> serde_json::Value {
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null)
}

fn session_cookie(response: &axum::response::Response) -> String {
    response
        .headers()
        .get(header::SET_COOKIE)
        .expect("set-cookie")
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string()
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
    let json = body_json(response).await;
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

#[sqlx::test(migrations = "../../migrations")]
async fn login_sets_session_cookie_and_verify_works(pool: PgPool) {
    let mailer = Arc::new(FakeMailer::default());
    let app = router(test_state(pool.clone(), mailer));
    admin(&pool, "senha-forte-123").await;

    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/login",
            Some(login_body("senha-forte-123")),
            None,
            None,
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let cookie = session_cookie(&response);

    let response = app
        .clone()
        .oneshot(request(
            "GET",
            "/api/auth/session/verify",
            None,
            Some(&cookie),
            Some("test-secret"),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let json = body_json(response).await;
    assert_eq!(json["email"], "admin@example.com");

    let response = app
        .clone()
        .oneshot(request(
            "GET",
            "/api/auth/session/verify",
            None,
            Some(&cookie),
            Some("errado"),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let response = app
        .oneshot(request(
            "GET",
            "/api/auth/session/verify",
            None,
            Some(&cookie),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn login_rejects_wrong_password(pool: PgPool) {
    let app = router(test_state(pool.clone(), Arc::new(FakeMailer::default())));
    admin(&pool, "senha-forte-123").await;

    let response = app
        .oneshot(request(
            "POST",
            "/api/auth/login",
            Some(login_body("errada")),
            None,
            None,
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(response.headers().get(header::SET_COOKIE).is_none());
    let json = body_json(response).await;
    assert_eq!(json["errors"][0], "Dados Incorretos");
}

#[sqlx::test(migrations = "../../migrations")]
async fn logout_revokes_session(pool: PgPool) {
    let app = router(test_state(pool.clone(), Arc::new(FakeMailer::default())));
    admin(&pool, "senha-forte-123").await;

    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/login",
            Some(login_body("senha-forte-123")),
            None,
            None,
        ))
        .await
        .unwrap();
    let cookie = session_cookie(&response);

    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/logout",
            None,
            Some(&cookie),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .oneshot(request(
            "GET",
            "/api/auth/session/verify",
            None,
            Some(&cookie),
            Some("test-secret"),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn change_password_flow(pool: PgPool) {
    let app = router(test_state(pool.clone(), Arc::new(FakeMailer::default())));
    admin(&pool, "senha-forte-123").await;

    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/login",
            Some(login_body("senha-forte-123")),
            None,
            None,
        ))
        .await
        .unwrap();
    let cookie = session_cookie(&response);

    let body = serde_json::json!({
        "current_password": "senha-forte-123",
        "new_password": "nova-senha-123"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/change-password",
            Some(body),
            Some(&cookie),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/login",
            Some(login_body("nova-senha-123")),
            None,
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let response = app
        .oneshot(request(
            "POST",
            "/api/auth/login",
            Some(login_body("senha-forte-123")),
            None,
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "../../migrations")]
async fn password_reset_flow(pool: PgPool) {
    let mailer = Arc::new(FakeMailer::default());
    let app = router(test_state(pool.clone(), mailer.clone()));
    admin(&pool, "senha-forte-123").await;

    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/password-reset/request",
            Some(serde_json::json!({ "email": "admin@example.com" }).to_string()),
            None,
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let sent = mailer.sent();
    assert_eq!(sent.len(), 1);
    let token = sent[0]
        .1
        .rsplit('/')
        .next()
        .expect("token no link")
        .to_string();

    let body = serde_json::json!({
        "token": token,
        "new_password": "nova-senha-123"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/password-reset/confirm",
            Some(body.clone()),
            None,
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/auth/password-reset/confirm",
            Some(body),
            None,
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let response = app
        .oneshot(request(
            "POST",
            "/api/auth/login",
            Some(login_body("nova-senha-123")),
            None,
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn password_reset_unknown_email_is_generic(pool: PgPool) {
    let mailer = Arc::new(FakeMailer::default());
    let app = router(test_state(pool, mailer.clone()));

    let response = app
        .oneshot(request(
            "POST",
            "/api/auth/password-reset/request",
            Some(serde_json::json!({ "email": "ninguem@example.com" }).to_string()),
            None,
            None,
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert!(mailer.sent().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_user_repository_roundtrip(pool: PgPool) {
    let repository = AdminUserRepositorySqlx::new(pool.clone());
    let user = admin(&pool, "senha-forte-123").await;

    let found = repository
        .find_by_email(user.email())
        .await
        .unwrap()
        .expect("admin por e-mail");
    assert_eq!(*found.id(), *user.id());

    let found = repository
        .find_by_id(*user.id())
        .await
        .unwrap()
        .expect("admin por id");
    assert_eq!(found.email(), user.email());

    let found = repository
        .find_active()
        .await
        .unwrap()
        .expect("admin ativo");
    assert_eq!(*found.id(), *user.id());

    let new_hash = PasswordHash::hash_password("outra-senha-123").unwrap();
    repository
        .update_password(*user.id(), &new_hash)
        .await
        .unwrap();
    let found = repository
        .find_by_id(*user.id())
        .await
        .unwrap()
        .expect("admin");
    assert!(found.verify_password("outra-senha-123"));

    let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
    repository
        .attach_reset_token(*user.id(), &token)
        .await
        .unwrap();
    let found = repository
        .find_by_id(*user.id())
        .await
        .unwrap()
        .expect("admin");
    assert!(found.reset_token().is_some());

    repository
        .update_password(*user.id(), &new_hash)
        .await
        .unwrap();
    let found = repository
        .find_by_id(*user.id())
        .await
        .unwrap()
        .expect("admin");
    assert!(found.reset_token().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_user_single_active(pool: PgPool) {
    let repository = AdminUserRepositorySqlx::new(pool.clone());
    admin(&pool, "senha-forte-123").await;

    let other_email = Email::try_new("other@example.com").unwrap();
    let other_hash = PasswordHash::hash_password("outra-senha-123").unwrap();
    let other = AdminUser::create(Uuid::new_v4(), other_email, other_hash).unwrap();

    let result = repository.save(&other).await;
    assert!(result.is_err());
    assert_eq!(result.errors_message(), "já existe administrador ativo");
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_user_save_maps_unique_email_conflict(pool: PgPool) {
    let repository = AdminUserRepositorySqlx::new(pool.clone());
    let existing = admin(&pool, "senha-forte-123").await;
    sqlx::query("UPDATE identity_access.admin_user SET status = 'inactive' WHERE id = $1")
        .bind(*existing.id())
        .execute(&pool)
        .await
        .unwrap();

    let duplicate = AdminUser::create(
        Uuid::new_v4(),
        Email::try_new("admin@example.com").unwrap(),
        PasswordHash::hash_password("outra-senha-123").unwrap(),
    )
    .unwrap();

    let result = repository.save(&duplicate).await;
    assert!(result.is_err());
    assert_eq!(result.errors_message(), "e-mail já cadastrado");
}

#[sqlx::test(migrations = "../../migrations")]
async fn seed_admin_creates_admin_and_login_works(pool: PgPool) {
    let app = router(test_state(pool.clone(), Arc::new(FakeMailer::default())));
    let output = seed_admin(&pool, "Admin@Example.com", "senha-forte-123").await;

    let repository = AdminUserRepositorySqlx::new(pool.clone());
    let email = Email::try_new("admin@example.com").unwrap();
    let stored = repository
        .find_by_email(&email)
        .await
        .unwrap()
        .expect("admin");
    match output {
        SeedAdminOutput::Created {
            admin_user_id,
            email,
        } => {
            assert_eq!(admin_user_id, *stored.id());
            assert_eq!(email, "admin@example.com");
        }
        other => panic!("esperado Created, obtido {other:?}"),
    }
    assert!(stored.is_active());
    assert!(stored.password_hash().value().starts_with("$argon2id$"));
    assert!(stored.verify_password("senha-forte-123"));

    let raw_hash: String =
        sqlx::query_scalar("SELECT password_hash FROM identity_access.admin_user WHERE email = $1")
            .bind("admin@example.com")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(raw_hash.starts_with("$argon2id$"));
    assert_ne!(raw_hash, "senha-forte-123");
    assert!(!raw_hash.contains("senha-forte-123"));

    let response = app
        .oneshot(request(
            "POST",
            "/api/auth/login",
            Some(login_body("senha-forte-123")),
            None,
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn seed_admin_is_idempotent_and_respects_single_active(pool: PgPool) {
    let repository = AdminUserRepositorySqlx::new(pool.clone());
    assert!(repository.find_active().await.unwrap().is_none());

    let first = seed_admin(&pool, "admin@example.com", "senha-forte-123").await;
    assert!(matches!(first, SeedAdminOutput::Created { .. }));
    let active = repository
        .find_active()
        .await
        .unwrap()
        .expect("admin ativo");
    assert_eq!(active.email().value(), "admin@example.com");

    let second = seed_admin(&pool, "ADMIN@example.com", "outra-senha-123").await;
    assert_eq!(
        second,
        SeedAdminOutput::AlreadyExists {
            email: "admin@example.com".into()
        }
    );
    let stored = repository
        .find_by_email(&Email::try_new("admin@example.com").unwrap())
        .await
        .unwrap()
        .expect("admin");
    assert!(stored.verify_password("senha-forte-123"));
    assert!(!stored.verify_password("outra-senha-123"));

    let other = seed_admin(&pool, "other@example.com", "outra-senha-123").await;
    assert_eq!(other, SeedAdminOutput::ActiveAdminExists);

    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM identity_access.admin_user")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(total, 1);
    let active_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM identity_access.admin_user WHERE status = 'active'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_count, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn admin_user_legacy_bcrypt_row_maps(pool: PgPool) {
    let repository = AdminUserRepositorySqlx::new(pool.clone());
    let email = Email::try_new("legacy@example.com").unwrap();
    let hash = PasswordHash::from_legacy_bcrypt(bcrypt::hash("senha-legada", 4).unwrap()).unwrap();
    let user = AdminUser::create(Uuid::new_v4(), email, hash).unwrap();
    repository.save(&user).await.unwrap();

    let found = repository
        .find_by_id(*user.id())
        .await
        .unwrap()
        .expect("admin");
    assert!(found.password_hash().is_legacy_bcrypt());
}

#[sqlx::test(migrations = "../../migrations")]
async fn session_repository_lifecycle(pool: PgPool) {
    let repository = SessionRepositorySqlx::new(pool.clone());
    let user = admin(&pool, "senha-forte-123").await;

    let token = SessionToken::generate(Duration::hours(8)).unwrap();
    repository.create(&token, *user.id()).await.unwrap();
    assert_eq!(
        repository.find_valid(token.hash()).await.unwrap(),
        Some(*user.id())
    );

    repository.revoke(token.hash()).await.unwrap();
    assert!(repository.find_valid(token.hash()).await.unwrap().is_none());

    let current = SessionToken::generate(Duration::hours(8)).unwrap();
    let other = SessionToken::generate(Duration::hours(8)).unwrap();
    repository.create(&current, *user.id()).await.unwrap();
    repository.create(&other, *user.id()).await.unwrap();
    repository
        .revoke_others(*user.id(), current.hash())
        .await
        .unwrap();
    assert!(repository
        .find_valid(current.hash())
        .await
        .unwrap()
        .is_some());
    assert!(repository.find_valid(other.hash()).await.unwrap().is_none());

    let expired = SessionToken::from_hash("expired", Utc::now() - Duration::seconds(1));
    repository.create(&expired, *user.id()).await.unwrap();
    assert!(repository
        .find_valid(expired.hash())
        .await
        .unwrap()
        .is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn password_reset_token_lifecycle(pool: PgPool) {
    let repository = PasswordResetTokenRepositorySqlx::new(pool.clone());
    let user = admin(&pool, "senha-forte-123").await;

    let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
    repository.store(&token, *user.id()).await.unwrap();
    assert_eq!(
        repository.consume(token.hash()).await.unwrap(),
        Some(*user.id())
    );
    assert!(repository.consume(token.hash()).await.unwrap().is_none());

    let first = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
    let second = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
    repository.store(&first, *user.id()).await.unwrap();
    repository.store(&second, *user.id()).await.unwrap();
    repository.invalidate_pending(*user.id()).await.unwrap();
    assert!(repository.consume(first.hash()).await.unwrap().is_none());
    assert!(repository.consume(second.hash()).await.unwrap().is_none());

    let expired = PasswordResetToken::from_hash("expired", Utc::now() - Duration::seconds(1));
    repository.store(&expired, *user.id()).await.unwrap();
    assert!(repository.consume(expired.hash()).await.unwrap().is_none());
}
