use axum_toasty::{core::context::Context, model::upload::Upload, repository::upload_repository};
use reqwest::{Client, StatusCode};
use serde_json::Value;

use crate::setup::{
    app::TestApp,
    fixture::{login_admin_user, login_normal_user},
};

fn stats_url(test_app: &TestApp) -> String {
    format!("http://{}/api/v1/admin/stats/", test_app.base_url)
}

#[tokio::test]
async fn test_admin_stats() {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (token, _) = login_admin_user(&mut context).await;
    let admin_id = context.user.as_ref().unwrap().id;
    upload_repository::create(
        &context,
        Upload {
            user_id: admin_id,
            kind: "file".to_string(),
            object_key: "file/stats.txt".to_string(),
            content_type: "text/plain".to_string(),
            size: 7,
            status: "attached".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();

    let stats: Value = Client::new()
        .get(stats_url(&test_app))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(stats["user_count"].as_u64().unwrap() >= 1);
    assert!(stats["admin_count"].as_u64().unwrap() >= 1);
    assert_eq!(stats["file_count"], 1);
    assert_eq!(stats["used_bytes"], 7);
}

#[tokio::test]
async fn test_admin_stats_requires_admin() {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (token, _) = login_normal_user(&mut context).await;
    context.commit().await.unwrap();

    let response = Client::new()
        .get(stats_url(&test_app))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
