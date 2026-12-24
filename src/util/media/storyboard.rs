use std::{process::Stdio, time::Duration};

use tokio::process::Command;

use crate::constant::{STORYBOARD_COLUMNS, STORYBOARD_FRAME_WIDTH, STORYBOARD_ROWS};

/// Longest a video may take to read; ffmpeg is stopped after that.
const RENDER_TIMEOUT: Duration = Duration::from_secs(15 * 60);

pub fn supports(content_type: &str) -> bool {
    content_type.starts_with("video/")
}

/// Rate for ffmpeg's `fps` filter that spreads the storyboard's frames evenly over `duration`.
pub fn frame_rate(duration: f64) -> String {
    format!("{}/{duration}", STORYBOARD_COLUMNS * STORYBOARD_ROWS)
}

pub fn key(object_key: &str) -> String {
    format!("storyboard/{object_key}.jpg")
}

/// Renders a JPEG grid of frames from a video at `url`, reading keyframes only.
/// `None` when the video has no length to split.
pub async fn render(url: &str) -> eyre::Result<Option<Vec<u8>>> {
    let Some(duration) = duration(url).await? else {
        return Ok(None);
    };
    let filter = format!(
        "fps={},scale={STORYBOARD_FRAME_WIDTH}:-2,tile={STORYBOARD_COLUMNS}x{STORYBOARD_ROWS}",
        frame_rate(duration)
    );
    let output = run(
        Command::new("ffmpeg")
            .args(["-v", "error", "-skip_frame", "nokey", "-i", url])
            .args(["-an", "-sn", "-dn", "-vf", &filter])
            .args(["-frames:v", "1", "-q:v", "5", "-f", "mjpeg", "pipe:1"]),
        url,
    )
    .await?;
    Ok((!output.is_empty()).then_some(output))
}

async fn duration(url: &str) -> eyre::Result<Option<f64>> {
    let output = run(
        Command::new("ffprobe")
            .args(["-v", "error", "-show_entries", "format=duration"])
            .args(["-of", "default=noprint_wrappers=1:nokey=1", url]),
        url,
    )
    .await?;
    let duration = String::from_utf8_lossy(&output).trim().parse::<f64>().ok();
    Ok(duration.filter(|seconds| seconds.is_finite() && *seconds > 0.0))
}

/// Runs to completion; errors leave out `url`, a signed link.
async fn run(command: &mut Command, url: &str) -> eyre::Result<Vec<u8>> {
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let output = tokio::time::timeout(RENDER_TIMEOUT, child.wait_with_output()).await??;
    eyre::ensure!(
        output.status.success(),
        "{} failed: {}",
        command.as_std().get_program().to_string_lossy(),
        String::from_utf8_lossy(&output.stderr)
            .replace(url, "<video>")
            .trim()
    );
    Ok(output.stdout)
}
