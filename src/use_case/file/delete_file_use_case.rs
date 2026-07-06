use axum::http::StatusCode;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    repository::upload_repository,
    service::upload_service,
};

pub async fn execute(context: &Context, id: i32) -> Result<ResponseDTO<()>, ErrorDTO> {
    let upload = upload_service::find_attached(context, id, UploadKind::File).await?;
    let storage = upload_service::storage(context)?;
    let object_keys: Vec<String> = std::iter::once(upload.object_key.clone())
        .chain(upload.thumbnail_key.clone())
        .collect();

    upload_repository::delete(context, upload)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    for key in object_keys {
        if let Err(error) = storage.delete(&key).await {
            tracing::warn!("Failed to delete file {}: {}", key, error);
        }
    }

    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
