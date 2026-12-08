use std::time::Duration;

use axum_toasty::{config::setting::S3Setting, util::storage::Storage};

#[tokio::test]
async fn presign_upload_signs_s3_put_request() {
    let storage = Storage::s3(&S3Setting {
        endpoint: "https://account.r2.cloudflarestorage.com".to_string(),
        region: "auto".to_string(),
        bucket: "bucket".to_string(),
        access_key: "access".to_string(),
        secret_key: "secret".to_string(),
        public_url: "https://cdn.example.com".to_string(),
    })
    .unwrap();

    let upload = storage
        .presign_upload("avatar/1/a.png", "image/png", Duration::from_secs(600))
        .await
        .unwrap();

    assert_eq!(upload.method, "PUT");
    assert!(
        upload
            .url
            .starts_with("https://account.r2.cloudflarestorage.com/bucket/avatar/1/a.png?")
    );
    assert!(upload.url.contains("X-Amz-Signature="));
    assert_eq!(
        upload.headers.get("content-type").map(String::as_str),
        Some("image/png")
    );
    assert_eq!(
        storage.url_of("avatar/1/a.png"),
        "https://cdn.example.com/avatar/1/a.png"
    );
}

#[tokio::test]
async fn delete_many_removes_all_objects() {
    let storage = Storage::memory("https://cdn.example.com").unwrap();
    for key in ["file/1/a", "file/1/b"] {
        storage.operator().write(key, "x").await.unwrap();
    }

    storage
        .delete_many(["file/1/a".to_string(), "file/1/b".to_string()])
        .await;

    for key in ["file/1/a", "file/1/b"] {
        assert!(!storage.operator().exists(key).await.unwrap());
    }
}
