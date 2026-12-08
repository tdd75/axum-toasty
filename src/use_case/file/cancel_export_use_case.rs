use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::{UPLOAD_STATUS_CANCELLED, UPLOAD_STATUS_EXPORTING},
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::upload_repository,
    service::upload_service::export_object_key,
};

/// Marks a queued or running export as cancelled; its task stops within a few seconds.
pub async fn execute(
    context: &Context,
    user_id: i32,
    task_id: &str,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let upload =
        upload_repository::find_by_object_key(context, &export_object_key(user_id, task_id))
            .await
            .map_err(ErrorDTO::map_internal_error)?
            .filter(|upload| upload.user_id == user_id && upload.status == UPLOAD_STATUS_EXPORTING)
            .ok_or_else(|| {
                ErrorDTO::new(
                    StatusCode::NOT_FOUND,
                    t!("file.export.not_found", locale = &context.locale).to_string(),
                )
            })?;
    upload_repository::update_status(context, upload, UPLOAD_STATUS_CANCELLED)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
