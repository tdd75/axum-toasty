use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    config::setting::Setting,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::drive_dto::{DriveItemDTO, DriveItemQuery},
    service::drive_service,
    util::google::drive::DriveEndpoints,
};

/// Lists a Drive folder so the user can pick folders to copy between; Google Docs files are left out.
pub async fn execute(
    context: &Context,
    user_id: Uuid,
    query: DriveItemQuery,
) -> Result<ResponseDTO<Vec<DriveItemDTO>>, ErrorDTO> {
    let credentials = drive_service::require_credentials(context)?;
    let account = drive_service::find_account(context, user_id).await?;
    let client = drive_service::client(
        &DriveEndpoints::from_setting(&Setting::new()),
        &credentials,
        &account,
    )
    .await
    .map_err(|error| drive_service::client_error(context, error))?;
    let items = client
        .children(query.parent_id.as_deref().unwrap_or("root"))
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .into_iter()
        .filter(|file| !file.is_native())
        .map(DriveItemDTO::from)
        .collect();
    Ok(ResponseDTO::new(StatusCode::OK, items))
}
