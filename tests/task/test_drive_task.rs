use std::sync::{Arc, Mutex};
use uuid::Uuid;

use async_trait::async_trait;
use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use axum_toasty::{
    core::{
        r#async::{messaging::MessageProducer, progress::ProgressReporter},
        context::Context,
    },
    dto::drive_dto::DriveDirection,
    model::{drive_account::DriveAccount, folder::Folder, upload::Upload, user::User},
    repository::{drive_account_repository, folder_repository, upload_repository, user_repository},
    service::drive_service::{self, Credentials},
    task::drive_task::{DriveTransfer, transfer_drive},
    util::google::drive::DriveEndpoints,
};
use serde_json::{Value, json};

use crate::setup::{app::TestApp, fixture::login_normal_user};

#[derive(Default)]
struct RecordingProducer(Mutex<Vec<Value>>);

#[async_trait]
impl MessageProducer for RecordingProducer {
    async fn publish_event_json(&self, json: &str, _destination: Option<&str>) -> eyre::Result<()> {
        self.0.lock().unwrap().push(serde_json::from_str(json)?);
        Ok(())
    }
}

#[derive(Clone)]
struct MockFile {
    id: String,
    name: String,
    mime: String,
    parent: String,
    content: Vec<u8>,
    trashed: bool,
}

#[derive(Clone, Default)]
struct MockDrive {
    files: Arc<Mutex<Vec<MockFile>>>,
    sessions: Arc<Mutex<Vec<(String, String, String)>>>,
    base: Arc<Mutex<String>>,
}

impl MockDrive {
    fn add(&self, id: &str, name: &str, mime: &str, parent: &str, content: &[u8]) {
        self.files.lock().unwrap().push(MockFile {
            id: id.to_string(),
            name: name.to_string(),
            mime: mime.to_string(),
            parent: parent.to_string(),
            content: content.to_vec(),
            trashed: false,
        });
    }

    fn find(&self, name: &str) -> Option<MockFile> {
        self.files
            .lock()
            .unwrap()
            .iter()
            .find(|file| file.name == name)
            .cloned()
    }

    fn by_id(&self, id: &str) -> MockFile {
        self.files
            .lock()
            .unwrap()
            .iter()
            .find(|file| file.id == id)
            .cloned()
            .unwrap()
    }

    fn next_id(&self) -> String {
        format!("id{}", self.files.lock().unwrap().len() + 1)
    }
}

fn to_json(file: &MockFile) -> Value {
    let folder = file.mime == "application/vnd.google-apps.folder";
    json!({
        "id": file.id,
        "name": file.name,
        "mimeType": file.mime,
        "trashed": file.trashed,
        "size": (!folder).then(|| file.content.len().to_string()),
    })
}

async fn file(
    State(drive): State<MockDrive>,
    Path(id): Path<String>,
    Query(query): Query<Vec<(String, String)>>,
) -> Response {
    if id == "root" {
        return Json(json!({ "id": "root", "name": "My Drive", "mimeType": "application/vnd.google-apps.folder" })).into_response();
    }
    let Some(file) = drive
        .files
        .lock()
        .unwrap()
        .iter()
        .find(|f| f.id == id)
        .cloned()
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if query
        .iter()
        .any(|(key, value)| key == "alt" && value == "media")
    {
        return file.content.into_response();
    }
    Json(to_json(&file)).into_response()
}

async fn list(
    State(drive): State<MockDrive>,
    Query(query): Query<Vec<(String, String)>>,
) -> Json<Value> {
    let q = query
        .iter()
        .find(|(key, _)| key == "q")
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    let parent = q.split('\'').nth(1).unwrap_or_default().to_string();
    let files: Vec<Value> = drive
        .files
        .lock()
        .unwrap()
        .iter()
        .filter(|file| file.parent == parent && !file.trashed)
        .map(to_json)
        .collect();
    Json(json!({ "files": files }))
}

async fn create_folder(State(drive): State<MockDrive>, Json(body): Json<Value>) -> Json<Value> {
    let id = drive.next_id();
    drive.add(
        &id,
        body["name"].as_str().unwrap(),
        body["mimeType"].as_str().unwrap(),
        body["parents"][0].as_str().unwrap(),
        b"",
    );
    Json(to_json(&drive.by_id(&id)))
}

async fn start_upload(
    State(drive): State<MockDrive>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let mime = headers["x-upload-content-type"]
        .to_str()
        .unwrap()
        .to_string();
    let mut sessions = drive.sessions.lock().unwrap();
    sessions.push((
        body["name"].as_str().unwrap().to_string(),
        body["parents"][0].as_str().unwrap().to_string(),
        mime,
    ));
    let location = format!(
        "{}/session/{}",
        drive.base.lock().unwrap(),
        sessions.len() - 1
    );
    ([(header::LOCATION, location)], StatusCode::OK).into_response()
}

async fn finish_upload(
    State(drive): State<MockDrive>,
    Path(index): Path<usize>,
    body: Bytes,
) -> Json<Value> {
    let (name, parent, mime) = drive.sessions.lock().unwrap()[index].clone();
    let id = drive.next_id();
    drive.add(&id, &name, &mime, &parent, &body);
    Json(to_json(&drive.by_id(&id)))
}

async fn spawn_mock_drive(drive: MockDrive) -> DriveEndpoints {
    let router = Router::new()
        .route(
            "/token",
            post(|| async { Json(json!({ "access_token": "access" })) }),
        )
        .route("/api/files", get(list).post(create_folder))
        .route("/api/files/{id}", get(file))
        .route("/upload/files", post(start_upload))
        .route("/session/{index}", put(finish_upload))
        .with_state(drive.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    *drive.base.lock().unwrap() = base.clone();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    DriveEndpoints {
        token: format!("{base}/token"),
        revoke: format!("{base}/revoke"),
        api: format!("{base}/api"),
        upload: format!("{base}/upload"),
    }
}

async fn run_transfer(
    test_app: &TestApp,
    endpoints: &DriveEndpoints,
    transfer: DriveTransfer,
) -> Value {
    let producer = RecordingProducer::default();
    let reporter =
        ProgressReporter::new(&producer, None, "drive-task".to_string(), transfer.user_id);
    let credentials = Credentials {
        client_id: "id".to_string(),
        client_secret: "secret".to_string(),
    };
    transfer_drive(
        test_app.db.clone(),
        test_app.storage.as_ref().unwrap(),
        &producer,
        &reporter,
        endpoints,
        &credentials,
        transfer,
        "en",
    )
    .await
    .unwrap();
    let events = producer.0.lock().unwrap();
    events
        .iter()
        .rev()
        .find_map(result_of)
        .unwrap_or(Value::Null)
}

fn result_of(value: &Value) -> Option<Value> {
    match value {
        Value::Object(map) => map
            .get("result")
            .filter(|result| result.is_object())
            .cloned()
            .or_else(|| map.values().find_map(result_of)),
        Value::String(text) => serde_json::from_str::<Value>(text)
            .ok()
            .filter(|inner| inner.is_object())
            .and_then(|inner| result_of(&inner)),
        _ => None,
    }
}

async fn files_of(test_app: &TestApp, user_id: Uuid) -> Vec<Upload> {
    let context = Context::builder(test_app.begin_transaction().await).build();
    upload_repository::find_by_user(&context, user_id)
        .await
        .unwrap()
}

#[tokio::test]
async fn test_transfer_drive_copies_folders_both_ways() {
    let test_app = TestApp::spawn_app().await;
    let storage = test_app.storage.clone().unwrap();
    let drive = MockDrive::default();
    drive.add(
        "d1",
        "Docs",
        "application/vnd.google-apps.folder",
        "root",
        b"",
    );
    drive.add("f1", "a.txt", "text/plain", "d1", b"hello");
    drive.add(
        "g1",
        "Notes",
        "application/vnd.google-apps.document",
        "d1",
        b"",
    );
    drive.add(
        "d2",
        "Backup",
        "application/vnd.google-apps.folder",
        "root",
        b"",
    );
    let endpoints = spawn_mock_drive(drive.clone()).await;

    let mut context = Context::builder(test_app.begin_transaction().await).build();
    login_normal_user(&mut context).await;
    let user: User = user_repository::find_by_email(&context, "user@example.com")
        .await
        .unwrap()
        .unwrap();
    drive_account_repository::create(
        &context,
        DriveAccount {
            user_id: user.id,
            email: "user@gmail.com".to_string(),
            refresh_token: drive_service::seal_token("refresh").unwrap(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let photos = folder_repository::create(
        &context,
        Folder {
            user_id: user.id,
            name: "Photos".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    storage
        .write("file/p.txt", b"from app".to_vec(), "text/plain")
        .await
        .unwrap();
    upload_repository::create(
        &context,
        Upload {
            user_id: user.id,
            kind: "file".to_string(),
            object_key: "file/p.txt".to_string(),
            folder_id: Some(photos.id),
            name: Some("p.txt".to_string()),
            content_type: "text/plain".to_string(),
            size: 8,
            status: "attached".to_string(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    context.commit().await.unwrap();

    // A Drive folder lands as a subfolder of the app destination; Google Docs are left out.
    let from_drive = || DriveTransfer {
        user_id: user.id,
        direction: DriveDirection::FromDrive,
        drive_folder_id: Some("d1".to_string()),
        folder_id: Some(photos.id),
    };
    let summary = run_transfer(&test_app, &endpoints, from_drive()).await;
    assert_eq!(summary["copied"], 1);
    let context = Context::builder(test_app.begin_transaction().await).build();
    let folders = folder_repository::find_by_user(&context, user.id)
        .await
        .unwrap();
    context.commit().await.unwrap();
    let docs = folders.iter().find(|folder| folder.name == "Docs").unwrap();
    assert_eq!(docs.parent_id, Some(photos.id));
    let copied = files_of(&test_app, user.id)
        .await
        .into_iter()
        .find(|upload| upload.name.as_deref() == Some("a.txt"))
        .unwrap();
    assert_eq!(copied.folder_id, Some(docs.id));
    assert_eq!(storage.read(&copied.object_key).await.unwrap(), b"hello");

    // Running it again copies nothing new.
    let summary = run_transfer(&test_app, &endpoints, from_drive()).await;
    assert_eq!(summary["copied"], 0);
    assert_eq!(summary["existing"], 1);
    assert_eq!(files_of(&test_app, user.id).await.len(), 2);

    // An app folder goes up as a subfolder of the Drive destination, nested folders included.
    let summary = run_transfer(
        &test_app,
        &endpoints,
        DriveTransfer {
            user_id: user.id,
            direction: DriveDirection::ToDrive,
            drive_folder_id: Some("d2".to_string()),
            folder_id: Some(photos.id),
        },
    )
    .await;
    assert_eq!(summary["copied"], 2);
    let uploaded_photos = drive.find("Photos").unwrap();
    assert_eq!(uploaded_photos.parent, "d2");
    assert_eq!(drive.find("p.txt").unwrap().parent, uploaded_photos.id);
    assert_eq!(drive.find("p.txt").unwrap().content, b"from app");
    let docs_copies: Vec<MockFile> = drive
        .files
        .lock()
        .unwrap()
        .iter()
        .filter(|file| file.name == "Docs")
        .cloned()
        .collect();
    assert!(
        docs_copies
            .iter()
            .any(|file| file.parent == uploaded_photos.id)
    );
}
