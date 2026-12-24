use std::sync::Mutex;
use uuid::Uuid;

use async_trait::async_trait;
use axum_toasty::{
    core::{
        r#async::{messaging::MessageProducer, progress::ProgressReporter},
        context::Context,
    },
    model::upload::Upload,
    repository::upload_repository,
    task::file_task::{export_files, generate_thumbnail},
};
use serde_json::Value;

use crate::setup::app::TestApp;

#[derive(Default)]
struct RecordingProducer(Mutex<Vec<Value>>);

#[async_trait]
impl MessageProducer for RecordingProducer {
    async fn publish_event_json(&self, json: &str, _destination: Option<&str>) -> eyre::Result<()> {
        self.0.lock().unwrap().push(serde_json::from_str(json)?);
        Ok(())
    }
}

#[tokio::test]
async fn test_export_files_zips_and_reports_progress() {
    let test_app = TestApp::spawn_app().await;
    let storage = test_app.storage.clone().unwrap();
    let context = Context::builder(test_app.begin_transaction().await).build();
    let mut ids = Vec::new();
    for (name, content_type) in [
        ("a.txt", "text/plain"),
        ("photo.jpg", "image/jpeg"),
        ("skipped.txt", "text/plain"),
    ] {
        let key = format!("file/7/{name}");
        storage
            .write(&key, b"data".to_vec(), content_type)
            .await
            .unwrap();
        let upload = upload_repository::create(
            &context,
            Upload {
                user_id: Uuid::from_u128(7),
                kind: "file".to_string(),
                object_key: key,
                name: Some(name.to_string()),
                content_type: content_type.to_string(),
                // Above the prefetch limit, so the photo is streamed instead.
                size: if name == "photo.jpg" {
                    9 * 1024 * 1024
                } else {
                    4
                },
                status: "attached".to_string(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        ids.push(upload.id);
    }
    upload_repository::create(
        &context,
        Upload {
            user_id: Uuid::from_u128(7),
            kind: "export".to_string(),
            object_key: "export/00000000-0000-0000-0000-000000000007/task-1.zip".to_string(),
            name: Some("Music.zip".to_string()),
            content_type: "application/zip".to_string(),
            status: "exporting".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();

    let producer = RecordingProducer::default();
    let reporter = ProgressReporter::new(&producer, None, "task-1".to_string(), Uuid::from_u128(7));
    export_files(
        test_app.db.clone(),
        &storage,
        &producer,
        &reporter,
        "task-1",
        Uuid::from_u128(7),
        &ids[..2],
        "en",
    )
    .await
    .unwrap();

    let events = producer.0.into_inner().unwrap();
    let percents: Vec<_> = events
        .iter()
        .map(|e| e["data"]["percent"].clone())
        .collect();
    assert_eq!(percents, [0, 49, 99, 100]);
    let last = &events.last().unwrap()["data"];
    assert_eq!(last["status"], "completed");
    assert_eq!(last["result"]["name"], "Music.zip");
    assert!(
        last["result"]["download_url"]
            .as_str()
            .unwrap()
            .ends_with("export/00000000-0000-0000-0000-000000000007/task-1.zip")
    );
    let bytes = storage
        .read("export/00000000-0000-0000-0000-000000000007/task-1.zip")
        .await
        .unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let text = archive.by_name("a.txt").unwrap().compression();
    assert_eq!(text, zip::CompressionMethod::Deflated);
    let mut photo = archive.by_name("photo.jpg").unwrap();
    assert_eq!(photo.compression(), zip::CompressionMethod::Stored);
    let mut content = String::new();
    std::io::Read::read_to_string(&mut photo, &mut content).unwrap();
    assert_eq!(content, "data");
}

#[tokio::test]
async fn test_export_files_waits_behind_two_running_exports() {
    let test_app = TestApp::spawn_app().await;
    let storage = test_app.storage.clone().unwrap();
    let context = Context::builder(test_app.begin_transaction().await).build();
    for task_id in ["task-1", "task-2", "task-3"] {
        upload_repository::create(
            &context,
            Upload {
                user_id: Uuid::from_u128(7),
                kind: "export".to_string(),
                object_key: format!("export/00000000-0000-0000-0000-000000000007/{task_id}.zip"),
                content_type: "application/zip".to_string(),
                status: "exporting".to_string(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    }
    context.commit().await.unwrap();

    let producer = RecordingProducer::default();
    let reporter = ProgressReporter::new(&producer, None, "task-3".to_string(), Uuid::from_u128(7));
    export_files(
        test_app.db.clone(),
        &storage,
        &producer,
        &reporter,
        "task-3",
        Uuid::from_u128(7),
        &[Uuid::from_u128(1)],
        "en",
    )
    .await
    .unwrap();

    let events = producer.0.into_inner().unwrap();
    assert_eq!(events[0]["data"]["status"], "running");
    assert_eq!(events[1]["task"]["type"], "ExportFiles");
    assert!(
        storage
            .stat("export/00000000-0000-0000-0000-000000000007/task-3.zip")
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn test_export_files_stops_when_cancelled() {
    let test_app = TestApp::spawn_app().await;
    let storage = test_app.storage.clone().unwrap();
    let context = Context::builder(test_app.begin_transaction().await).build();
    upload_repository::create(
        &context,
        Upload {
            user_id: Uuid::from_u128(7),
            kind: "export".to_string(),
            object_key: "export/00000000-0000-0000-0000-000000000007/task-1.zip".to_string(),
            content_type: "application/zip".to_string(),
            status: "cancelled".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();

    let producer = RecordingProducer::default();
    let reporter = ProgressReporter::new(&producer, None, "task-1".to_string(), Uuid::from_u128(7));
    export_files(
        test_app.db.clone(),
        &storage,
        &producer,
        &reporter,
        "task-1",
        Uuid::from_u128(7),
        &[Uuid::from_u128(1)],
        "en",
    )
    .await
    .unwrap();

    let events = producer.0.into_inner().unwrap();
    assert_eq!(events.last().unwrap()["data"]["status"], "failed");
    assert_eq!(
        events.last().unwrap()["data"]["message"],
        "Export cancelled"
    );
    let context = Context::builder(test_app.begin_transaction().await).build();
    let upload = upload_repository::find_by_object_key(
        &context,
        "export/00000000-0000-0000-0000-000000000007/task-1.zip",
    )
    .await
    .unwrap();
    assert!(upload.is_none());
}

#[tokio::test]
async fn test_generate_thumbnail_stores_small_image() {
    let test_app = TestApp::spawn_app().await;
    let storage = test_app.storage.clone().unwrap();
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(800, 400)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    storage
        .write("file/7/photo.png", png.into_inner(), "image/png")
        .await
        .unwrap();
    let context = Context::builder(test_app.begin_transaction().await).build();
    let upload = upload_repository::create(
        &context,
        Upload {
            user_id: Uuid::from_u128(7),
            kind: "file".to_string(),
            object_key: "file/7/photo.png".to_string(),
            content_type: "image/png".to_string(),
            size: 1,
            status: "attached".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();

    generate_thumbnail(test_app.db.clone(), &storage, upload.id)
        .await
        .unwrap();

    let thumbnail = storage.read("thumb/file/7/photo.png.jpg").await.unwrap();
    let thumbnail = image::load_from_memory(&thumbnail).unwrap();
    assert_eq!((thumbnail.width(), thumbnail.height()), (320, 160));
    let context = Context::builder(test_app.begin_transaction().await).build();
    let upload = upload_repository::find_by_id(&context, upload.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        upload.thumbnail_key.as_deref(),
        Some("thumb/file/7/photo.png.jpg")
    );
}
