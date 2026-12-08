use std::{collections::HashSet, io::Write, time::Duration};

use futures::{StreamExt, TryStreamExt, stream};

use rust_i18n::t;
use serde_json::json;
use toasty::Db;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::{
    constant::{
        DOWNLOAD_URL_EXPIRES_SECS, EXPORT_PREFETCH_CONCURRENCY, EXPORT_PREFETCH_MAX_BYTES,
        THUMBNAIL_MAX_SOURCE_BYTES, UPLOAD_KIND_EXPORT, UPLOAD_STATUS_PENDING, UploadKind,
    },
    core::{
        r#async::progress::ProgressReporter, context::Context, db::instrumented::InstrumentedDb,
    },
    model::{folder::Folder, upload::Upload},
    repository::{folder_repository, upload_repository},
    service::folder_service,
    util::{storage::Storage, thumbnail},
};

/// Zips the selected files of a user, reporting progress after each file.
pub async fn export_files(
    db: Db,
    storage: &Storage,
    reporter: &ProgressReporter<'_>,
    task_id: &str,
    user_id: i32,
    file_ids: &[i32],
    locale: &str,
) -> eyre::Result<()> {
    let result = build_export(db, storage, reporter, task_id, user_id, file_ids, locale).await;
    if let Err(error) = &result {
        tracing::error!("Export {} failed: {}", task_id, error);
        reporter
            .fail(t!("file.export.failed", locale = locale).to_string())
            .await?;
    }
    result
}

async fn build_export(
    db: Db,
    storage: &Storage,
    reporter: &ProgressReporter<'_>,
    task_id: &str,
    user_id: i32,
    file_ids: &[i32],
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
    let total = files.len();
    context.commit().await?;

    // Built on disk so large exports don't have to fit in memory.
    let temp = TempFile(std::env::temp_dir().join(format!("export-{task_id}.zip")));
    let mut zip = ZipWriter::new(std::fs::File::create(&temp.0)?);
    let mut used = HashSet::new();
    // Small files are fetched ahead in parallel; the zip itself is written in order.
    let sources: Vec<_> = files
        .iter()
        .map(|file| (file.object_key.clone(), file.size))
        .collect();
    let mut prefetched = stream::iter(sources)
        .map(|(key, size)| {
            let storage = storage.clone();
            async move {
                if size <= EXPORT_PREFETCH_MAX_BYTES {
                    storage.read(&key).await.map(Some)
                } else {
                    Ok(None)
                }
            }
        })
        .buffered(EXPORT_PREFETCH_CONCURRENCY);
    let mut index = 0;
    while let Some(bytes) = prefetched.try_next().await? {
        let file = &files[index];
        index += 1;
        zip.start_file(
            entry_name(&folders, file, &mut used),
            SimpleFileOptions::default()
                .compression_method(compression_for(file))
                .large_file(file.size >= u32::MAX as i64),
        )?;
        match bytes {
            Some(bytes) => zip.write_all(&bytes)?,
            None => storage.read_to(&file.object_key, &mut zip).await?,
        }

        let percent = (index * 90 / total.max(1)) as u8;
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
    zip.finish()?.sync_all()?;

    let object_key = format!("{UPLOAD_KIND_EXPORT}/{user_id}/{task_id}.zip");
    let zip_size = std::fs::metadata(&temp.0)?.len().max(1);
    let size = storage
        .write_file(&object_key, &temp.0, "application/zip", |sent| {
            let percent = (90 + sent * 9 / zip_size) as u8;
            reporter.report(
                percent,
                t!("file.export.uploading", locale = locale).to_string(),
            )
        })
        .await? as i64;

    // Pending exports are removed by the pending-upload cleanup.
    let txn = InstrumentedDb::from(db).begin_transaction().await?;
    let context = Context::builder(txn).build();
    upload_repository::create(
        &context,
        Upload {
            user_id,
            kind: UPLOAD_KIND_EXPORT.to_string(),
            object_key: object_key.clone(),
            name: Some("files.zip".to_string()),
            content_type: "application/zip".to_string(),
            size,
            status: UPLOAD_STATUS_PENDING.to_string(),
            ..Default::default()
        },
    )
    .await?;
    context.commit().await?;

    let download_url = storage
        .presign_download(
            &object_key,
            "files.zip",
            Duration::from_secs(DOWNLOAD_URL_EXPIRES_SECS),
        )
        .await?;
    reporter
        .complete(
            t!("file.export.completed", locale = locale, total = total).to_string(),
            json!({ "download_url": download_url }),
        )
        .await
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

pub async fn generate_thumbnail(db: Db, storage: &Storage, upload_id: i32) -> eyre::Result<()> {
    let txn = InstrumentedDb::from(db.clone()).begin_transaction().await?;
    let context = Context::builder(txn).build();
    let upload = upload_repository::find_by_id(&context, upload_id).await?;
    context.commit().await?;
    let Some(upload) = upload else {
        return Ok(());
    };
    let Some(thumbnail_key) = store_thumbnail(storage, &upload).await? else {
        return Ok(());
    };

    let txn = InstrumentedDb::from(db).begin_transaction().await?;
    let context = Context::builder(txn).build();
    upload_repository::update_thumbnail(&context, upload, &thumbnail_key).await?;
    context.commit().await?;
    Ok(())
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

/// Removes the file when dropped.
struct TempFile(std::path::PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
