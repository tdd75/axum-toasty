use axum::extract::{Path, Query};
#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::http::{HeaderMap, header};
use axum::{Extension, Json};
use uuid::Uuid;

use crate::{
    constant::ROLE_ADMIN,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
        layer::auth_layer::authorize_role,
    },
    dto::feedback_dto::{
        CreateFeedbackDTO, FeedbackDTO, FeedbackListDTO, SearchFeedbackDTO, UpdateFeedbackDTO,
    },
    model::user::User,
    use_case::feedback::{
        create_feedback_use_case, delete_feedback_use_case, search_feedback_use_case,
        update_feedback_use_case,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/feedback/",
    tags = ["Feedback"],
    security(("bearer_auth" = [])),
    params(SearchFeedbackDTO),
    responses((status = StatusCode::OK, body = FeedbackListDTO)),
)]
pub async fn search_feedback(
    Extension(context): Extension<Context>,
    Query(dto): Query<SearchFeedbackDTO>,
) -> Result<ResponseDTO<FeedbackListDTO>, ErrorDTO> {
    search_feedback_use_case::execute(&context, dto).await
}

#[utoipa::path(
    post,
    path = "/api/v1/feedback/",
    tags = ["Feedback"],
    security(("bearer_auth" = [])),
    request_body(content = CreateFeedbackDTO),
    responses((status = StatusCode::CREATED, body = FeedbackDTO)),
)]
pub async fn create_feedback(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<CreateFeedbackDTO>,
) -> Result<ResponseDTO<FeedbackDTO>, ErrorDTO> {
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    create_feedback_use_case::execute(&context, dto, user_agent).await
}

#[utoipa::path(
    patch,
    path = "/api/v1/feedback/{id}/",
    tags = ["Feedback"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = UpdateFeedbackDTO),
    responses(
        (status = StatusCode::OK, body = FeedbackDTO),
        (status = StatusCode::NOT_FOUND, body = ErrorDTO),
    ),
)]
pub async fn update_feedback(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateFeedbackDTO>,
) -> Result<ResponseDTO<FeedbackDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, ROLE_ADMIN)?;

    update_feedback_use_case::execute(&context, id, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/feedback/{id}/",
    tags = ["Feedback"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses(
        (status = StatusCode::NO_CONTENT),
        (status = StatusCode::NOT_FOUND, body = ErrorDTO),
    ),
)]
pub async fn delete_feedback(
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_feedback_use_case::execute(&context, id).await
}
