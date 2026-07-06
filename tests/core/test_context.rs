use axum_toasty::core::context::Context;
use axum_toasty::{model::user::User, repository::user_repository};

use crate::setup::app::TestApp;

#[tokio::test]
async fn test_context_creation_without_user_or_producer() {
    let test_app = TestApp::spawn_db_only().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    assert!(context.user.is_none());
    assert!(context.producer.is_none());
    assert_eq!(context.locale, "en");
}

#[tokio::test]
async fn test_context_builder_accepts_optional_values() {
    let test_app = TestApp::spawn_db_only().await;
    let context = Context::builder(test_app.begin_transaction().await)
        .locale("vi")
        .build();

    assert_eq!(context.locale, "vi");
}

#[tokio::test]
async fn test_context_clone_keeps_transaction_handle() {
    let test_app = TestApp::spawn_db_only().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let cloned = context.clone();

    user_repository::create(
        &context,
        User {
            email: "context-clone@example.com".to_string(),
            password: "password".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    assert!(
        user_repository::find_by_email(&cloned, "context-clone@example.com")
            .await
            .unwrap()
            .is_some()
    );

    drop(cloned);
    context.rollback().await.unwrap();
}

#[tokio::test]
async fn test_context_commit_succeeds_when_uniquely_owned() {
    let test_app = TestApp::spawn_db_only().await;
    let context = Context::builder(test_app.begin_transaction().await).build();

    context.commit().await.unwrap();
}

#[tokio::test]
async fn test_context_commit_rejects_live_clones() {
    let test_app = TestApp::spawn_db_only().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let cloned = context.clone();

    assert!(context.commit().await.is_err());
    drop(cloned);
}
