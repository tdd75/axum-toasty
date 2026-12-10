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

async fn insert_tracks(test_app: &TestApp, names: &[&str]) -> Vec<i32> {
    let context = Context::builder(test_app.begin_transaction().await).build();
    let user = user_repository::find_by_email(&context, "user@example.com")
        .await
        .unwrap()
        .unwrap();
    let mut ids = Vec::new();
    for name in names {
        let upload = upload_repository::create(
            &context,
            Upload {
                user_id: user.id,
                kind: "file".to_string(),
                object_key: format!("file/{name}"),
                name: Some(name.to_string()),
                content_type: "audio/mpeg".to_string(),
                size: 1,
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

async fn get_state(client: &Client, url: &str, token: &str) -> Value {
    client
        .get(url)
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

fn names(state: &Value) -> Vec<&str> {
    state["queue"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn test_player_state_resumes_where_left() {
    let (test_app, token) = setup().await;
    let client = Client::new();
    let url = format!("http://{}/api/v1/player/", test_app.base_url);

    let empty = get_state(&client, &url, &token).await;
    assert_eq!(empty["queue"], json!([]));
    assert_eq!(empty["updated_at"], Value::Null);

    let ids = insert_tracks(&test_app, &["a.mp3", "b.mp3", "c.mp3"]).await;
    let response = client
        .put(&url)
        .bearer_auth(&token)
        .json(&json!({"queue": ids, "current": 2, "position": 42.5, "shuffle": true, "repeat": "one"}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let state = get_state(&client, &url, &token).await;
    assert_eq!(names(&state), ["a.mp3", "b.mp3", "c.mp3"]);
    assert_eq!(state["current"], 2);
    assert_eq!(state["position"], 42.5);
    assert_eq!(state["shuffle"], true);
    assert_eq!(state["repeat"], "one");
    assert!(state["queue"][0]["preview_url"].is_string());

    // Removing an earlier track keeps the current one and its position.
    let context = Context::builder(test_app.begin_transaction().await).build();
    let upload = upload_repository::find_by_id(&context, ids[0])
        .await
        .unwrap()
        .unwrap();
    upload_repository::delete(&context, upload).await.unwrap();
    context.commit().await.unwrap();

    let state = get_state(&client, &url, &token).await;
    assert_eq!(names(&state), ["b.mp3", "c.mp3"]);
    assert_eq!(state["current"], 1);
    assert_eq!(state["position"], 42.5);
}

#[tokio::test]
async fn test_player_state_rejects_out_of_range_track() {
    let (test_app, token) = setup().await;
    let response = Client::new()
        .put(format!("http://{}/api/v1/player/", test_app.base_url))
        .bearer_auth(&token)
        .json(
            &json!({"queue": [1], "current": 3, "position": 0, "shuffle": false, "repeat": "off"}),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_player_play_builds_queue_from_whole_library() {
    let (test_app, token) = setup().await;
    let client = Client::new();
    let url = format!("http://{}/api/v1/player/play/", test_app.base_url);
    let names_in: Vec<String> = (0..60).map(|i| format!("song{i:02}.mp3")).collect();
    let refs: Vec<&str> = names_in.iter().map(String::as_str).collect();
    let ids = insert_tracks(&test_app, &refs).await;

    let state: Value = client
        .post(&url)
        .bearer_auth(&token)
        .json(&json!({"media": "audio", "file_id": ids[42], "shuffle": true, "repeat": "all"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut played = names(&state);
    assert_eq!(state["current"], 0);
    assert_eq!(played[0], "song42.mp3");
    played.sort();
    assert_eq!(played, refs);

    // Another device picks up the same queue and play settings.
    let saved = get_state(
        &client,
        &format!("http://{}/api/v1/player/", test_app.base_url),
        &token,
    )
    .await;
    assert_eq!(saved["queue"], state["queue"]);
    assert_eq!(saved["shuffle"], true);
    assert_eq!(saved["repeat"], "all");

    let state: Value = client
        .post(&url)
        .bearer_auth(&token)
        .json(&json!({"media": "audio", "name": "song1", "file_id": ids[12], "shuffle": false, "repeat": "off"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(names(&state).len(), 10);
    assert_eq!(state["current"], 2);
    assert_eq!(state["shuffle"], false);
}
