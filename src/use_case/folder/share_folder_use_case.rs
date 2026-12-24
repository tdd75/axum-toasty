use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::folder_dto::FolderDTO,
    repository::folder_repository,
    service::folder_service,
};

/// Turns on a public link for the folder and everything inside it, reusing the existing one.
pub async fn execute(context: &Context, id: Uuid) -> Result<ResponseDTO<FolderDTO>, ErrorDTO> {
    let mut folder = folder_service::find_owned(context, id).await?;
    if folder.share_token.is_none() {
        let token = uuid::Uuid::new_v4().simple().to_string();
        folder = folder_repository::update_share_token(context, folder, Some(token))
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    }
    Ok(ResponseDTO::new(StatusCode::OK, folder.into()))
}
