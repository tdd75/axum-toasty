use axum_toasty::{
    config::setting::Setting,
    core::{context::Context, runbook},
    model::user::User,
};
use uuid::Uuid;

use crate::setup::app::TestApp;

fn admin_setting(test_app: &TestApp) -> Setting {
    let mut setting = test_app.setting.clone();
    setting.admin_email = Some("owner@example.com".to_string());
    setting
}

#[tokio::test]
async fn seed_data_creates_admin_from_setting() {
    let test_app = TestApp::spawn_db_only().await;
    let setting = admin_setting(&test_app);

    runbook::run_with_db(&setting, test_app.db.clone(), "seed", &[])
        .await
        .unwrap();
    runbook::run_with_db(&setting, test_app.db.clone(), "seed", &[])
        .await
        .unwrap();

    let mut db = test_app.db.clone();
    let users = User::all().exec(&mut db).await.unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].email, "owner@example.com");
    assert_eq!(users[0].role, "admin");
    // No password and unverified: the owner claims it through Google or a reset code.
    assert!(users[0].password.is_empty());
    assert!(users[0].email_verified_at.is_none());
}

#[tokio::test]
async fn seed_data_preserves_existing_admin() {
    let test_app = TestApp::spawn_db_only().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    axum_toasty::repository::user_repository::create(
        &context,
        User {
            email_verified_at: None,
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: None,
            email: "owner@example.com".to_string(),
            password: "existing_hash".to_string(),
            first_name: Some("Existing".to_string()),
            id: Uuid::nil(),
            created_at: None,
            updated_at: None,
            created_user_id: None,
            updated_user_id: None,
            role: "admin".to_string(),
            password_reset_tokens: toasty::Deferred::default(),
            refresh_tokens: toasty::Deferred::default(),
            phone: None,
            last_name: None,
            display_name: None,
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();

    runbook::run_with_db(&admin_setting(&test_app), test_app.db.clone(), "seed", &[])
        .await
        .unwrap();

    let mut db = test_app.db.clone();
    let users = User::all().exec(&mut db).await.unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].password, "existing_hash");
}

#[tokio::test]
async fn seed_data_requires_admin_email() {
    let test_app = TestApp::spawn_db_only().await;
    let mut setting = test_app.setting.clone();
    setting.admin_email = None;

    let error = runbook::run_with_db(&setting, test_app.db.clone(), "seed", &[])
        .await
        .unwrap_err();
    assert!(error.to_string().contains("ADMIN_EMAIL"));
}
