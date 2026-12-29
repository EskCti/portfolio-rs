use std::sync::Arc;

use chrono::Duration;
use shared_kernel::vo::Email;
use shared_kernel::Entity;
use shared_kernel::UseCase;
use uuid::Uuid;

use super::authenticate_admin::AuthenticateAdmin;
use super::change_password::ChangePassword;
use super::confirm_password_reset::ConfirmPasswordReset;
use super::dto::{
    ChangePasswordInput, LoginInput, PasswordResetConfirmInput, PasswordResetRequestInput,
    SeedAdminInput, SeedAdminOutput,
};
use super::logout::Logout;
use super::request_password_reset::RequestPasswordReset;
use super::seed_admin::SeedAdmin;
use super::test_support::*;
use crate::modules::identity_access::domain::entity::{AdminUser, AdminUserStatus};
use crate::modules::identity_access::domain::ports::{
    AdminUserRepository, PasswordResetTokenRepository, SessionRepository,
};
use crate::modules::identity_access::domain::value_objects::{
    PasswordHash, PasswordResetToken, SessionToken,
};

fn admin_email() -> Email {
    Email::try_new("admin@example.com").unwrap()
}

fn user_with_password(password: &str) -> AdminUser {
    let hash = PasswordHash::hash_password(password).unwrap();
    AdminUser::create(Uuid::new_v4(), admin_email(), hash).unwrap()
}

fn legacy_user(password: &str) -> AdminUser {
    let hash = PasswordHash::from_legacy_bcrypt(bcrypt::hash(password, 4).unwrap()).unwrap();
    AdminUser::create(Uuid::new_v4(), admin_email(), hash).unwrap()
}

fn login(password: &str) -> LoginInput {
    LoginInput {
        email: "admin@example.com".into(),
        password: password.into(),
    }
}

fn seed_input(email: &str, password: &str) -> SeedAdminInput {
    SeedAdminInput {
        email: email.into(),
        password: password.into(),
    }
}

#[tokio::test]
async fn authenticate_success_creates_session() {
    let user = user_with_password("senha-forte-123");
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user.clone()));
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users, sessions.clone(), 8);

    let out = uc.execute(login("senha-forte-123")).await.unwrap();

    assert_eq!(out.admin_user_id, *user.id());
    assert!(!out.session_token.is_empty());
    let hash = SessionToken::hash_raw(&out.session_token);
    assert_eq!(sessions.find_valid(&hash).await.unwrap(), Some(*user.id()));
}

#[tokio::test]
async fn authenticate_rejects_wrong_password() {
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user_with_password(
        "senha-forte-123",
    )));
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users, sessions, 8);

    let result = uc.execute(login("errada")).await;
    assert!(result.is_err());
    assert_eq!(result.errors_message(), "Dados Incorretos");
}

#[tokio::test]
async fn authenticate_rejects_unknown_email() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users, sessions, 8);

    assert!(uc.execute(login("senha-forte-123")).await.is_err());
}

#[tokio::test]
async fn authenticate_rejects_inactive_user() {
    let active = user_with_password("senha-forte-123");
    let inactive = AdminUser::restore(
        *active.id(),
        active.email().clone(),
        active.password_hash().clone(),
        None,
        AdminUserStatus::Inactive,
    );
    let users = Arc::new(InMemoryAdminUserRepository::with_user(inactive));
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users, sessions, 8);

    assert!(uc.execute(login("senha-forte-123")).await.is_err());
}

#[tokio::test]
async fn authenticate_rejects_invalid_email() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users, sessions, 8);

    let input = LoginInput {
        email: "invalido".into(),
        password: "senha-forte-123".into(),
    };
    assert!(uc.execute(input).await.is_err());
}

#[tokio::test]
async fn authenticate_upgrades_legacy_bcrypt() {
    let legacy = legacy_user("senha-legada");
    let id = *legacy.id();
    let users = Arc::new(InMemoryAdminUserRepository::with_user(legacy));
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users.clone(), sessions, 8);

    let out = uc.execute(login("senha-legada")).await.unwrap();
    assert_eq!(out.admin_user_id, id);

    let stored = users.find_by_email(&admin_email()).await.unwrap().unwrap();
    assert!(!stored.password_hash().needs_rehash());
    assert!(stored.verify_password("senha-legada"));
}

#[tokio::test]
async fn authenticate_propagates_user_repo_error() {
    let users = Arc::new(FailingAdminUserRepository);
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users, sessions, 8);

    assert!(uc.execute(login("senha-forte-123")).await.is_err());
}

#[tokio::test]
async fn authenticate_propagates_session_repo_error() {
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user_with_password(
        "senha-forte-123",
    )));
    let sessions = Arc::new(FailingSessionRepository);
    let uc = AuthenticateAdmin::new(users, sessions, 8);

    assert!(uc.execute(login("senha-forte-123")).await.is_err());
}

#[tokio::test]
async fn authenticate_rejects_zero_ttl() {
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user_with_password(
        "senha-forte-123",
    )));
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users, sessions, 0);

    assert!(uc.execute(login("senha-forte-123")).await.is_err());
}

#[tokio::test]
async fn authenticate_fails_when_upgrade_update_fails() {
    let users = Arc::new(FailingUpdateAdminUserRepository {
        user: legacy_user("senha-legada"),
    });
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = AuthenticateAdmin::new(users, sessions, 8);

    assert!(uc.execute(login("senha-legada")).await.is_err());
}

#[tokio::test]
async fn logout_revokes_session() {
    let user = user_with_password("senha-forte-123");
    let sessions = Arc::new(InMemorySessionRepository::default());
    let token = SessionToken::generate(Duration::hours(8)).unwrap();
    sessions.create(&token, *user.id()).await.unwrap();
    let uc = Logout::new(sessions.clone());

    uc.execute(token.hash().to_string()).await.unwrap();
    assert!(sessions.find_valid(token.hash()).await.unwrap().is_none());
}

#[tokio::test]
async fn logout_propagates_error() {
    let uc = Logout::new(Arc::new(FailingSessionRepository));
    assert!(uc.execute("hash".into()).await.is_err());
}

#[tokio::test]
async fn request_reset_sends_generic_email() {
    let user = user_with_password("senha-forte-123");
    let id = *user.id();
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user));
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let mailer = Arc::new(RecordingMailer::default());
    let uc = RequestPasswordReset::new(
        users.clone(),
        tokens.clone(),
        mailer.clone(),
        "http://localhost:3000".into(),
        30,
    );

    let input = PasswordResetRequestInput {
        email: "admin@example.com".into(),
    };
    uc.execute(input).await.unwrap();

    let sent = mailer.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "admin@example.com");
    assert!(sent[0]
        .1
        .starts_with("http://localhost:3000/sistema/recuperar/"));

    let stored = users.find_by_id(id).await.unwrap().unwrap();
    assert!(stored.reset_token().is_some());
    assert_eq!(tokens.tokens.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn request_reset_unknown_email_is_generic() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let mailer = Arc::new(RecordingMailer::default());
    let uc = RequestPasswordReset::new(
        users,
        tokens,
        mailer.clone(),
        "http://localhost:3000".into(),
        30,
    );

    uc.execute(PasswordResetRequestInput {
        email: "ninguem@example.com".into(),
    })
    .await
    .unwrap();
    assert!(mailer.sent().is_empty());
}

#[tokio::test]
async fn request_reset_invalid_email_is_generic() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let mailer = Arc::new(RecordingMailer::default());
    let uc = RequestPasswordReset::new(
        users,
        tokens,
        mailer.clone(),
        "http://localhost:3000".into(),
        30,
    );

    uc.execute(PasswordResetRequestInput {
        email: "invalido".into(),
    })
    .await
    .unwrap();
    assert!(mailer.sent().is_empty());
}

#[tokio::test]
async fn request_reset_user_repo_error_is_generic() {
    let users = Arc::new(FailingAdminUserRepository);
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let mailer = Arc::new(RecordingMailer::default());
    let uc = RequestPasswordReset::new(
        users,
        tokens,
        mailer.clone(),
        "http://localhost:3000".into(),
        30,
    );

    uc.execute(PasswordResetRequestInput {
        email: "admin@example.com".into(),
    })
    .await
    .unwrap();
    assert!(mailer.sent().is_empty());
}

#[tokio::test]
async fn request_reset_invalidate_error_is_generic() {
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user_with_password(
        "senha-forte-123",
    )));
    let tokens = Arc::new(FailingPasswordResetTokenRepository);
    let mailer = Arc::new(RecordingMailer::default());
    let uc = RequestPasswordReset::new(
        users,
        tokens,
        mailer.clone(),
        "http://localhost:3000".into(),
        30,
    );

    uc.execute(PasswordResetRequestInput {
        email: "admin@example.com".into(),
    })
    .await
    .unwrap();
    assert!(mailer.sent().is_empty());
}

#[tokio::test]
async fn request_reset_zero_ttl_is_generic() {
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user_with_password(
        "senha-forte-123",
    )));
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let mailer = Arc::new(RecordingMailer::default());
    let uc = RequestPasswordReset::new(
        users,
        tokens,
        mailer.clone(),
        "http://localhost:3000".into(),
        0,
    );

    uc.execute(PasswordResetRequestInput {
        email: "admin@example.com".into(),
    })
    .await
    .unwrap();
    assert!(mailer.sent().is_empty());
}

#[tokio::test]
async fn request_reset_attach_error_is_generic() {
    let users = Arc::new(FailingAttachAdminUserRepository {
        user: user_with_password("senha-forte-123"),
    });
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let mailer = Arc::new(RecordingMailer::default());
    let uc = RequestPasswordReset::new(
        users,
        tokens,
        mailer.clone(),
        "http://localhost:3000".into(),
        30,
    );

    uc.execute(PasswordResetRequestInput {
        email: "admin@example.com".into(),
    })
    .await
    .unwrap();
    assert!(mailer.sent().is_empty());
}

#[tokio::test]
async fn request_reset_store_error_is_generic() {
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user_with_password(
        "senha-forte-123",
    )));
    let tokens = Arc::new(StoreFailingPasswordResetTokenRepository);
    let mailer = Arc::new(RecordingMailer::default());
    let uc = RequestPasswordReset::new(
        users,
        tokens,
        mailer.clone(),
        "http://localhost:3000".into(),
        30,
    );

    uc.execute(PasswordResetRequestInput {
        email: "admin@example.com".into(),
    })
    .await
    .unwrap();
    assert!(mailer.sent().is_empty());
}

#[tokio::test]
async fn request_reset_mailer_error_is_generic() {
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user_with_password(
        "senha-forte-123",
    )));
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let uc = RequestPasswordReset::new(
        users,
        tokens,
        Arc::new(FailingMailer),
        "http://localhost:3000".into(),
        30,
    );

    uc.execute(PasswordResetRequestInput {
        email: "admin@example.com".into(),
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn confirm_reset_changes_password() {
    let mut user = user_with_password("senha-forte-123");
    let id = *user.id();
    let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
    user.request_reset(token.clone());
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user));
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    tokens.store(&token, id).await.unwrap();
    let uc = ConfirmPasswordReset::new(users.clone(), tokens.clone());

    let input = PasswordResetConfirmInput {
        token: token.raw().unwrap().to_string(),
        new_password: "nova-senha-123".into(),
    };
    uc.execute(input).await.unwrap();

    let stored = users.find_by_id(id).await.unwrap().unwrap();
    assert!(stored.verify_password("nova-senha-123"));
    assert!(stored.reset_token().is_none());
    assert!(tokens
        .consume(&PasswordResetToken::hash_raw(token.raw().unwrap()))
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn confirm_reset_rejects_invalid_token() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let uc = ConfirmPasswordReset::new(users, tokens);

    let result = uc
        .execute(PasswordResetConfirmInput {
            token: "invalido".into(),
            new_password: "nova-senha-123".into(),
        })
        .await;
    assert!(result.is_err());
    assert_eq!(result.errors_message(), "link inválido ou expirado");
}

#[tokio::test]
async fn confirm_reset_rejects_short_password() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let uc = ConfirmPasswordReset::new(users, tokens);

    assert!(uc
        .execute(PasswordResetConfirmInput {
            token: "token".into(),
            new_password: "curta".into(),
        })
        .await
        .is_err());
}

#[tokio::test]
async fn confirm_reset_propagates_token_repo_error() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let tokens = Arc::new(FailingPasswordResetTokenRepository);
    let uc = ConfirmPasswordReset::new(users, tokens);

    assert!(uc
        .execute(PasswordResetConfirmInput {
            token: "token".into(),
            new_password: "nova-senha-123".into(),
        })
        .await
        .is_err());
}

#[tokio::test]
async fn confirm_reset_user_not_found() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
    tokens.store(&token, Uuid::new_v4()).await.unwrap();
    let uc = ConfirmPasswordReset::new(users, tokens);

    assert!(uc
        .execute(PasswordResetConfirmInput {
            token: token.raw().unwrap().to_string(),
            new_password: "nova-senha-123".into(),
        })
        .await
        .is_err());
}

#[tokio::test]
async fn confirm_reset_without_pending_token_fails() {
    let user = user_with_password("senha-forte-123");
    let id = *user.id();
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user));
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
    tokens.store(&token, id).await.unwrap();
    let uc = ConfirmPasswordReset::new(users, tokens);

    assert!(uc
        .execute(PasswordResetConfirmInput {
            token: token.raw().unwrap().to_string(),
            new_password: "nova-senha-123".into(),
        })
        .await
        .is_err());
}

#[tokio::test]
async fn confirm_reset_update_error() {
    let mut user = user_with_password("senha-forte-123");
    let id = *user.id();
    let token = PasswordResetToken::generate(Duration::minutes(30)).unwrap();
    user.request_reset(token.clone());
    let users = Arc::new(FailingUpdateAdminUserRepository { user });
    let tokens = Arc::new(InMemoryPasswordResetTokenRepository::default());
    tokens.store(&token, id).await.unwrap();
    let uc = ConfirmPasswordReset::new(users, tokens);

    assert!(uc
        .execute(PasswordResetConfirmInput {
            token: token.raw().unwrap().to_string(),
            new_password: "nova-senha-123".into(),
        })
        .await
        .is_err());
}

#[tokio::test]
async fn change_password_success_revokes_others() {
    let user = user_with_password("senha-forte-123");
    let id = *user.id();
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user));
    let sessions = Arc::new(InMemorySessionRepository::default());
    let current = SessionToken::generate(Duration::hours(8)).unwrap();
    let other = SessionToken::generate(Duration::hours(8)).unwrap();
    sessions.create(&current, id).await.unwrap();
    sessions.create(&other, id).await.unwrap();
    let uc = ChangePassword::new(users.clone(), sessions.clone());

    let input = ChangePasswordInput {
        admin_user_id: id,
        current_session_hash: current.hash().to_string(),
        current_password: "senha-forte-123".into(),
        new_password: "nova-senha-123".into(),
    };
    uc.execute(input).await.unwrap();

    let stored = users.find_by_id(id).await.unwrap().unwrap();
    assert!(stored.verify_password("nova-senha-123"));
    assert!(sessions.find_valid(current.hash()).await.unwrap().is_some());
    assert!(sessions.find_valid(other.hash()).await.unwrap().is_none());
}

#[tokio::test]
async fn change_password_rejects_wrong_current() {
    let user = user_with_password("senha-forte-123");
    let id = *user.id();
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user));
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = ChangePassword::new(users, sessions);

    let input = ChangePasswordInput {
        admin_user_id: id,
        current_session_hash: "hash".into(),
        current_password: "errada".into(),
        new_password: "nova-senha-123".into(),
    };
    let result = uc.execute(input).await;
    assert!(result.is_err());
    assert_eq!(result.errors_message(), "senha atual incorreta");
}

#[tokio::test]
async fn change_password_user_not_found() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = ChangePassword::new(users, sessions);

    let input = ChangePasswordInput {
        admin_user_id: Uuid::new_v4(),
        current_session_hash: "hash".into(),
        current_password: "senha-forte-123".into(),
        new_password: "nova-senha-123".into(),
    };
    assert!(uc.execute(input).await.is_err());
}

#[tokio::test]
async fn change_password_validation_short() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = ChangePassword::new(users, sessions);

    let input = ChangePasswordInput {
        admin_user_id: Uuid::new_v4(),
        current_session_hash: "hash".into(),
        current_password: "senha-forte-123".into(),
        new_password: "curta".into(),
    };
    assert!(uc.execute(input).await.is_err());
}

#[tokio::test]
async fn change_password_propagates_user_repo_error() {
    let users = Arc::new(FailingAdminUserRepository);
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = ChangePassword::new(users, sessions);

    let input = ChangePasswordInput {
        admin_user_id: Uuid::new_v4(),
        current_session_hash: "hash".into(),
        current_password: "senha-forte-123".into(),
        new_password: "nova-senha-123".into(),
    };
    assert!(uc.execute(input).await.is_err());
}

#[tokio::test]
async fn change_password_update_error() {
    let user = user_with_password("senha-forte-123");
    let id = *user.id();
    let users = Arc::new(FailingUpdateAdminUserRepository { user });
    let sessions = Arc::new(InMemorySessionRepository::default());
    let uc = ChangePassword::new(users, sessions);

    let input = ChangePasswordInput {
        admin_user_id: id,
        current_session_hash: "hash".into(),
        current_password: "senha-forte-123".into(),
        new_password: "nova-senha-123".into(),
    };
    assert!(uc.execute(input).await.is_err());
}

#[tokio::test]
async fn change_password_revoke_error() {
    let user = user_with_password("senha-forte-123");
    let id = *user.id();
    let users = Arc::new(InMemoryAdminUserRepository::with_user(user));
    let sessions = Arc::new(FailingSessionRepository);
    let uc = ChangePassword::new(users, sessions);

    let input = ChangePasswordInput {
        admin_user_id: id,
        current_session_hash: "hash".into(),
        current_password: "senha-forte-123".into(),
        new_password: "nova-senha-123".into(),
    };
    assert!(uc.execute(input).await.is_err());
}

#[tokio::test]
async fn seed_admin_creates_active_admin_with_argon2_hash() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let uc = SeedAdmin::new(users.clone());

    let out = uc
        .execute(seed_input("Admin@Example.com", "senha-forte-123"))
        .await
        .unwrap();

    let stored = users
        .find_by_email(&admin_email())
        .await
        .unwrap()
        .expect("admin");
    match out {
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
    assert_eq!(stored.email().value(), "admin@example.com");
    assert!(stored.password_hash().value().starts_with("$argon2id$"));
    assert_ne!(stored.password_hash().value(), "senha-forte-123");
    assert!(stored.verify_password("senha-forte-123"));
    assert_eq!(users.users.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn seed_admin_is_idempotent_for_existing_email() {
    let existing = user_with_password("senha-forte-123");
    let id = *existing.id();
    let hash_before = existing.password_hash().clone();
    let users = Arc::new(InMemoryAdminUserRepository::with_user(existing));
    let uc = SeedAdmin::new(users.clone());

    let out = uc
        .execute(seed_input("ADMIN@example.com", "outra-senha-123"))
        .await
        .unwrap();

    assert_eq!(
        out,
        SeedAdminOutput::AlreadyExists {
            email: "admin@example.com".into()
        }
    );
    let stored_users = users.users.lock().unwrap();
    assert_eq!(stored_users.len(), 1);
    let stored = stored_users.first().unwrap();
    assert_eq!(*stored.id(), id);
    assert_eq!(stored.password_hash(), &hash_before);
    assert!(stored.verify_password("senha-forte-123"));
    assert!(!stored.verify_password("outra-senha-123"));
}

#[tokio::test]
async fn seed_admin_skips_when_another_active_admin_exists() {
    let active = user_with_password("senha-forte-123");
    let id = *active.id();
    let users = Arc::new(InMemoryAdminUserRepository::with_user(active));
    let uc = SeedAdmin::new(users.clone());

    let out = uc
        .execute(seed_input("other@example.com", "outra-senha-123"))
        .await
        .unwrap();

    assert_eq!(out, SeedAdminOutput::ActiveAdminExists);
    let stored_users = users.users.lock().unwrap();
    assert_eq!(stored_users.len(), 1);
    assert_eq!(*stored_users.first().unwrap().id(), id);
}

#[tokio::test]
async fn seed_admin_does_not_reactivate_inactive_existing_email() {
    let active = user_with_password("senha-forte-123");
    let inactive = AdminUser::restore(
        *active.id(),
        active.email().clone(),
        active.password_hash().clone(),
        None,
        AdminUserStatus::Inactive,
    );
    let users = Arc::new(InMemoryAdminUserRepository::with_user(inactive));
    let uc = SeedAdmin::new(users.clone());

    let out = uc
        .execute(seed_input("admin@example.com", "outra-senha-123"))
        .await
        .unwrap();

    assert_eq!(
        out,
        SeedAdminOutput::AlreadyExists {
            email: "admin@example.com".into()
        }
    );
    let stored = users.find_by_email(&admin_email()).await.unwrap().unwrap();
    assert!(!stored.is_active());
    assert!(stored.verify_password("senha-forte-123"));
    assert!(!stored.verify_password("outra-senha-123"));
}

#[tokio::test]
async fn seed_admin_rejects_invalid_email_and_weak_passwords() {
    let users = Arc::new(InMemoryAdminUserRepository::default());
    let uc = SeedAdmin::new(users.clone());

    let invalid_inputs = [
        seed_input("invalido", "senha-forte-123"),
        seed_input("admin@example.com", "123"),
        seed_input("admin@example.com", "curta"),
        seed_input("admin@example.com", ""),
        seed_input("admin@example.com", "        "),
    ];
    for input in invalid_inputs {
        assert!(uc.execute(input).await.is_err());
    }
    assert!(users.users.lock().unwrap().is_empty());
}

#[tokio::test]
async fn seed_admin_propagates_find_by_email_error() {
    let uc = SeedAdmin::new(Arc::new(FailingAdminUserRepository));
    assert!(uc
        .execute(seed_input("admin@example.com", "senha-forte-123"))
        .await
        .is_err());
}

#[tokio::test]
async fn seed_admin_propagates_find_active_error() {
    let uc = SeedAdmin::new(Arc::new(FailingActiveLookupAdminUserRepository));
    assert!(uc
        .execute(seed_input("admin@example.com", "senha-forte-123"))
        .await
        .is_err());
}

#[tokio::test]
async fn seed_admin_propagates_save_error() {
    let uc = SeedAdmin::new(Arc::new(FailingSaveAdminUserRepository));
    assert!(uc
        .execute(seed_input("admin@example.com", "senha-forte-123"))
        .await
        .is_err());
}
