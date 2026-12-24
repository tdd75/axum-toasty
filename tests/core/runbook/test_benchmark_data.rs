use axum_toasty::{
    core::{context::Context, runbook},
    model::{auth::refresh_token::RefreshToken, folder::Folder, upload::Upload, user::User},
    repository::user_repository,
};

use crate::setup::app::TestApp;

#[tokio::test]
async fn bench_seed_creates_signed_in_users_and_cleanup_removes_only_them() {
    let test_app = TestApp::spawn_db_only().await;
    let out = std::env::temp_dir().join(format!("bench-{}.json", uuid::Uuid::new_v4()));
    let args: Vec<String> = [
        "--users",
        "2",
        "--files",
        "5",
        "--out",
        out.to_str().unwrap(),
    ]
    .map(String::from)
    .to_vec();

    runbook::run_with_db(&test_app.setting, test_app.db.clone(), "bench-seed", &args)
        .await
        .unwrap();

    let sessions: Vec<serde_json::Value> =
        serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    std::fs::remove_file(&out).unwrap();
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0]["email"], "bench-1@bench.invalid");
    assert!(
        sessions[0]["access"]
            .as_str()
            .is_some_and(|token| !token.is_empty())
    );

    let mut db = test_app.db.clone();
    let users = User::all().exec(&mut db).await.unwrap();
    assert_eq!(users.len(), 2);
    assert!(users.iter().all(|user| user.email_verified_at.is_some()));
    assert_eq!(Upload::all().exec(&mut db).await.unwrap().len(), 10);
    assert_eq!(Folder::all().exec(&mut db).await.unwrap().len(), 8);
    assert_eq!(RefreshToken::all().exec(&mut db).await.unwrap().len(), 2);

    let context = Context::builder(test_app.begin_transaction().await).build();
    let real = user_repository::create(
        &context,
        User {
            email: "real@bench.invalid".to_string(),
            role: "user".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();

    runbook::run_with_db(&test_app.setting, test_app.db.clone(), "bench-cleanup", &[])
        .await
        .unwrap();

    let users = User::all().exec(&mut db).await.unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].id, real.id);
    assert!(Upload::all().exec(&mut db).await.unwrap().is_empty());
    assert!(Folder::all().exec(&mut db).await.unwrap().is_empty());
}
