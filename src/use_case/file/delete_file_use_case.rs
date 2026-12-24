use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::upload_repository,
    service::upload_service,
};

pub async fn execute(context: &Context, id: Uuid) -> Result<ResponseDTO<()>, ErrorDTO> {
    let upload = upload_service::find_attached(context, id, UploadKind::File).await?;
    let storage = upload_service::storage(context)?;
    let object_keys: Vec<String> = upload_service::stored_keys(upload.clone()).collect();

    upload_repository::delete(context, upload)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    storage.delete_many(object_keys).await;

    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
