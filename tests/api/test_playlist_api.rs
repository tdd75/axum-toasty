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

struct Api {
    client: Client,
    base: String,
    token: String,
}

impl Api {
    async fn send(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = self
            .client
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(&self.token);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.unwrap();
        let status = response.status();
        (status, response.json().await.unwrap_or(Value::Null))
    }
}

fn names(list: &Value) -> Vec<&str> {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn test_like_and_playlist_tracks() {
    let (test_app, token) = setup().await;
    let ids = insert_tracks(&test_app, &["a.mp3", "b.mp3", "c.mp3"]).await;
    let api = Api {
        client: Client::new(),
        base: format!("http://{}/api/v1", test_app.base_url),
        token,
    };
    use reqwest::Method;

    // Every user starts with an empty liked playlist.
    let (_, list) = api.send(Method::GET, "/playlist/", None).await;
    assert_eq!(list["items"][0]["kind"], "liked");
    assert_eq!(list["items"][0]["track_count"], 0);
    let liked_id = list["items"][0]["id"].as_i64().unwrap();

    for id in [ids[0], ids[2]] {
        let (status, _) = api.send(Method::PUT, &format!("/like/{id}/"), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let (_, likes) = api.send(Method::GET, "/like/", None).await;
    assert_eq!(likes["file_ids"], json!([ids[2], ids[0]]));
    let (_, tracks) = api
        .send(Method::GET, &format!("/playlist/{liked_id}/track/"), None)
        .await;
    assert_eq!(names(&tracks), ["c.mp3", "a.mp3"]);
    let (status, _) = api
        .send(Method::DELETE, &format!("/playlist/{liked_id}/"), None)
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, playlist) = api
        .send(Method::POST, "/playlist/", Some(json!({"name": " Chill "})))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(playlist["name"], "Chill");
    let path = format!("/playlist/{}", playlist["id"]);
    let (_, playlist) = api
        .send(
            Method::POST,
            &format!("{path}/track/"),
            Some(json!({"file_ids": [ids[1], ids[0], ids[1]]})),
        )
        .await;
    assert_eq!(playlist["track_count"], 2);
    let (_, tracks) = api.send(Method::GET, &format!("{path}/track/"), None).await;
    assert_eq!(names(&tracks), ["b.mp3", "a.mp3"]);

    // Playing the playlist queues only its tracks, shuffled on the server.
    let (_, state) = api
        .send(
            Method::POST,
            "/player/play/",
            Some(json!({"media": "audio", "playlist_id": playlist["id"], "shuffle": true, "repeat": "all"})),
        )
        .await;
    let mut queued = names(&json!({"items": state["queue"]}))
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
    queued.sort();
    assert_eq!(queued, ["a.mp3", "b.mp3"]);

    let (status, _) = api
        .send(Method::DELETE, &format!("{path}/track/{}/", ids[1]), None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, renamed) = api
        .send(
            Method::PUT,
            &format!("{path}/"),
            Some(json!({"name": "Focus"})),
        )
        .await;
    assert_eq!(renamed["name"], "Focus");
    assert_eq!(renamed["track_count"], 1);

    // A deleted file drops out of every playlist.
    let context = Context::builder(test_app.begin_transaction().await).build();
    let upload = upload_repository::find_by_id(&context, ids[0])
        .await
        .unwrap()
        .unwrap();
    upload_repository::delete(&context, upload).await.unwrap();
    context.commit().await.unwrap();
    let (_, likes) = api.send(Method::GET, "/like/", None).await;
    assert_eq!(likes["file_ids"], json!([ids[2]]));
    let (_, list) = api.send(Method::GET, "/playlist/", None).await;
    assert_eq!(list["items"][1]["track_count"], 0);

    let (status, _) = api.send(Method::DELETE, &format!("{path}/"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn test_shelves_are_listed_apart_from_playlists() {
    let (test_app, token) = setup().await;
    let ids = insert_tracks(&test_app, &["book.epub"]).await;
    let api = Api {
        client: Client::new(),
        base: format!("http://{}/api/v1", test_app.base_url),
        token,
    };
    use reqwest::Method;

    let (status, shelf) = api
        .send(
            Method::POST,
            "/playlist/",
            Some(json!({"name": "To read", "kind": "shelf"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(shelf["kind"], "shelf");
    let (_, shelf) = api
        .send(
            Method::POST,
            &format!("/playlist/{}/track/", shelf["id"]),
            Some(json!({"file_ids": [ids[0]]})),
        )
        .await;
    assert_eq!(shelf["track_count"], 1);

    let (_, shelves) = api.send(Method::GET, "/playlist/?kind=shelf", None).await;
    assert_eq!(names(&shelves), ["To read"]);
    assert_eq!(shelves["items"][0]["recent"][0]["name"], "book.epub");
    let (_, playlists) = api.send(Method::GET, "/playlist/", None).await;
    assert!(
        playlists["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|playlist| playlist["kind"] != "shelf")
    );
}

#[tokio::test]
async fn test_albums_and_collections_are_listed_by_kind() {
    let (test_app, token) = setup().await;
    let api = Api {
        client: Client::new(),
        base: format!("http://{}/api/v1", test_app.base_url),
        token,
    };
    use reqwest::Method;

    for (name, kind) in [("Trip", "album"), ("Series", "collection")] {
        let (status, created) = api
            .send(
                Method::POST,
                "/playlist/",
                Some(json!({"name": name, "kind": kind})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(created["kind"], kind);
    }
    let (_, albums) = api.send(Method::GET, "/playlist/?kind=album", None).await;
    assert_eq!(names(&albums), ["Trip"]);
    let (_, collections) = api
        .send(Method::GET, "/playlist/?kind=collection", None)
        .await;
    assert_eq!(names(&collections), ["Series"]);
}

#[tokio::test]
async fn test_playlist_details_unlike_and_invalid_input() {
    let (test_app, token) = setup().await;
    let ids = insert_tracks(&test_app, &["a.mp3"]).await;
    let api = Api {
        client: Client::new(),
        base: format!("http://{}/api/v1", test_app.base_url),
        token,
    };
    use reqwest::Method;

    let (_, created) = api
        .send(Method::POST, "/playlist/", Some(json!({"name": "Mix"})))
        .await;
    let (status, found) = api
        .send(Method::GET, &format!("/playlist/{}/", created["id"]), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found["name"], "Mix");
    let (status, _) = api.send(Method::GET, "/playlist/9999/", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = api
        .send(Method::POST, "/playlist/", Some(json!({"name": "  "})))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let too_many: Vec<i32> = (1..=501).collect();
    let (status, _) = api
        .send(
            Method::POST,
            &format!("/playlist/{}/track/", created["id"]),
            Some(json!({"file_ids": too_many})),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let like = format!("/like/{}/", ids[0]);
    api.send(Method::PUT, &like, None).await;
    let (status, _) = api.send(Method::DELETE, &like, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, liked) = api.send(Method::GET, "/like/", None).await;
    assert_eq!(liked["file_ids"], json!([]));
}
