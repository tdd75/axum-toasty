use std::process::Command;

use axum_toasty::util::media::storyboard;

#[test]
fn test_supports_videos_only() {
    assert!(storyboard::supports("video/mp4"));
    assert!(!storyboard::supports("audio/mpeg"));
    assert_eq!(storyboard::frame_rate(600.0), "400/600");
    assert_eq!(
        storyboard::key("file/1/a.mp4"),
        "storyboard/file/1/a.mp4.jpg"
    );
}

#[tokio::test]
async fn test_render_tiles_frames_into_one_jpeg() {
    // Needs ffmpeg, which CI and the image install.
    let video = std::env::temp_dir().join(format!("storyboard-{}.mp4", uuid::Uuid::new_v4()));
    let made = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=320x180:rate=10:duration=5",
        ])
        .args(["-g", "10", "-pix_fmt", "yuv420p"])
        .arg(&video)
        .status();
    if !made.is_ok_and(|status| status.success()) {
        return;
    }

    let jpeg = storyboard::render(video.to_str().unwrap()).await;
    let _ = std::fs::remove_file(&video);

    let image = image::load_from_memory(&jpeg.unwrap().unwrap()).unwrap();
    assert_eq!((image.width(), image.height()), (3200, 1800));
}
