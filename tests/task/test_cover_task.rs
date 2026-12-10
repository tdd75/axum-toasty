use std::{io::Cursor, sync::Mutex, time::Duration};

use async_trait::async_trait;
use axum::{Json, Router, extract::Query, routing::get};
use axum_toasty::{
    core::{
        r#async::{messaging::MessageProducer, progress::ProgressReporter},
        context::Context,
    },
    dto::file_dto::CoverScope,
    model::{upload::Upload, user::User},
    repository::{upload_repository, user_repository},
    task::cover_task::find_covers,
    util::cover_search::CoverSearch,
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

fn png() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbImage::from_pixel(8, 8, image::Rgb([200, 30, 30]))
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .unwrap();
    bytes
}

async fn spawn_mock_itunes() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let art = format!("{base}/art/100x100bb.png");
    let router = Router::new()
        .route(
            "/search",
            get(move |Query(query): Query<Vec<(String, String)>>| {
                let art = art.clone();
                async move {
                    let term = query
                        .iter()
                        .find(|(key, _)| key == "term")
                        .map(|(_, value)| value.clone())
                        .unwrap_or_default();
                    let results = if term.contains("Lạc Trôi") {
                        json!([
                            {"trackName": "Lạc Trôi (Remix)", "artistName": "Someone Else", "artworkUrl100": "http://wrong"},
                            {"trackName": "Lạc Trôi", "artistName": "Sơn Tùng M-TP", "artworkUrl100": art}
                        ])
                    } else {
                        json!([{"trackName": "Something Else", "artistName": "Nobody", "artworkUrl100": "http://wrong"}])
                    };
                    Json(json!({ "results": results }))
                }
            }),
        )
        .route("/art/600x600bb.png", get(|| async { png() }));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("{base}/search")
}

#[tokio::test]
async fn test_find_covers_picks_the_matching_song_in_list_order() {
    let test_app = TestApp::spawn_app().await;
    let storage = test_app.storage.clone().unwrap();
    let mut context = Context::builder(test_app.begin_transaction().await).build();
    login_normal_user(&mut context).await;
    let user: User = user_repository::find_by_email(&context, "user@example.com")
        .await
        .unwrap()
        .unwrap();
    let mut songs = Vec::new();
    // Created out of name order: the task still goes through them A to Z.
    for name in ["untitled track.mp3", "Sơn Tùng M-TP - Lạc Trôi.mp3"] {
        let key = format!("file/{name}");
        storage
            .write(&key, b"not really audio".to_vec(), "audio/mpeg")
            .await
            .unwrap();
        songs.push(
            upload_repository::create(
                &context,
                Upload {
                    user_id: user.id,
                    kind: "file".to_string(),
                    object_key: key,
                    name: Some(name.to_string()),
                    content_type: "audio/mpeg".to_string(),
                    size: 16,
                    status: "attached".to_string(),
                    ..Default::default()
                },
            )
            .await
            .unwrap(),
        );
    }
    context.commit().await.unwrap();

    let producer = RecordingProducer::default();
    let reporter = ProgressReporter::new(&producer, None, "cover-task".to_string(), user.id);
    let search = CoverSearch::new(&spawn_mock_itunes().await, Duration::ZERO);
    find_covers(
        test_app.db.clone(),
        &storage,
        &reporter,
        &search,
        user.id,
        CoverScope::Missing,
        &[],
        "en",
    )
    .await
    .unwrap();

    let context = Context::builder(test_app.begin_transaction().await).build();
    let matched = upload_repository::find_by_id(&context, songs[1].id)
        .await
        .unwrap()
        .unwrap();
    let key = matched.thumbnail_key.expect("cover saved");
    assert!(!storage.read(&key).await.unwrap().is_empty());
    let unmatched = upload_repository::find_by_id(&context, songs[0].id)
        .await
        .unwrap()
        .unwrap();
    assert!(unmatched.thumbnail_key.is_none());
    let messages = producer.0.lock().unwrap().clone();
    // messages[0] is "started"; the first song done is the one listed first.
    assert_eq!(
        messages[1]["data"]["result"]["file"]["id"].as_i64(),
        Some(songs[1].id as i64)
    );
    assert!(
        messages
            .last()
            .unwrap()
            .to_string()
            .contains("1 covers added, 1 not found")
    );
}
