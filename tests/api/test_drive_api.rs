use axum_toasty::core::context::Context;
use reqwest::{Client, StatusCode};
use serde_json::Value;

use crate::setup::{app::TestApp, fixture::login_normal_user};

#[tokio::test]
async fn test_drive_status_before_connecting() {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (token, _) = login_normal_user(&mut context).await;
    context.commit().await.unwrap();
    let client = Client::new();

    let status: Value = client
        .get(format!("http://{}/api/v1/drive/", test_app.base_url))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(status["connected"], false);

    let transfer = client
        .post(format!(
            "http://{}/api/v1/drive/transfer/",
            test_app.base_url
        ))
        .bearer_auth(&token)
        .json(&serde_json::json!({ "direction": "from_drive" }))
        .send()
        .await
        .unwrap();
    assert!(
        transfer.status().is_client_error() || transfer.status() == StatusCode::SERVICE_UNAVAILABLE
    );
}

#[tokio::test]
async fn test_drive_callback_rejects_a_forged_state() {
    let test_app = TestApp::spawn_app().await;
    let response = Client::new()
        .get(format!(
            "http://{}/api/v1/drive/callback/?code=abc&state=xyz",
            test_app.base_url
        ))
        .header("cookie", "drive_oauth_state=not-sealed")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.text().await.unwrap().contains("drive_error="));
}
