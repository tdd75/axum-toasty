use axum_toasty::core::context::Context;
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};

use crate::setup::{
    app::TestApp,
    fixture::{login_admin_user, login_normal_user},
};

fn url(test_app: &TestApp, path: &str) -> String {
    format!("http://{}/api/v1/admin/config/{path}", test_app.base_url)
}

#[tokio::test]
async fn test_system_config_crud() {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (token, _) = login_admin_user(&mut context).await;
    context.commit().await.unwrap();
    let client = Client::new();
    let key = "export.concurrent_per_user";

    let list: Value = client
        .get(url(&test_app, ""))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let item = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["key"] == key)
        .unwrap();
    assert_eq!(item["value"], 2);
    assert!(item["updated_at"].is_null());

    let response = client
        .post(url(&test_app, ""))
        .bearer_auth(&token)
        .json(&json!({"key": key, "value": 3}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    let response = client
        .post(url(&test_app, ""))
        .bearer_auth(&token)
        .json(&json!({"key": key, "value": 4}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let updated: Value = client
        .patch(url(&test_app, &format!("{key}/")))
        .bearer_auth(&token)
        .json(&json!({"value": 4}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(updated["value"], 4);
    let response = client
        .patch(url(&test_app, &format!("{key}/")))
        .bearer_auth(&token)
        .json(&json!({"value": 999}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let response = client
        .delete(url(&test_app, &format!("{key}/")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let item: Value = client
        .get(url(&test_app, &format!("{key}/")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(item["value"], 2);

    let response = client
        .get(url(&test_app, "unknown/"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_system_config_requires_admin() {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (token, _) = login_normal_user(&mut context).await;
    context.commit().await.unwrap();

    let response = Client::new()
        .get(url(&test_app, ""))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
