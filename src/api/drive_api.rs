#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{
    Extension, Json,
    extract::Query,
    http::{HeaderMap, header::SET_COOKIE},
    response::{Html, IntoResponse, Redirect, Response},
};

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::drive_dto::{
        DriveCallbackQuery, DriveItemDTO, DriveItemQuery, DriveStatusDTO, DriveTransferDTO,
        DriveTransferTaskDTO,
    },
    model::user::User,
    service::{auth::cookie_service, drive_service},
    use_case::drive::{
        connect_drive_use_case, delete_drive_use_case, get_drive_use_case,
        search_drive_item_use_case, start_drive_connect_use_case, transfer_drive_use_case,
    },
};

/// Where the app shows the Drive connection.
const CONNECTIONS_PAGE: &str = "/user/files?connections=1";

#[utoipa::path(
    get,
    path = "/api/v1/drive/item/",
    tags = ["Drive"],
    security(("bearer_auth" = [])),
    params(DriveItemQuery),
    responses((status = StatusCode::OK, body = Vec<DriveItemDTO>)),
)]
pub async fn search_drive_item(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Query(query): Query<DriveItemQuery>,
) -> Result<ResponseDTO<Vec<DriveItemDTO>>, ErrorDTO> {
    search_drive_item_use_case::execute(&context, current_user.id, query).await
}

#[utoipa::path(
    get,
    path = "/api/v1/drive/",
    tags = ["Drive"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::OK, body = DriveStatusDTO)),
)]
pub async fn get_drive(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<DriveStatusDTO>, ErrorDTO> {
    get_drive_use_case::execute(&context, current_user.id).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/drive/",
    tags = ["Drive"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn delete_drive(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_drive_use_case::execute(&context, current_user.id).await
}

#[utoipa::path(
    get,
    path = "/api/v1/drive/connect/",
    tags = ["Drive"],
    security(("bearer_auth" = [])),
    responses((status = 303, description = "Redirects to Google to grant Drive access")),
)]
pub async fn connect_drive(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
) -> Response {
    match start_drive_connect_use_case::execute(&context, current_user.id) {
        Ok(start) => {
            let mut response = Redirect::to(&start.url).into_response();
            if let Ok(value) = drive_service::state_cookie(&start.cookie, 600).parse() {
                response.headers_mut().append(SET_COOKIE, value);
            }
            response
        }
        Err(error) => Redirect::to(&error_page(&error)).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/drive/callback/",
    tags = ["Drive"],
    params(DriveCallbackQuery),
    responses((status = 200, description = "Returns to the app's connection settings")),
)]
pub async fn drive_callback(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Query(query): Query<DriveCallbackQuery>,
) -> Response {
    let result = connect_drive_use_case::execute(
        &context,
        query.code.as_deref().unwrap_or_default(),
        query.state.as_deref().unwrap_or_default(),
        cookie_service::read_cookie(&headers, drive_service::STATE_COOKIE),
    )
    .await;
    let target = match &result {
        Ok(()) => CONNECTIONS_PAGE.to_string(),
        Err(error) => error_page(error),
    };
    // A same-site hop so the SameSite=Strict auth cookies are sent on the next load.
    let mut response = Html(format!(
        r#"<!doctype html><meta name="color-scheme" content="light dark"><script>location.replace("{target}")</script><noscript><meta http-equiv="refresh" content="0;url={target}"></noscript>"#
    ))
    .into_response();
    if let Ok(value) = drive_service::state_cookie("", 0).parse() {
        response.headers_mut().append(SET_COOKIE, value);
    }
    response
}

#[utoipa::path(
    post,
    path = "/api/v1/drive/transfer/",
    tags = ["Drive"],
    security(("bearer_auth" = [])),
    request_body(content = DriveTransferDTO),
    responses((status = StatusCode::ACCEPTED, body = DriveTransferTaskDTO)),
)]
pub async fn transfer_drive(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<DriveTransferDTO>,
) -> Result<ResponseDTO<DriveTransferTaskDTO>, ErrorDTO> {
    transfer_drive_use_case::execute(&context, current_user.id, dto).await
}

fn error_page(error: &ErrorDTO) -> String {
    let code = if error.status == StatusCode::SERVICE_UNAVAILABLE {
        "unavailable"
    } else {
        "failed"
    };
    format!("{CONNECTIONS_PAGE}&drive_error={code}")
}
