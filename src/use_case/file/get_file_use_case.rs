use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::FileDTO,
    service::upload_service,
};

pub async fn execute(context: &Context, id: Uuid) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    let upload = upload_service::find_attached(context, id, UploadKind::File).await?;
    let download_url = upload_service::storage(context)?
        .presign_download(
            &upload.object_key,
            upload.name.as_deref().unwrap_or("file"),
            upload_service::download_expiry(context).await?,
        )
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    Ok(ResponseDTO::new(
        StatusCode::OK,
        FileDTO {
            download_url: Some(download_url),
            ..upload_service::file_dto(context, upload).await?
        },
    ))
}
