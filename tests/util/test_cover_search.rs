use axum::{Json, Router, routing::get};
use axum_toasty::util::cover_search::{CoverSearch, track_info};
use serde_json::json;
use std::time::Duration;

#[test]
fn test_track_info_reads_messy_file_names() {
    let info = track_info(None, "Ái La La_Hải Nam_-6293284.mp3");
    assert_eq!(info.title, "Hải Nam");
    assert_eq!(info.artist.as_deref(), Some("Ái La La"));

    let info = track_info(None, "9277 (Thích Hôn) - Bắc Đảo Thi _ Nhạc Tik tok.mp3");
    assert_eq!(info.title, "Bắc Đảo Thi");
    assert_eq!(info.artist.as_deref(), Some("9277 (Thích Hôn)"));

    let info = track_info(
        None,
        "Ác Ma Đến Từ Thiên Đường (Remix) Bài Hát Được Yêu Thích Trên TikTok.mp3",
    );
    assert_eq!(info.title, "Ác Ma Đến Từ Thiên Đường (Remix)");
    assert_eq!(info.artist, None);

    let info = track_info(
        None,
        "Bệnh Đa Nghi - Nhậm Nhiên _ 疑心病 - 任然 _ Nhạc Tiktok.mp3",
    );
    assert_eq!(info.title, "疑心病");
    assert_eq!(info.artist.as_deref(), Some("任然"));

    let info = track_info(None, "Untitled.mp3");
    assert_eq!(info.title, "Untitled");
    assert_eq!(info.artist, None);
}

#[tokio::test]
async fn test_find_matches_title_first_file_names() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let router = Router::new().route(
        "/search",
        get(|| async {
            Json(json!({ "results": [{
                "trackName": "Ai Rồi Cũng Khác",
                "artistName": "Hamlet Trương",
                "artworkUrl100": "http://art/100x100bb.jpg"
            }]}))
        }),
    );
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let search = CoverSearch::new(&format!("{base}/search"), Duration::ZERO);
    let info = track_info(None, "Ai Rồi Cũng Khác - Hamlet Trương.mp3");
    let url = search.find(&info).await.unwrap();
    assert_eq!(url.as_deref(), Some("http://art/600x600bb.jpg"));
}

#[tokio::test]
async fn test_find_tries_deezer_first_ignoring_accents() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let router = Router::new()
        .route(
            "/deezer",
            get(|| async {
                Json(json!({ "data": [{
                    "title": "Ai Rồi Cũng Khác",
                    "artist": { "name": "Hamlet Truong" },
                    "album": { "title": "Ai Rồi Cũng Khác", "cover_xl": "http://deezer/cover.jpg" }
                }]}))
            }),
        )
        .route("/itunes", get(|| async { Json(json!({ "results": [] })) }));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

    let search = CoverSearch::new(&format!("{base}/itunes"), Duration::ZERO)
        .with_deezer(&format!("{base}/deezer"), Duration::ZERO);
    let info = track_info(None, "Ai Rồi Cũng Khác - Hamlet Trương.mp3");
    let url = search.find(&info).await.unwrap();
    assert_eq!(url.as_deref(), Some("http://deezer/cover.jpg"));
}
