use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::{UPLOAD_STATUS_ATTACHED, UploadKind},
    core::{context::Context, dto::error_dto::ErrorDTO},
    repository::upload_repository,
    service::upload_service,
};

/// Returns a short-lived link to a shared file.
pub async fn execute(context: &Context, token: &str) -> Result<String, ErrorDTO> {
    let upload = upload_repository::find_by_share_token(context, token)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|upload| {
            upload.kind == UploadKind::File.as_ref() && upload.status == UPLOAD_STATUS_ATTACHED
        })
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("file.not_found", locale = &context.locale).to_string(),
            )
        })?;
    upload_service::storage(context)?
        .presign_preview(
            &upload.object_key,
            Some(upload.name.as_deref().unwrap_or("file")),
            upload_service::download_expiry(context).await?,
        )
        .await
        .map_err(ErrorDTO::map_internal_error)
}
