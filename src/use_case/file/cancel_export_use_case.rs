use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    constant::{UPLOAD_STATUS_CANCELLED, UPLOAD_STATUS_EXPORTING, UPLOAD_STATUS_PENDING},
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::upload_repository,
    service::upload_service::{self, export_object_key},
};

/// Cancels a queued or running export (its task stops within a few seconds), or deletes a finished export's zip.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    task_id: &str,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let upload =
        upload_repository::find_by_object_key(context, &export_object_key(user_id, task_id))
            .await
            .map_err(ErrorDTO::map_internal_error)?
            .filter(|upload| upload.user_id == user_id)
            .ok_or_else(|| {
                ErrorDTO::new(
                    StatusCode::NOT_FOUND,
                    t!("file.export.not_found", locale = &context.locale).to_string(),
                )
            })?;
    if upload.status == UPLOAD_STATUS_EXPORTING {
        upload_repository::update_status(context, upload, UPLOAD_STATUS_CANCELLED)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    } else if upload.status == UPLOAD_STATUS_PENDING {
        // On a storage failure the row stays, so the pending-upload cleanup retries later.
        let storage = upload_service::storage(context)?;
        storage
            .delete(&upload.object_key)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
        upload_repository::delete(context, upload)
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    } else {
        return Err(ErrorDTO::new(
            StatusCode::NOT_FOUND,
            t!("file.export.not_found", locale = &context.locale).to_string(),
        ));
    }
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
