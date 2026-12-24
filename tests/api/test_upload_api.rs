use axum_toasty::core::context::Context;
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::setup::{app::TestApp, fixture::login_normal_user};

async fn presign(body: Value) -> reqwest::Response {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (access_token, _) = login_normal_user(&mut context).await;
    context.commit().await.unwrap();

    Client::new()
        .post(format!(
            "http://{}/api/v1/upload/presign/",
            test_app.base_url
        ))
        .bearer_auth(access_token)
        .json(&body)
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn test_presign_upload_returns_put_url() {
    let response =
        presign(json!({"kind": "avatar", "content_type": "image/webp", "size": 100})).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response.json().await.unwrap();
    assert!(body["upload_id"].as_str().unwrap().parse::<Uuid>().is_ok());
    assert_eq!(body["method"], "PUT");
    assert!(body["upload_url"].as_str().unwrap().ends_with(".webp"));
    assert_eq!(body["headers"]["content-type"], "image/webp");
}

#[tokio::test]
async fn test_presign_upload_rejects_disallowed_type() {
    let response =
        presign(json!({"kind": "avatar", "content_type": "text/plain", "size": 100})).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_presign_upload_allows_large_files_up_to_5_gb() {
    let mb = 1024 * 1024_u64;
    let large = presign(
        json!({"kind": "file", "content_type": "video/mp4", "size": 500 * mb, "file_name": "a.mp4"}),
    )
    .await;
    assert_eq!(large.status(), StatusCode::OK);

    let too_large = presign(
        json!({"kind": "file", "content_type": "video/mp4", "size": 6 * 1024 * mb, "file_name": "a.mp4"}),
    )
    .await;
    assert_eq!(too_large.status(), StatusCode::BAD_REQUEST);
    let body: Value = too_large.json().await.unwrap();
    assert!(body["message"].as_str().unwrap().contains("5 GB"));
}

#[tokio::test]
async fn test_unverified_user_has_no_session() {
    let test_app = TestApp::spawn_app().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let user = axum_toasty::repository::user_repository::create(
        &context,
        axum_toasty::model::user::User {
            email: "fresh@example.com".to_string(),
            role: "user".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();
    let (token, _) =
        axum_toasty::service::auth::session_service::generate_token_pair(user.id, true)
            .await
            .unwrap();

    let response = Client::new()
        .post(format!(
            "http://{}/api/v1/upload/presign/",
            test_app.base_url
        ))
        .bearer_auth(token)
        .json(&json!({"kind": "file", "content_type": "text/plain", "size": 10, "file_name": "a.txt"}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_cancel_upload_frees_reserved_space() {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (access_token, _) = login_normal_user(&mut context).await;
    context.commit().await.unwrap();
    let client = Client::new();

    let presigned: Value = client
        .post(format!(
            "http://{}/api/v1/upload/presign/",
            test_app.base_url
        ))
        .bearer_auth(&access_token)
        .json(&json!({"kind": "avatar", "content_type": "image/webp", "size": 100}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let url = format!(
        "http://{}/api/v1/upload/{}/",
        test_app.base_url,
        presigned["upload_id"].as_str().unwrap()
    );

    let response = client
        .delete(&url)
        .bearer_auth(&access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = client
        .delete(&url)
        .bearer_auth(&access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
