use axum_toasty::{
    constant::{UPLOAD_STATUS_ATTACHED, UploadKind},
    core::{context::Context, runbook},
    model::upload::Upload,
    repository::upload_repository,
    util::storage::Storage,
};
use uuid::Uuid;

use crate::setup::app::TestApp;

fn png() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(40, 30)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

#[tokio::test]
async fn generate_thumbnails_fills_in_missing_ones() {
    let test_app = TestApp::spawn_db_only().await;
    let storage = Storage::memory("http://storage.test").unwrap();
    storage
        .write("files/photo.png", png(), "image/png")
        .await
        .unwrap();
    let context = Context::builder(test_app.begin_transaction().await)
        .storage(storage)
        .build();
    for (key, name, content_type) in [
        ("files/photo.png", "photo.png", "image/png"),
        ("files/notes.bin", "notes.bin", "application/octet-stream"),
        ("files/missing.png", "missing.png", "image/png"),
    ] {
        upload_repository::create(
            &context,
            Upload {
                user_id: Uuid::from_u128(1),
                kind: UploadKind::File.as_ref().to_string(),
                object_key: key.to_string(),
                name: Some(name.to_string()),
                content_type: content_type.to_string(),
                status: UPLOAD_STATUS_ATTACHED.to_string(),
                size: 1,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    }

    let result = runbook::run_with_context(&test_app.setting, &context, "generate-thumbnails", &[])
        .await
        .unwrap();
    assert!(result.message.contains("Created 1 thumbnail"));
}
