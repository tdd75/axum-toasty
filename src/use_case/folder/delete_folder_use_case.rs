use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    service::folder_service,
};

/// Deletes a folder with everything inside it.
pub async fn execute(context: &Context, id: Uuid) -> Result<ResponseDTO<()>, ErrorDTO> {
    let folder = folder_service::find_owned(context, id).await?;
    folder_service::delete_folders(context, &[folder.id]).await?;
    Ok(ResponseDTO::new(StatusCode::NO_CONTENT, ()))
}
