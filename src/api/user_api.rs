use crate::core::context::Context;
use crate::core::dto::error_dto::ErrorDTO;
use crate::core::dto::response_dto::ResponseDTO;
use crate::core::dto::util::deserialize_with_fields;
use crate::core::layer::auth_layer::authorize_role;
use crate::dto::auth_dto::{ProfileDTO, UpdateProfileDTO};
use crate::dto::user_dto::{
    DeleteAccountDTO, UserCreateDTO, UserDTO, UserEmailVerificationDTO, UserListDTO,
    UserPasswordDTO, UserQuotaDTO, UserRoleDTO, UserSearchParamsDTO, UserStatusDTO, UserUpdateDTO,
};
use crate::model::user::User;
use crate::use_case::user::{
    create_user_use_case, delete_account_use_case, delete_user_use_case, get_profile_use_case,
    get_user_use_case, revoke_user_sessions_use_case, search_user_use_case,
    set_user_email_verification_use_case, set_user_password_use_case, set_user_quota_use_case,
    set_user_role_use_case, set_user_status_use_case, update_profile_use_case,
    update_user_use_case,
};
use axum::extract::{Path, Query};
#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{Extension, Json};
use serde_json::Value;
use uuid::Uuid;

#[utoipa::path(
    get,
    path = "/api/v1/user/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(UserSearchParamsDTO),
    responses((status = StatusCode::OK, body = UserListDTO)),
)]
pub async fn search_user(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Query(dto): Query<UserSearchParamsDTO>,
) -> Result<ResponseDTO<UserListDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    search_user_use_case::execute(&context, dto).await
}

#[utoipa::path(
    post,
    path = "/api/v1/user/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    request_body(content = UserCreateDTO),
    responses((status = StatusCode::CREATED, body = UserDTO)),
)]
pub async fn create_user(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<UserCreateDTO>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    create_user_use_case::execute(&context, dto).await
}

#[utoipa::path(
    get,
    path = "/api/v1/user/{id}/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::OK, body = UserDTO)),
)]
pub async fn get_user(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    get_user_use_case::execute(&context, id).await
}

#[utoipa::path(
    patch,
    path = "/api/v1/user/{id}/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = UserUpdateDTO),
    responses((status = StatusCode::OK, body = UserDTO)),
)]
pub async fn update_user(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
    Json(body): Json<Value>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    let (dto, fields) = deserialize_with_fields(body, &context.locale)?;
    update_user_use_case::execute(&context, id, dto, fields).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/user/{id}/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn delete_user(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    delete_user_use_case::execute(&context, id).await
}

/// Sets a new password and signs the user out everywhere.
#[utoipa::path(
    put,
    path = "/api/v1/user/{id}/password/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = UserPasswordDTO),
    responses((status = StatusCode::OK, body = UserDTO)),
)]
pub async fn set_user_password(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UserPasswordDTO>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    set_user_password_use_case::execute(&context, id, dto).await
}

/// Locks (`active: false`) or unlocks an account; locking ends its sessions.
#[utoipa::path(
    put,
    path = "/api/v1/user/{id}/status/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = UserStatusDTO),
    responses((status = StatusCode::OK, body = UserDTO)),
)]
pub async fn set_user_status(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UserStatusDTO>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    set_user_status_use_case::execute(&context, id, dto).await
}

/// Marks the email as confirmed or not.
#[utoipa::path(
    put,
    path = "/api/v1/user/{id}/email-verification/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = UserEmailVerificationDTO),
    responses((status = StatusCode::OK, body = UserDTO)),
)]
pub async fn set_user_email_verification(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UserEmailVerificationDTO>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    set_user_email_verification_use_case::execute(&context, id, dto).await
}

/// Changes the role; admins cannot change their own.
#[utoipa::path(
    put,
    path = "/api/v1/user/{id}/role/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = UserRoleDTO),
    responses((status = StatusCode::OK, body = UserDTO)),
)]
pub async fn set_user_role(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UserRoleDTO>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    set_user_role_use_case::execute(&context, id, dto).await
}

/// Sets the file quota for this user; `null` restores the default.
#[utoipa::path(
    put,
    path = "/api/v1/user/{id}/quota/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = UserQuotaDTO),
    responses((status = StatusCode::OK, body = UserDTO)),
)]
pub async fn set_user_quota(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UserQuotaDTO>,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    set_user_quota_use_case::execute(&context, id, dto).await
}

/// Signs the user out on every device.
#[utoipa::path(
    delete,
    path = "/api/v1/user/{id}/sessions/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn revoke_user_sessions(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    authorize_role(&context, &current_user, "admin")?;

    revoke_user_sessions_use_case::execute(&context, id).await
}

#[utoipa::path(
    get,
    path = "/api/v1/user/profile/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::OK, body = ProfileDTO)),
)]
pub async fn get_profile(
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<ProfileDTO>, ErrorDTO> {
    get_profile_use_case::execute(&context).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/user/profile/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    request_body(content = DeleteAccountDTO),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn delete_account(
    Extension(context): Extension<Context>,
    Json(dto): Json<DeleteAccountDTO>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_account_use_case::execute(&context, dto).await
}

#[utoipa::path(
    patch,
    path = "/api/v1/user/profile/",
    tags = ["User"],
    security(("bearer_auth" = [])),
    request_body(content = UpdateProfileDTO),
    responses((status = StatusCode::OK, body = ProfileDTO)),
)]
pub async fn update_profile(
    Extension(context): Extension<Context>,
    Json(body): Json<Value>,
) -> Result<ResponseDTO<ProfileDTO>, ErrorDTO> {
    let (dto, fields) = deserialize_with_fields(body, &context.locale)?;
    update_profile_use_case::execute(&context, dto, fields).await
}
