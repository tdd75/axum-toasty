use axum::Extension;
use axum::extract::Path;
#[allow(unused_imports)]
use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::session_dto::SessionDTO,
    use_case::session::{
        delete_other_sessions_use_case, delete_session_use_case, search_session_use_case,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/user/profile/sessions/",
    tags = ["Session"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::OK, body = Vec<SessionDTO>)),
)]
pub async fn search_session(
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<Vec<SessionDTO>>, ErrorDTO> {
    search_session_use_case::execute(&context).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/user/profile/sessions/{id}/",
    tags = ["Session"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::NO_CONTENT), (status = StatusCode::NOT_FOUND, body = ErrorDTO)),
)]
pub async fn delete_session(
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_session_use_case::execute(&context, id).await
}

#[utoipa::path(
    post,
    path = "/api/v1/user/profile/sessions/sign-out-others/",
    tags = ["Session"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn sign_out_other_sessions(
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_other_sessions_use_case::execute(&context).await
}

pub async fn watch_session(
    ws: axum::extract::WebSocketUpgrade,
    Extension(user): Extension<crate::model::user::User>,
    Extension(session): Extension<crate::core::layer::auth_layer::CurrentSession>,
) -> Result<axum::response::Response, axum::http::StatusCode> {
    let id = session.0.ok_or(axum::http::StatusCode::UNAUTHORIZED)?;
    Ok(ws.on_upgrade(move |socket| {
        crate::use_case::session::watch_session_use_case::execute(socket, user.id, id)
    }))
}
