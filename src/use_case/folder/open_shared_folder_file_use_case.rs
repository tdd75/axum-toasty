use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    constant::{UPLOAD_STATUS_ATTACHED, UploadKind},
    core::{context::Context, dto::error_dto::ErrorDTO},
    repository::upload_repository,
    service::{folder_service, upload_service},
};

/// Returns a short-lived download link to a file inside a shared folder.
pub async fn execute(context: &Context, token: &str, file_id: Uuid) -> Result<String, ErrorDTO> {
    let shared = folder_service::find_shared(context, token).await?;
    let upload = upload_repository::find_by_id(context, file_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|upload| {
            upload.user_id == shared.root.user_id
                && upload.kind == UploadKind::File.as_ref()
                && upload.status == UPLOAD_STATUS_ATTACHED
                && upload.folder_id.is_some_and(|id| shared.contains(id))
        })
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("file.not_found", locale = &context.locale).to_string(),
            )
        })?;
    upload_service::storage(context)?
        .presign_download(
            &upload.object_key,
            upload.name.as_deref().unwrap_or("file"),
            upload_service::download_expiry(context).await?,
        )
        .await
        .map_err(ErrorDTO::map_internal_error)
}
