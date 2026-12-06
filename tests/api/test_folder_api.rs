use axum_toasty::core::context::Context;
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};

use crate::setup::{app::TestApp, fixture::login_normal_user};

async fn setup() -> (TestApp, String) {
    let test_app = TestApp::spawn_app().await;
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    let (access_token, _) = login_normal_user(&mut context).await;
    context.commit().await.unwrap();
    (test_app, access_token)
}

fn url(test_app: &TestApp, path: &str) -> String {
    format!("http://{}/api/v1{path}", test_app.base_url)
}

async fn send(request: reqwest::RequestBuilder, token: &str) -> (StatusCode, Value) {
    let response = request.bearer_auth(token).send().await.unwrap();
    let status = response.status();
    (status, response.json().await.unwrap_or(Value::Null))
}

async fn create_folder(test_app: &TestApp, token: &str, name: &str, parent: Option<i64>) -> i64 {
    let (status, folder) = send(
        Client::new()
            .post(url(test_app, "/folder/"))
            .json(&json!({"name": name, "parent_id": parent})),
        token,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    folder["id"].as_i64().unwrap()
}

/// Uploads a small text file into a folder and returns its id and storage key.
async fn upload(test_app: &TestApp, token: &str, folder: Option<i64>) -> (i64, String) {
    let storage = test_app.storage.clone().unwrap();
    let (_, presigned) = send(
        Client::new()
            .post(url(test_app, "/upload/presign/"))
            .json(&json!({"kind": "file", "content_type": "text/plain", "size": 5, "file_name": "note.txt"})),
        token,
    )
    .await;
    let key = storage
        .key_of(presigned["upload_url"].as_str().unwrap())
        .unwrap();
    storage
        .write(&key, b"hello".to_vec(), "text/plain")
        .await
        .unwrap();
    let (status, file) = send(
        Client::new()
            .post(url(test_app, "/file/"))
            .json(&json!({"upload_id": presigned["upload_id"], "folder_id": folder})),
        token,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    (file["id"].as_i64().unwrap(), key)
}

#[tokio::test]
async fn test_folders_hold_renamed_and_moved_items() {
    let (test_app, token) = setup().await;
    let client = Client::new();
    let docs = create_folder(&test_app, &token, " Docs ", None).await;
    let drafts = create_folder(&test_app, &token, "Drafts", Some(docs)).await;
    let (file, _) = upload(&test_app, &token, Some(drafts)).await;

    let (_, top) = send(client.get(url(&test_app, "/folder/")), &token).await;
    assert_eq!(top["items"][0]["name"], "Docs");
    assert_eq!(top["items"].as_array().unwrap().len(), 1);
    let (_, inside) = send(
        client.get(url(&test_app, &format!("/file/?folder_id={drafts}"))),
        &token,
    )
    .await;
    assert_eq!(inside["items"][0]["id"], file);
    // Folder size counts files in nested folders too.
    assert!(inside["items"][0]["size"].as_u64().unwrap() > 0);
    assert_eq!(top["items"][0]["size"], inside["items"][0]["size"]);
    let (_, root_files) = send(client.get(url(&test_app, "/file/")), &token).await;
    assert_eq!(root_files["count"], 0);
    let (_, found) = send(client.get(url(&test_app, "/file/?name=note")), &token).await;
    assert_eq!(found["count"], 1);

    let (_, detail) = send(
        client.get(url(&test_app, &format!("/folder/{drafts}/"))),
        &token,
    )
    .await;
    let path: Vec<&str> = detail["path"]
        .as_array()
        .unwrap()
        .iter()
        .map(|folder| folder["name"].as_str().unwrap())
        .collect();
    assert_eq!(path, ["Docs", "Drafts"]);

    let (status, renamed) = send(
        client
            .patch(url(&test_app, &format!("/file/{file}/")))
            .json(&json!({"name": "final.txt"})),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["name"], "final.txt");
    let (status, _) = send(
        client
            .patch(url(&test_app, &format!("/folder/{docs}/")))
            .json(&json!({"name": "a/b"})),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send(
        client
            .post(url(&test_app, "/file/move/"))
            .json(&json!({"folder_ids": [docs], "target_id": drafts})),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = send(
        client
            .post(url(&test_app, "/file/move/"))
            .json(&json!({"file_ids": [file], "folder_ids": [drafts]})),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, top) = send(client.get(url(&test_app, "/folder/")), &token).await;
    assert_eq!(top["items"].as_array().unwrap().len(), 2);
    let (_, root_files) = send(client.get(url(&test_app, "/file/")), &token).await;
    assert_eq!(root_files["items"][0]["name"], "final.txt");
}

#[tokio::test]
async fn test_deleting_a_folder_removes_everything_inside() {
    let (test_app, token) = setup().await;
    let client = Client::new();
    let storage = test_app.storage.clone().unwrap();
    let docs = create_folder(&test_app, &token, "Docs", None).await;
    let drafts = create_folder(&test_app, &token, "Drafts", Some(docs)).await;
    let (file, key) = upload(&test_app, &token, Some(drafts)).await;
    let (kept, _) = upload(&test_app, &token, None).await;

    let (status, _) = send(
        client.delete(url(&test_app, &format!("/folder/{docs}/"))),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    assert!(storage.stat(&key).await.unwrap().is_none());
    let (status, _) = send(
        client.get(url(&test_app, &format!("/file/{file}/"))),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = send(
        client.get(url(&test_app, &format!("/folder/{drafts}/"))),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, rest) = send(client.get(url(&test_app, "/file/")), &token).await;
    assert_eq!(rest["items"][0]["id"], kept);
}
