use std::{
    collections::HashSet,
    io::Write,
    sync::{Arc, Mutex},
    time::Duration,
};
use uuid::Uuid;

use futures::{StreamExt, TryStreamExt, stream};

use rust_i18n::t;
use serde_json::json;
use toasty::Db;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::{
    config::setting::MessageType,
    constant::{
        CONFIG_DOWNLOAD_URL_EXPIRES_MINUTES, CONFIG_EXPORT_CONCURRENT_PER_USER,
        CONFIG_EXPORT_PREFETCH_CONCURRENCY, CONFIG_EXPORT_PREFETCH_MAX_MB, EXPORT_PART_BYTES,
        EXPORT_QUEUE_POLL_SECS, THUMBNAIL_MAX_SOURCE_BYTES, UPLOAD_KIND_EXPORT,
        UPLOAD_STATUS_CANCELLED, UPLOAD_STATUS_EXPORTING, UPLOAD_STATUS_PENDING, UploadKind,
    },
    core::{
        r#async::{TaskType, messaging::MessageProducer, progress::ProgressReporter, publish_task},
        context::Context,
        db::instrumented::InstrumentedDb,
    },
    model::{folder::Folder, upload::Upload},
    repository::{folder_repository, upload_repository},
    service::{
        folder_service, system_config_service,
        upload_service::{self, export_object_key},
    },
    util::{
        media::{storyboard, thumbnail},
        storage::Storage,
    },
};

/// Zips the selected files of a user, reporting progress after each file.
/// Waits for the user's earlier exports by requeueing itself instead of holding a worker,
/// and stops when the export is cancelled.
#[allow(clippy::too_many_arguments)]
pub async fn export_files(
    db: Db,
    storage: &Storage,
    producer: &dyn MessageProducer,
    reporter: &ProgressReporter<'_>,
    task_id: &str,
    user_id: Uuid,
    file_ids: &[Uuid],
    locale: &str,
) -> eyre::Result<()> {
    let turn = export_turn(&db, user_id, task_id).await?;
    if turn == Turn::Cancelled {
        return cancel_export(db, reporter, user_id, task_id, locale).await;
    }
    if turn == Turn::Wait {
        reporter
            .report(0, t!("file.export.queued", locale = locale).to_string())
            .await?;
        tokio::time::sleep(Duration::from_secs(EXPORT_QUEUE_POLL_SECS)).await;
        return publish_task(
            producer,
            TaskType::ExportFiles {
                task_id: task_id.to_string(),
                user_id,
                file_ids: file_ids.to_vec(),
                locale: locale.to_string(),
            },
            Some(MessageType::Tasks.as_ref()),
        )
        .await;
    }

    let result = build_export(
        db.clone(),
        storage,
        reporter,
        task_id,
        user_id,
        file_ids,
        locale,
    )
    .await;
    if let Err(error) = &result {
        if error.is::<ExportCancelled>() {
            return cancel_export(db, reporter, user_id, task_id, locale).await;
        }
        tracing::error!("Export {} failed: {}", task_id, error);
        // Lets the next queued export run.
        let txn = InstrumentedDb::from(db).begin_transaction().await?;
        let context = Context::builder(txn).build();
        upload_repository::delete_by_object_keys(&context, &[export_object_key(user_id, task_id)])
            .await?;
        context.commit().await?;
        reporter
            .fail(t!("file.export.failed", locale = locale).to_string())
            .await?;
    }
    result
}

#[derive(PartialEq)]
enum Turn {
    Run,
    Wait,
    Cancelled,
}

/// Runs when fewer than `export.concurrent_per_user` older exports of the user are still unfinished.
async fn export_turn(db: &Db, user_id: Uuid, task_id: &str) -> eyre::Result<Turn> {
    let object_key = export_object_key(user_id, task_id);
    let txn = InstrumentedDb::from(db.clone()).begin_transaction().await?;
    let context = Context::builder(txn).build();
    let own = upload_repository::find_by_object_key(&context, &object_key).await?;
    let unfinished = upload_repository::find_unfinished_exports(
        &context,
        user_id,
        UPLOAD_KIND_EXPORT,
        UPLOAD_STATUS_EXPORTING,
        &upload_service::export_running_since(),
    )
    .await?;
    let concurrent =
        system_config_service::get(&context, CONFIG_EXPORT_CONCURRENT_PER_USER).await?;
    context.commit().await?;
    if own.is_some_and(|own| own.status == UPLOAD_STATUS_CANCELLED) {
        return Ok(Turn::Cancelled);
    }
    // A missing record (not committed yet, or older than the window) does not hold the task back.
    let ahead = unfinished
        .iter()
        .position(|upload| upload.object_key == object_key)
        .unwrap_or(0);
    Ok(if (ahead as i64) < concurrent {
        Turn::Run
    } else {
        Turn::Wait
    })
}

/// Drops a cancelled export's record and tells the client.
async fn cancel_export(
    db: Db,
    reporter: &ProgressReporter<'_>,
    user_id: Uuid,
    task_id: &str,
    locale: &str,
) -> eyre::Result<()> {
    let txn = InstrumentedDb::from(db).begin_transaction().await?;
    let context = Context::builder(txn).build();
    upload_repository::delete_by_object_keys(&context, &[export_object_key(user_id, task_id)])
        .await?;
    context.commit().await?;
    reporter
        .fail(t!("file.export.cancelled", locale = locale).to_string())
        .await
}

#[derive(Debug)]
struct ExportCancelled;

impl std::fmt::Display for ExportCancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("export cancelled")
    }
}

impl std::error::Error for ExportCancelled {}

/// Looks up whether the export was cancelled, at most every couple of seconds.
struct CancelCheck {
    db: Db,
    object_key: String,
    checked_at: std::time::Instant,
}

impl CancelCheck {
    async fn check(&mut self) -> eyre::Result<()> {
        if self.checked_at.elapsed() < Duration::from_secs(2) {
            return Ok(());
        }
        self.checked_at = std::time::Instant::now();
        let txn = InstrumentedDb::from(self.db.clone())
            .begin_transaction()
            .await?;
        let context = Context::builder(txn).build();
        let upload = upload_repository::find_by_object_key(&context, &self.object_key).await?;
        context.commit().await?;
        if upload.is_some_and(|upload| upload.status == UPLOAD_STATUS_CANCELLED) {
            return Err(ExportCancelled.into());
        }
        Ok(())
    }
}

async fn build_export(
    db: Db,
    storage: &Storage,
    reporter: &ProgressReporter<'_>,
    task_id: &str,
    user_id: Uuid,
    file_ids: &[Uuid],
    locale: &str,
) -> eyre::Result<()> {
    reporter
        .report(0, t!("file.export.started", locale = locale).to_string())
        .await?;

    let txn = InstrumentedDb::from(db.clone()).begin_transaction().await?;
    let context = Context::builder(txn).build();
    let files = upload_repository::find_attached_by_ids(
        &context,
        user_id,
        UploadKind::File.as_ref(),
        file_ids,
    )
    .await?;
    let folders = folder_repository::find_by_user(&context, user_id).await?;
    let object_key = export_object_key(user_id, task_id);
    let name = upload_repository::find_by_object_key(&context, &object_key)
        .await?
        .and_then(|upload| upload.name)
        .unwrap_or_else(|| "files.zip".to_string());
    let total = files.len();
    let prefetch = Prefetch {
        concurrency: system_config_service::get(&context, CONFIG_EXPORT_PREFETCH_CONCURRENCY)
            .await? as usize,
        max_bytes: system_config_service::get(&context, CONFIG_EXPORT_PREFETCH_MAX_MB).await?
            * 1024
            * 1024,
    };
    let download_expiry = system_config_service::get(&context, CONFIG_DOWNLOAD_URL_EXPIRES_MINUTES)
        .await? as u64
        * 60;
    context.commit().await?;

    let mut cancel = CancelCheck {
        db: db.clone(),
        object_key: object_key.clone(),
        checked_at: std::time::Instant::now(),
    };
    let mut upload = storage.writer(&object_key, "application/zip").await?;
    let written = write_zip(
        storage,
        reporter,
        &mut cancel,
        &prefetch,
        &mut upload,
        &files,
        &folders,
        locale,
    )
    .await;
    let size = match written {
        Ok(size) => {
            upload.close().await?;
            size as i64
        }
        Err(error) => {
            let _ = upload.abort().await;
            return Err(error);
        }
    };

    // The running record becomes a pending upload, removed later by the pending-upload cleanup.
    let txn = InstrumentedDb::from(db).begin_transaction().await?;
    let context = Context::builder(txn).build();
    upload_repository::delete_by_object_keys(&context, std::slice::from_ref(&object_key)).await?;
    upload_repository::create(
        &context,
        Upload {
            user_id,
            kind: UPLOAD_KIND_EXPORT.to_string(),
            object_key: object_key.clone(),
            name: Some(name.clone()),
            content_type: "application/zip".to_string(),
            size,
            status: UPLOAD_STATUS_PENDING.to_string(),
            ..Default::default()
        },
    )
    .await?;
    context.commit().await?;

    let download_url = storage
        .presign_download(&object_key, &name, Duration::from_secs(download_expiry))
        .await?;
    reporter
        .complete(
            t!("file.export.completed", locale = locale, total = total).to_string(),
            json!({ "download_url": download_url, "name": name }),
        )
        .await
}

/// Files up to `max_bytes` are fetched ahead, `concurrency` at a time.
struct Prefetch {
    concurrency: usize,
    max_bytes: i64,
}

/// Builds the zip in memory chunk by chunk and streams it into `upload`, so nothing lands on disk.
#[allow(clippy::too_many_arguments)]
async fn write_zip(
    storage: &Storage,
    reporter: &ProgressReporter<'_>,
    cancel: &mut CancelCheck,
    prefetch: &Prefetch,
    upload: &mut opendal::Writer,
    files: &[Upload],
    folders: &[Folder],
    locale: &str,
) -> eyre::Result<u64> {
    let buffer = ZipBuffer::default();
    let mut zip = ZipWriter::new_stream(buffer.clone());
    let mut used = HashSet::new();
    let mut sent = 0;
    let total = files.len();
    // Small files are fetched ahead in parallel; the zip itself is written in order.
    let sources: Vec<_> = files
        .iter()
        .map(|file| (file.object_key.clone(), file.size))
        .collect();
    let max_bytes = prefetch.max_bytes;
    let mut prefetched = stream::iter(sources)
        .map(|(key, size)| {
            let storage = storage.clone();
            async move {
                if size <= max_bytes {
                    storage.read(&key).await.map(Some)
                } else {
                    Ok(None)
                }
            }
        })
        .buffered(prefetch.concurrency);
    let mut index = 0;
    while let Some(bytes) = prefetched.try_next().await? {
        let file = &files[index];
        index += 1;
        zip.start_file(
            entry_name(folders, file, &mut used),
            SimpleFileOptions::default()
                .compression_method(compression_for(file))
                .large_file(file.size >= u32::MAX as i64),
        )?;
        match bytes {
            Some(bytes) => zip.write_all(&bytes)?,
            None => {
                let mut chunks = storage.read_stream(&file.object_key).await?;
                while let Some(chunk) = chunks.try_next().await? {
                    zip.write_all(&chunk)?;
                    sent += buffer.send_to(upload, EXPORT_PART_BYTES).await?;
                    cancel.check().await?;
                }
            }
        }
        sent += buffer.send_to(upload, EXPORT_PART_BYTES).await?;
        cancel.check().await?;

        let percent = (index * 99 / total.max(1)) as u8;
        reporter
            .report(
                percent,
                t!(
                    "file.export.progress",
                    locale = locale,
                    done = index,
                    total = total
                )
                .to_string(),
            )
            .await?;
    }
    zip.finish()?;
    sent += buffer.send_to(upload, 1).await?;
    Ok(sent)
}

/// Zip output waiting to be sent to storage.
#[derive(Clone, Default)]
struct ZipBuffer(Arc<Mutex<Vec<u8>>>);

impl Write for ZipBuffer {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .map_err(|_| std::io::Error::other("zip buffer poisoned"))?
            .extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl ZipBuffer {
    /// Sends the buffered bytes once at least `min` are ready; returns how many were sent.
    async fn send_to(&self, upload: &mut opendal::Writer, min: usize) -> eyre::Result<u64> {
        let bytes = {
            let mut buffer = self
                .0
                .lock()
                .map_err(|_| eyre::eyre!("zip buffer poisoned"))?;
            if buffer.len() < min {
                return Ok(0);
            }
            std::mem::take(&mut *buffer)
        };
        let len = bytes.len() as u64;
        upload.write(bytes).await?;
        Ok(len)
    }
}

/// Deflates only text-like files; media and archives are already compressed.
fn compression_for(file: &Upload) -> CompressionMethod {
    const TEXT_EXTENSIONS: &[&str] = &[
        "txt", "md", "csv", "tsv", "log", "json", "xml", "html", "htm", "css", "js", "ts", "sql",
        "yaml", "yml", "toml", "svg",
    ];
    let content_type = file.content_type.as_str();
    let extension = file
        .name
        .as_deref()
        .and_then(|name| name.rsplit_once('.'))
        .map(|(_, extension)| extension.to_ascii_lowercase());
    let text = content_type.starts_with("text/")
        || ["json", "xml", "javascript", "svg"]
            .iter()
            .any(|kind| content_type.contains(kind))
        || extension.is_some_and(|extension| TEXT_EXTENSIONS.contains(&extension.as_str()));
    if text {
        CompressionMethod::Deflated
    } else {
        CompressionMethod::Stored
    }
}

/// Stores a small preview of an image or EPUB cover next to the original.
/// Keeps the folder layout and adds " (n)" to names already in the zip.
fn entry_name(folders: &[Folder], file: &Upload, used: &mut HashSet<String>) -> String {
    let name = file
        .name
        .clone()
        .unwrap_or_else(|| format!("file-{}", file.id));
    let dir: String = file
        .folder_id
        .map(|id| folder_service::path(folders, id))
        .unwrap_or_default()
        .into_iter()
        .map(|folder| format!("{}/", folder.name))
        .collect();
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem.to_string(), format!(".{extension}")),
        _ => (name.clone(), String::new()),
    };
    let mut candidate = format!("{dir}{name}");
    let mut copy = 1;
    while !used.insert(candidate.clone()) {
        candidate = format!("{dir}{stem} ({copy}){extension}");
        copy += 1;
    }
    candidate
}

pub async fn generate_thumbnail(db: Db, storage: &Storage, upload_id: Uuid) -> eyre::Result<()> {
    let txn = InstrumentedDb::from(db.clone()).begin_transaction().await?;
    let context = Context::builder(txn).build();
    let upload = upload_repository::find_by_id(&context, upload_id).await?;
    context.commit().await?;
    let Some(upload) = upload else {
        return Ok(());
    };
    let thumbnail_key = store_thumbnail(storage, &upload).await?;
    let storyboard_key = store_storyboard(storage, &upload).await?;
    if thumbnail_key.is_none() && storyboard_key.is_none() {
        return Ok(());
    }

    let txn = InstrumentedDb::from(db).begin_transaction().await?;
    let context = Context::builder(txn).build();
    let mut upload = upload;
    if let Some(key) = thumbnail_key {
        upload = upload_repository::update_thumbnail(&context, upload, &key).await?;
    }
    if let Some(key) = storyboard_key {
        upload_repository::update_storyboard(&context, upload, &key).await?;
    }
    context.commit().await?;
    Ok(())
}

/// Renders and uploads a video's storyboard, returning its key when the file has one.
pub async fn store_storyboard(storage: &Storage, upload: &Upload) -> eyre::Result<Option<String>> {
    if !storyboard::supports(&upload.content_type) {
        return Ok(None);
    }
    let url = storage
        .presign_preview(&upload.object_key, None, Duration::from_secs(60 * 60))
        .await?;
    let Some(grid) = storyboard::render(&url).await? else {
        return Ok(None);
    };
    let key = storyboard::key(&upload.object_key);
    storage.write(&key, grid, "image/jpeg").await?;
    Ok(Some(key))
}

/// Renders and uploads the thumbnail, returning its key when the file has one.
pub async fn store_thumbnail(storage: &Storage, upload: &Upload) -> eyre::Result<Option<String>> {
    if upload.size > THUMBNAIL_MAX_SOURCE_BYTES
        || !thumbnail::supports(&upload.content_type, upload.name.as_deref())
    {
        return Ok(None);
    }

    let bytes = storage.read(&upload.object_key).await?;
    let content_type = upload.content_type.clone();
    let name = upload.name.clone();
    let rendered = tokio::task::spawn_blocking(move || {
        thumbnail::render(&content_type, name.as_deref(), &bytes)
    })
    .await??;
    let Some(rendered) = rendered else {
        return Ok(None);
    };

    let thumbnail_key = format!("thumb/{}.{}", upload.object_key, rendered.extension);
    storage
        .write(&thumbnail_key, rendered.bytes, rendered.content_type)
        .await?;
    Ok(Some(thumbnail_key))
}
