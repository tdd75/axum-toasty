use axum::http::HeaderMap;
use axum_toasty::{
    core::context::Context,
    model::user::User,
    repository::{auth::refresh_token_repository, user_repository},
    service::auth::session_service,
    use_case::auth::google_login_use_case,
    util::{
        auth::password::{hash_password_string, verify_password},
        google::oauth::GoogleProfile,
    },
};

use crate::setup::app::TestApp;

fn profile(email: &str, verified: bool) -> GoogleProfile {
    GoogleProfile {
        email: email.to_string(),
        email_verified: verified,
        given_name: Some("Ann".to_string()),
        family_name: Some("Lee".to_string()),
        picture: Some("https://lh3.googleusercontent.com/a/ann".to_string()),
    }
}

#[tokio::test]
async fn test_google_sign_in_creates_verified_user() {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    let cookies = google_login_use_case::sign_in(
        &context,
        profile("Ann@Example.com", true),
        &HeaderMap::new(),
    )
    .await
    .unwrap();
    assert_eq!(cookies.get_all("set-cookie").iter().count(), 2);

    let user = user_repository::find_by_email(&context, "ann@example.com")
        .await
        .unwrap()
        .unwrap();
    assert!(user.email_verified_at.is_some());
    assert_eq!(user.first_name.as_deref(), Some("Ann"));
    assert!(user.google_linked_at.is_some());
    assert!(!axum_toasty::service::user_service::has_password(&user));
    assert_eq!(user.role, "user");
    assert_eq!(
        user.avatar.as_deref(),
        Some("https://lh3.googleusercontent.com/a/ann")
    );
}

#[tokio::test]
async fn test_google_sign_in_replaces_unverified_account() {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let squatter = user_repository::create(
        &context,
        User {
            email: "victim@example.com".to_string(),
            password: hash_password_string("squatter123@").await.unwrap(),
            phone: Some("+11234567890".to_string()),
            role: "user".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let (_, refresh) = session_service::generate_token_pair(squatter.id, true)
        .await
        .unwrap();
    session_service::create_refresh_token_record(
        &context,
        squatter.id,
        &refresh,
        &HeaderMap::new(),
    )
    .await
    .unwrap();

    google_login_use_case::sign_in(
        &context,
        profile("victim@example.com", true),
        &HeaderMap::new(),
    )
    .await
    .unwrap();

    let old = user_repository::find_by_id(&context, squatter.id)
        .await
        .unwrap();
    assert!(old.is_none());
    let user = user_repository::find_by_email(&context, "victim@example.com")
        .await
        .unwrap()
        .unwrap();
    assert!(user.email_verified_at.is_some());
    assert_eq!(user.phone, None);
    assert!(
        verify_password("squatter123@", &user.password)
            .await
            .is_err()
    );
    let old_session =
        refresh_token_repository::find_by_user_and_token(&context, squatter.id, &refresh)
            .await
            .unwrap();
    assert!(old_session.is_none());
}

#[tokio::test]
async fn test_google_sign_in_keeps_existing_avatar() {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let existing = user_repository::create(
        &context,
        User {
            email: "pic@example.com".to_string(),
            role: "user".to_string(),
            email_verified_at: Some("2026-01-01T00:00:00Z".to_string()),
            google_linked_at: None,
            disabled_at: None,
            storage_quota_bytes: None,
            avatar: Some("https://cdn.example.com/mine.png".to_string()),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    google_login_use_case::sign_in(
        &context,
        profile("pic@example.com", true),
        &HeaderMap::new(),
    )
    .await
    .unwrap();
    let user = user_repository::find_by_id(&context, existing.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        user.avatar.as_deref(),
        Some("https://cdn.example.com/mine.png")
    );
    assert!(user.google_linked_at.is_some());
}

#[tokio::test]
async fn test_google_sign_in_rejects_unverified_google_email() {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let result = google_login_use_case::sign_in(
        &context,
        profile("x@example.com", false),
        &HeaderMap::new(),
    )
    .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_google_sign_in_claims_seeded_account_without_password() {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let seeded = user_repository::create(
        &context,
        User {
            email: "owner@example.com".to_string(),
            password: String::new(),
            role: "admin".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    google_login_use_case::sign_in(
        &context,
        profile("owner@example.com", true),
        &HeaderMap::new(),
    )
    .await
    .unwrap();

    let user = user_repository::find_by_email(&context, "owner@example.com")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(user.id, seeded.id);
    assert_eq!(user.role, "admin");
    assert!(user.email_verified_at.is_some());
}
