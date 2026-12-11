//! A stand-in for Google's OAuth and Drive APIs, shared by every test through `GOOGLE_API_URL`.

use std::sync::LazyLock;

use axum::{Form, Json, Router, http::StatusCode, routing::get, routing::post};
use serde_json::{Value, json};

pub const DRIVE_EMAIL: &str = "drive@example.com";
pub const GOOGLE_EMAIL: &str = "google-user@example.com";
/// A refresh token the mock refuses, as Google does once access is revoked.
pub const REVOKED: &str = "revoked";

/// Base URL of the running mock.
pub static GOOGLE_API_URL: LazyLock<String> = LazyLock::new(|| {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    // Its own runtime, so it outlives each test's runtime.
    std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async move {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                axum::serve(listener, router()).await.unwrap();
            });
    });
    base
});

fn router() -> Router {
    Router::new()
        .route("/token", post(token))
        .route("/revoke", post(|| async { StatusCode::OK }))
        .route(
            "/userinfo",
            get(|| async {
                Json(json!({
                    "email": GOOGLE_EMAIL,
                    "email_verified": true,
                    "given_name": "Google",
                    "family_name": "User",
                    "picture": "https://example.com/avatar.png"
                }))
            }),
        )
        .route(
            "/drive/v3/about",
            get(|| async { Json(json!({ "user": { "emailAddress": DRIVE_EMAIL } })) }),
        )
        .route(
            "/drive/v3/files",
            get(|| async {
                Json(json!({ "files": [
                    { "id": "folder-1", "name": "Photos", "mimeType": "application/vnd.google-apps.folder" },
                    { "id": "doc-1", "name": "Notes", "mimeType": "application/vnd.google-apps.document" },
                    { "id": "file-1", "name": "song.mp3", "mimeType": "audio/mpeg", "size": "5" }
                ] }))
            }),
        )
}

async fn token(Form(form): Form<Vec<(String, String)>>) -> Result<Json<Value>, StatusCode> {
    let refresh = form
        .iter()
        .find(|(key, _)| key == "refresh_token")
        .map(|(_, value)| value.as_str());
    if refresh == Some(REVOKED) {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(Json(
        json!({ "access_token": "access", "refresh_token": "refresh" }),
    ))
}
