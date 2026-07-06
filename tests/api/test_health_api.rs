use reqwest::{Client, StatusCode};
use serde_json::Value;

use crate::setup::app::TestApp;

#[tokio::test]
async fn test_health_reports_ok() {
    let test_app = TestApp::spawn_app().await;
    let response = Client::new()
        .get(format!("http://{}/api/v1/health/", test_app.base_url))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["status"], "ok");
}
