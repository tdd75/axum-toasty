use axum_toasty::core::runbook;
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::setup::app::TestApp;

#[tokio::test]
async fn test_runbook_rejects_unknown_names() {
    let test_app = TestApp::spawn_db_only().await;

    let error = runbook::run_with_db(
        &test_app.setting,
        test_app.db.clone(),
        "missing-runbook",
        &[],
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("Unknown runbook"));
}

#[tokio::test]
async fn seed_data_executes_without_arguments() {
    let test_app = TestApp::spawn_db_only().await;
    let mut setting = test_app.setting.clone();
    setting.admin_email = Some("owner@example.com".to_string());

    let result = runbook::run_with_db(&setting, test_app.db.clone(), "seed", &[])
        .await
        .unwrap();

    assert_eq!(result.name, "seed");
    assert!(result.message.contains("Seeded"));
}

#[tokio::test]
async fn delete_refresh_tokens_by_email_validates_arguments() {
    let test_app = TestApp::spawn_db_only().await;

    let error = runbook::run(
        &test_app.setting,
        "delete-refresh-tokens-by-email",
        &["--email".to_string()],
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("Missing value"));
}

#[tokio::test]
async fn delete_refresh_tokens_by_email_removes_only_target_users_tokens() {
    let test_app = TestApp::spawn_db_only().await;
    let context =
        axum_toasty::core::context::Context::builder(test_app.begin_transaction().await).build();

    let target_user = axum_toasty::repository::user_repository::create(
        &context,
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "target@example.com".to_string(),
            password: "hashed".to_string(),
            id: Uuid::nil(),
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
            first_name: None,
            last_name: None,
            display_name: None,
        },
    )
    .await
    .unwrap();
    let other_user = axum_toasty::repository::user_repository::create(
        &context,
        axum_toasty::model::user::User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "other@example.com".to_string(),
            password: "hashed".to_string(),
            id: Uuid::nil(),
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "user".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
            first_name: None,
            last_name: None,
            display_name: None,
        },
    )
    .await
    .unwrap();

    for token in ["target_token_1", "target_token_2"] {
        axum_toasty::repository::auth::refresh_token_repository::create(
            &context,
            axum_toasty::model::auth::refresh_token::RefreshToken {
                user_id: target_user.id,
                token: token.to_string(),
                session_id: None,
                expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
                id: Uuid::nil(),
                created_at: None,

                user: toasty::Deferred::default(),
                device_info: None,
                ip_address: None,
            },
        )
        .await
        .unwrap();
    }
    axum_toasty::repository::auth::refresh_token_repository::create(
        &context,
        axum_toasty::model::auth::refresh_token::RefreshToken {
            user_id: other_user.id,
            token: "other_token".to_string(),
            session_id: None,
            expires_at: (Utc::now() + Duration::hours(1)).to_rfc3339(),
            id: Uuid::nil(),
            created_at: None,

            user: toasty::Deferred::default(),
            device_info: None,
            ip_address: None,
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();

    runbook::run_with_db(
        &test_app.setting,
        test_app.db.clone(),
        "delete-refresh-tokens-by-email",
        &["--email".to_string(), "target@example.com".to_string()],
    )
    .await
    .unwrap();

    let mut db = test_app.db.clone();
    let target_tokens = axum_toasty::model::auth::refresh_token::RefreshToken::all()
        .filter(
            axum_toasty::model::auth::refresh_token::RefreshToken::fields()
                .user_id()
                .eq(target_user.id),
        )
        .exec(&mut db)
        .await
        .unwrap();
    let other_tokens = axum_toasty::model::auth::refresh_token::RefreshToken::all()
        .filter(
            axum_toasty::model::auth::refresh_token::RefreshToken::fields()
                .user_id()
                .eq(other_user.id),
        )
        .exec(&mut db)
        .await
        .unwrap();

    assert!(target_tokens.is_empty());
    assert_eq!(other_tokens.len(), 1);
}

#[tokio::test]
async fn backup_runbook_requires_backup_bucket() {
    let test_app = crate::setup::app::TestApp::spawn_db_only().await;
    let mut setting = test_app.setting.clone();
    setting.backup_bucket = None;

    let error =
        axum_toasty::core::runbook::run_with_db(&setting, test_app.db.clone(), "backup-db", &[])
            .await
            .unwrap_err();

    assert!(error.message.contains("BACKUP_S3_BUCKET"));
}
