use axum_toasty::{
    core::context::Context,
    model::upload::Upload,
    repository::{upload_repository, user_repository},
};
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

#[tokio::test]
async fn test_file_upload_list_download_delete() {
    let (test_app, token) = setup().await;
    let client = Client::new();
    let storage = test_app.storage.clone().unwrap();

    let presigned: Value = client
        .post(url(&test_app, "/upload/presign/"))
        .bearer_auth(&token)
        .json(&json!({"kind": "file", "content_type": "text/plain", "size": 5, "file_name": "báo cáo.txt"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let key = storage
        .key_of(presigned["upload_url"].as_str().unwrap())
        .unwrap();
    assert!(key.ends_with(".txt"));
    storage
        .write(&key, b"hello".to_vec(), "text/plain")
        .await
        .unwrap();

    let response = client
        .post(url(&test_app, "/file/"))
        .bearer_auth(&token)
        .json(&json!({"upload_id": presigned["upload_id"]}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    let file: Value = response.json().await.unwrap();
    assert_eq!(file["name"], "báo cáo.txt");
    let file_url = url(&test_app, &format!("/file/{}/", file["id"]));

    let list: Value = client
        .get(url(&test_app, "/file/"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["count"], 1);
    assert!(
        list["items"][0]["preview_url"]
            .as_str()
            .unwrap()
            .ends_with(&key)
    );

    let detail: Value = client
        .get(&file_url)
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(detail["download_url"].as_str().unwrap().ends_with(&key));

    let response = client
        .delete(&file_url)
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(storage.stat(&key).await.unwrap().is_none());

    let response = client
        .get(&file_url)
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_file_export_requires_task_queue() {
    let (test_app, token) = setup().await;

    let response = Client::new()
        .post(url(&test_app, "/file/export/"))
        .bearer_auth(&token)
        .json(&json!({"ids": [1]}))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn test_file_export_rejects_when_queue_is_full() {
    let (test_app, token) = setup().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let user = user_repository::find_by_email(&context, "user@example.com")
        .await
        .unwrap()
        .unwrap();
    for index in 0..5 {
        upload_repository::create(
            &context,
            Upload {
                user_id: user.id,
                kind: "export".to_string(),
                object_key: format!("export/queued-{index}.zip"),
                content_type: "application/zip".to_string(),
                status: "exporting".to_string(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    }
    context.commit().await.unwrap();

    let response = Client::new()
        .post(url(&test_app, "/file/export/"))
        .bearer_auth(&token)
        .json(&json!({"ids": [1]}))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn test_file_export_cancel() {
    let (test_app, token) = setup().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let user = user_repository::find_by_email(&context, "user@example.com")
        .await
        .unwrap()
        .unwrap();
    let key = format!("export/{}/task-1.zip", user.id);
    upload_repository::create(
        &context,
        Upload {
            user_id: user.id,
            kind: "export".to_string(),
            object_key: key.clone(),
            content_type: "application/zip".to_string(),
            status: "exporting".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();
    let client = Client::new();

    let response = client
        .delete(url(&test_app, "/file/export/task-1/"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let context = Context::builder(test_app.begin_transaction().await).build();
    let upload = upload_repository::find_by_object_key(&context, &key)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(upload.status, "cancelled");
    context.commit().await.unwrap();

    let storage = test_app.storage.clone().unwrap();
    let zip_key = format!("export/{}/task-2.zip", user.id);
    storage
        .write(&zip_key, b"zip".to_vec(), "application/zip")
        .await
        .unwrap();
    let context = Context::builder(test_app.begin_transaction().await).build();
    upload_repository::create(
        &context,
        Upload {
            user_id: user.id,
            kind: "export".to_string(),
            object_key: zip_key.clone(),
            content_type: "application/zip".to_string(),
            status: "pending".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();
    let response = client
        .delete(url(&test_app, "/file/export/task-2/"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(storage.read(&zip_key).await.is_err());
    let context = Context::builder(test_app.begin_transaction().await).build();
    assert!(
        upload_repository::find_by_object_key(&context, &zip_key)
            .await
            .unwrap()
            .is_none()
    );
    context.commit().await.unwrap();

    let response = client
        .delete(url(&test_app, "/file/export/unknown/"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_presign_rejects_uploads_over_quota() {
    let (test_app, token) = setup().await;
    let context = Context::builder(test_app.begin_transaction().await).build();
    let user = user_repository::find_by_email(&context, "user@example.com")
        .await
        .unwrap()
        .unwrap();
    upload_repository::create(
        &context,
        Upload {
            user_id: user.id,
            kind: "file".to_string(),
            object_key: "file/big.bin".to_string(),
            content_type: "application/octet-stream".to_string(),
            size: 2 * 1024 * 1024 * 1024 - 10,
            status: "attached".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();
    let client = Client::new();

    let response = client
        .post(url(&test_app, "/upload/presign/"))
        .bearer_auth(&token)
        .json(&json!({"kind": "file", "content_type": "text/plain", "size": 11, "file_name": "a.txt"}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let list: Value = client
        .get(url(&test_app, "/file/"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["used_bytes"], 2u64 * 1024 * 1024 * 1024 - 10);
    assert_eq!(list["quota_bytes"], 2u64 * 1024 * 1024 * 1024);
}

async fn insert_files(test_app: &TestApp, files: &[(&str, i64)]) -> Vec<i32> {
    let context = Context::builder(test_app.begin_transaction().await).build();
    let user = user_repository::find_by_email(&context, "user@example.com")
        .await
        .unwrap()
        .unwrap();
    let mut ids = Vec::new();
    for (name, size) in files {
        let upload = upload_repository::create(
            &context,
            Upload {
                user_id: user.id,
                kind: "file".to_string(),
                object_key: format!("file/{name}"),
                name: Some(name.to_string()),
                content_type: match name.rsplit('.').next() {
                    Some("mp3") => "audio/mpeg",
                    Some("mp4") => "video/mp4",
                    Some("png") => "image/png",
                    Some("pdf") => "application/pdf",
                    _ => "text/plain",
                }
                .to_string(),
                size: *size,
                status: "attached".to_string(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        ids.push(upload.id);
    }
    context.commit().await.unwrap();
    ids
}

async fn names(client: &Client, test_app: &TestApp, token: &str, query: &str) -> Vec<String> {
    let list: Value = client
        .get(url(test_app, &format!("/file/{query}")))
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn test_file_search_order_by() {
    let (test_app, token) = setup().await;
    insert_files(&test_app, &[("a.txt", 30), ("b.txt", 10), ("c.txt", 20)]).await;
    let client = Client::new();

    assert_eq!(
        names(&client, &test_app, &token, "").await,
        ["c.txt", "b.txt", "a.txt"]
    );
    assert_eq!(
        names(&client, &test_app, &token, "?order_by=size").await,
        ["b.txt", "c.txt", "a.txt"]
    );
    assert_eq!(
        names(&client, &test_app, &token, "?order_by=name").await,
        ["a.txt", "b.txt", "c.txt"]
    );
}

#[tokio::test]
async fn test_file_search_by_name() {
    let (test_app, token) = setup().await;
    insert_files(
        &test_app,
        &[("Report_1.pdf", 1), ("report-1.txt", 1), ("photo.png", 1)],
    )
    .await;
    let client = Client::new();

    assert_eq!(
        names(&client, &test_app, &token, "?name=REPORT").await,
        ["report-1.txt", "Report_1.pdf"]
    );
    // `_` is matched literally, not as a wildcard.
    assert_eq!(
        names(&client, &test_app, &token, "?name=t_1").await,
        ["Report_1.pdf"]
    );
}

#[tokio::test]
async fn test_file_search_by_extension() {
    let (test_app, token) = setup().await;
    insert_files(
        &test_app,
        &[("a.PDF", 1), ("b.pdf", 1), ("c.txt", 1), ("pdf", 1)],
    )
    .await;
    let client = Client::new();

    assert_eq!(
        names(&client, &test_app, &token, "?ext=pdf").await,
        ["b.pdf", "a.PDF"]
    );
    assert_eq!(
        names(&client, &test_app, &token, "?ext=pdf,txt").await,
        ["c.txt", "b.pdf", "a.PDF"]
    );
    let list: Value = client
        .get(url(&test_app, "/file/"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["extensions"], serde_json::json!(["pdf", "txt"]));
}

#[tokio::test]
async fn test_file_search_by_media() {
    let (test_app, token) = setup().await;
    insert_files(
        &test_app,
        &[("song.mp3", 1), ("clip.mp4", 1), ("note.txt", 1)],
    )
    .await;
    let client = Client::new();

    assert_eq!(
        names(&client, &test_app, &token, "?media=audio").await,
        ["song.mp3"]
    );
    assert_eq!(
        names(&client, &test_app, &token, "?media=video").await,
        ["clip.mp4"]
    );
}

#[tokio::test]
async fn test_file_search_images_and_documents() {
    let (test_app, token) = setup().await;
    insert_files(
        &test_app,
        &[
            ("photo.png", 1),
            ("report.pdf", 1),
            ("note.txt", 1),
            ("song.mp3", 1),
        ],
    )
    .await;
    let client = Client::new();

    assert_eq!(
        names(&client, &test_app, &token, "?media=image").await,
        ["photo.png"]
    );
    let mut documents = names(&client, &test_app, &token, "?media=document").await;
    documents.sort();
    assert_eq!(documents, ["note.txt", "report.pdf"]);
}

fn png() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(4, 4)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

#[tokio::test]
async fn test_file_cover_from_library_and_device() {
    let (test_app, token) = setup().await;
    let client = Client::new();
    let storage = test_app.storage.clone().unwrap();
    let ids = insert_files(&test_app, &[("song.mp3", 1), ("photo.png", 1)]).await;
    storage
        .write("file/photo.png", png(), "image/png")
        .await
        .unwrap();
    let cover_url = url(&test_app, &format!("/file/{}/cover/", ids[0]));

    let response = client
        .put(&cover_url)
        .bearer_auth(&token)
        .json(&json!({"file_id": ids[1]}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let song: Value = response.json().await.unwrap();
    let first_cover = song["thumbnail_url"].as_str().unwrap().to_string();

    let presigned: Value = client
        .post(url(&test_app, "/upload/presign/"))
        .bearer_auth(&token)
        .json(&json!({"kind": "cover", "content_type": "image/png", "size": png().len(), "file_name": "cover.png"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let key = storage
        .key_of(presigned["upload_url"].as_str().unwrap())
        .unwrap();
    storage.write(&key, png(), "image/png").await.unwrap();

    let song: Value = client
        .put(&cover_url)
        .bearer_auth(&token)
        .json(&json!({"upload_id": presigned["upload_id"]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_ne!(song["thumbnail_url"].as_str().unwrap(), first_cover);
    // The uploaded picture only feeds the cover and is not kept.
    assert!(storage.stat(&key).await.unwrap().is_none());

    let response = client
        .put(&cover_url)
        .bearer_auth(&token)
        .json(&json!({"file_id": ids[0]}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_file_search_matches_decomposed_accents() {
    let (test_app, token) = setup().await;
    // macOS sends names with decomposed accents (NFD); searches arrive composed (NFC).
    insert_files(&test_app, &[("Người thương.mp3", 1), ("other.mp3", 1)]).await;
    let client = Client::new();

    assert_eq!(
        names(&client, &test_app, &token, "?name=thương").await,
        ["Người thương.mp3"]
    );
}

#[tokio::test]
async fn test_file_share_link() {
    let (test_app, token) = setup().await;
    let id = insert_files(&test_app, &[("shared.txt", 5)]).await[0];
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let share_url = url(&test_app, &format!("/file/{id}/share/"));

    let file: Value = client
        .post(&share_url)
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let share_token = file["share_token"].as_str().unwrap().to_string();
    let again: Value = client
        .post(&share_url)
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(again["share_token"], share_token);

    let public_url = url(&test_app, &format!("/share/{share_token}/"));
    let response = client.get(&public_url).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
    assert!(
        response.headers()["location"]
            .to_str()
            .unwrap()
            .ends_with("file/shared.txt")
    );

    let response = client
        .delete(&share_url)
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = client.get(&public_url).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

async fn upload_named(client: &Client, test_app: &TestApp, token: &str, body: Value) -> Value {
    let storage = test_app.storage.clone().unwrap();
    let presigned: Value = client
        .post(url(test_app, "/upload/presign/"))
        .bearer_auth(token)
        .json(
            &json!({"kind": "file", "content_type": "text/plain", "size": 2, "file_name": "a.txt"}),
        )
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let key = storage
        .key_of(presigned["upload_url"].as_str().unwrap())
        .unwrap();
    storage
        .write(&key, b"hi".to_vec(), "text/plain")
        .await
        .unwrap();
    let mut body = body;
    body["upload_id"] = presigned["upload_id"].clone();
    let response = client
        .post(url(test_app, "/file/"))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    response.json().await.unwrap()
}

#[tokio::test]
async fn test_file_name_conflicts() {
    let (test_app, token) = setup().await;
    let client = Client::new();

    let first = upload_named(&client, &test_app, &token, json!({})).await;
    let conflicts: Value = client
        .post(url(&test_app, "/file/conflicts/"))
        .bearer_auth(&token)
        .json(&json!({"names": ["a.txt", "b.txt"]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(conflicts["names"], json!(["a.txt"]));

    let kept = upload_named(
        &client,
        &test_app,
        &token,
        json!({"on_conflict": "keep_both"}),
    )
    .await;
    assert_eq!(kept["name"], "a (1).txt");

    let replaced = upload_named(
        &client,
        &test_app,
        &token,
        json!({"on_conflict": "replace"}),
    )
    .await;
    assert_eq!(replaced["name"], "a.txt");
    let names = names(&client, &test_app, &token, "?order_by=name").await;
    assert_eq!(names, vec!["a (1).txt", "a.txt"]);
    let old = client
        .get(url(&test_app, &format!("/file/{}/", first["id"])))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(old.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_find_file_cover_needs_songs_and_a_task_queue() {
    let (test_app, token) = setup().await;
    let client = Client::new();

    let empty = client
        .post(url(&test_app, "/file/cover/find/"))
        .bearer_auth(&token)
        .json(&json!({"scope": "selected"}))
        .send()
        .await
        .unwrap();
    assert_eq!(empty.status(), StatusCode::BAD_REQUEST);

    let missing = client
        .post(url(&test_app, "/file/cover/find/"))
        .bearer_auth(&token)
        .json(&json!({"scope": "missing"}))
        .send()
        .await
        .unwrap();
    assert!(
        missing.status() == StatusCode::ACCEPTED
            || missing.status() == StatusCode::SERVICE_UNAVAILABLE
    );
}
