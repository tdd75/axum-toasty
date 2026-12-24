use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    constant::UPLOAD_STATUS_PENDING,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::upload_repository,
    service::upload_service,
};

/// Drops an unfinished upload so its reserved size frees up right away.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    id: Uuid,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    let upload = upload_repository::find_by_id(context, id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|upload| upload.user_id == user_id && upload.status == UPLOAD_STATUS_PENDING)
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("upload.not_found", locale = &context.locale).to_string(),
            )
        })?;
    let object_key = upload.object_key.clone();
    upload_repository::delete(context, upload)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    upload_service::storage(context)?
        .delete_many([object_key])
        .await;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
