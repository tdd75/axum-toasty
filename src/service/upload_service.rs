use std::time::Duration;
use uuid::Uuid;

use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::{
        CONFIG_DOWNLOAD_URL_EXPIRES_MINUTES, EXPORT_RUNNING_MAX_MINUTES, PREVIEW_URL_EXPIRES_SECS,
        UPLOAD_KIND_EXPORT, UPLOAD_STATUS_ATTACHED, UPLOAD_STATUS_PENDING, UploadKind,
    },
    core::{context::Context, dto::error_dto::ErrorDTO},
    dto::file_dto::FileDTO,
    model::{upload::Upload, user::User},
    repository::upload_repository,
    service::system_config_service,
    util::storage::Storage,
};

pub fn storage(context: &Context) -> Result<&Storage, ErrorDTO> {
    context.storage.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::SERVICE_UNAVAILABLE,
            t!("upload.storage_unavailable", locale = &context.locale).to_string(),
        )
    })
}

/// Returns the file extension for an accepted file.
pub fn validate(
    context: &Context,
    kind: UploadKind,
    content_type: &str,
    size: u64,
    file_name: Option<&str>,
) -> Result<String, ErrorDTO> {
    let locale = context.locale.as_str();
    let rule = kind.rule();
    let extension = match rule.content_types {
        Some(types) => types
            .iter()
            .find(|(accepted, _)| *accepted == content_type)
            .map(|(_, extension)| extension.to_string())
            .ok_or_else(|| {
                ErrorDTO::new(
                    StatusCode::BAD_REQUEST,
                    t!("upload.invalid_type", locale = locale).to_string(),
                )
            })?,
        None => extension_of(file_name.unwrap_or_default()),
    };

    if size > rule.max_bytes || (size == 0 && kind != UploadKind::File) {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!(
                "upload.invalid_size",
                locale = locale,
                max = format_bytes(rule.max_bytes)
            )
            .to_string(),
        ));
    }

    Ok(extension)
}

/// Marks the current user's pending upload as used and returns it.
pub async fn attach(
    context: &Context,
    upload_id: Uuid,
    kind: UploadKind,
) -> Result<Upload, ErrorDTO> {
    let locale = context.locale.as_str();
    let user_id = context.user.as_ref().map(|user| user.id);
    let storage = storage(context)?;
    let not_found = || {
        ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("upload.not_found", locale = locale).to_string(),
        )
    };

    let upload = upload_repository::find_by_id(context, upload_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|upload| {
            Some(upload.user_id) == user_id
                && upload.kind == kind.as_ref()
                && upload.status == UPLOAD_STATUS_PENDING
        })
        .ok_or_else(not_found)?;

    let object = storage
        .stat(&upload.object_key)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::BAD_REQUEST,
                t!("upload.file_missing", locale = locale).to_string(),
            )
        })?;
    validate(
        context,
        kind,
        object.content_type.as_deref().unwrap_or_default(),
        object.size,
        upload.name.as_deref(),
    )?;

    upload_repository::update_status(context, upload, UPLOAD_STATUS_ATTACHED)
        .await
        .map_err(ErrorDTO::map_internal_error)
}

/// Finds an attached upload of the given kind owned by the current user.
pub async fn find_attached(
    context: &Context,
    upload_id: Uuid,
    kind: UploadKind,
) -> Result<Upload, ErrorDTO> {
    let user_id = context.user.as_ref().map(|user| user.id);
    upload_repository::find_by_id(context, upload_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|upload| {
            Some(upload.user_id) == user_id
                && upload.kind == kind.as_ref()
                && upload.status == UPLOAD_STATUS_ATTACHED
        })
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("file.not_found", locale = &context.locale).to_string(),
            )
        })
}

fn extension_of(file_name: &str) -> String {
    file_name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .filter(|extension| {
            !extension.is_empty()
                && extension.len() <= 10
                && extension.chars().all(|c| c.is_ascii_alphanumeric())
        })
        .unwrap_or_else(|| "bin".to_string())
}

/// Removes a file that is no longer used, logging instead of failing.
pub async fn release(context: &Context, url: &str) {
    let Some(storage) = &context.storage else {
        return;
    };
    let Some(key) = storage.key_of(url) else {
        return;
    };

    if let Err(error) =
        upload_repository::delete_by_object_keys(context, std::slice::from_ref(&key)).await
    {
        tracing::warn!("Failed to delete upload record {}: {}", key, error);
    }
    if let Err(error) = storage.delete(&key).await {
        tracing::warn!("Failed to delete file {}: {}", key, error);
    }
}

/// The user's own file quota when an admin set one, else the kind's default.
pub fn quota_for(user: &User, kind: UploadKind) -> Option<u64> {
    match (kind, user.storage_quota_bytes) {
        (UploadKind::File, Some(bytes)) => Some(bytes.max(0) as u64),
        _ => kind.rule().quota_bytes,
    }
}

/// Rejects an upload that would push the user past their quota.
pub async fn check_quota(
    context: &Context,
    user: &User,
    kind: UploadKind,
    size: u64,
) -> Result<(), ErrorDTO> {
    let Some(quota) = quota_for(user, kind) else {
        return Ok(());
    };
    let used = upload_repository::used_bytes(context, user.id, kind.as_ref())
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    if used + size > quota {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!(
                "upload.quota_exceeded",
                locale = &context.locale,
                quota = format_bytes(quota)
            )
            .to_string(),
        ));
    }
    Ok(())
}

fn format_bytes(bytes: u64) -> String {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let bytes = bytes as f64;
    if bytes >= GB {
        format!("{} GB", (bytes / GB * 10.0).round() / 10.0)
    } else {
        format!("{} MB", (bytes / MB * 10.0).round() / 10.0)
    }
}

/// File DTO with short-lived preview and thumbnail links.
pub async fn file_dto(context: &Context, upload: Upload) -> Result<FileDTO, ErrorDTO> {
    let storage = storage(context)?;
    let expires = Duration::from_secs(PREVIEW_URL_EXPIRES_SECS);
    let preview_url = storage
        .presign_preview(&upload.object_key, None, expires)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let presign = async |key: &Option<String>| match key {
        Some(key) => storage
            .presign_preview(key, None, expires)
            .await
            .map(Some)
            .map_err(ErrorDTO::map_internal_error),
        None => Ok(None),
    };
    let thumbnail_url = presign(&upload.thumbnail_key).await?;
    let storyboard_url = presign(&upload.storyboard_key).await?;
    Ok(FileDTO {
        preview_url: Some(preview_url),
        thumbnail_url,
        storyboard_url,
        ..FileDTO::from(upload)
    })
}

/// `name` itself, or `name (n).ext` with the lowest `n` not in `taken`.
pub fn unique_name(name: &str, taken: &std::collections::HashSet<String>) -> String {
    if !taken.contains(name) {
        return name.to_string();
    }
    let (stem, extension) = match name.rfind('.') {
        Some(index) if index > 0 => name.split_at(index),
        _ => (name, ""),
    };
    (1..)
        .map(|n| format!("{stem} ({n}){extension}"))
        .find(|candidate| !taken.contains(candidate))
        .unwrap_or_default()
}

/// Deletes file uploads with their stored objects.
pub async fn delete_files(context: &Context, uploads: Vec<Upload>) -> Result<(), ErrorDTO> {
    if uploads.is_empty() {
        return Ok(());
    }
    let object_keys: Vec<String> = uploads
        .iter()
        .map(|upload| upload.object_key.clone())
        .collect();
    upload_repository::delete_by_object_keys(context, &object_keys)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let storage = storage(context)?;
    storage
        .delete_many(uploads.into_iter().flat_map(stored_keys))
        .await;
    Ok(())
}

/// Every object stored for an upload: the file itself and the images made from it.
pub fn stored_keys(upload: Upload) -> impl Iterator<Item = String> {
    std::iter::once(upload.object_key)
        .chain(upload.thumbnail_key)
        .chain(upload.storyboard_key)
}

pub fn export_object_key(user_id: Uuid, task_id: &str) -> String {
    format!("{UPLOAD_KIND_EXPORT}/{user_id}/{task_id}.zip")
}

/// Exports created after this still count as queued or running.
pub fn export_running_since() -> String {
    (chrono::Utc::now() - chrono::Duration::minutes(EXPORT_RUNNING_MAX_MINUTES)).to_rfc3339()
}

/// How long download links stay valid, as set in `download.url_expires_minutes`.
pub async fn download_expiry(context: &Context) -> Result<Duration, ErrorDTO> {
    let minutes = system_config_service::get(context, CONFIG_DOWNLOAD_URL_EXPIRES_MINUTES)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(Duration::from_secs(minutes as u64 * 60))
}
