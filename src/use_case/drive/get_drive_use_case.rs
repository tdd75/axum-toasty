use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    config::setting::Setting,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::drive_dto::DriveStatusDTO,
    repository::drive_account_repository,
    service::drive_service,
};

/// The user's Google Drive connection.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
) -> Result<ResponseDTO<DriveStatusDTO>, ErrorDTO> {
    let available = drive_service::credentials(&Setting::new()).is_some();
    let account = drive_account_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        DriveStatusDTO {
            available,
            connected: account.is_some(),
            email: account.map(|account| account.email),
        },
    ))
}
