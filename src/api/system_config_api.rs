#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::{Extension, Json, extract::Path};

use crate::{
    constant::ROLE_ADMIN,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
        layer::auth_layer::authorize_role,
    },
    dto::system_config_dto::{
        SystemConfigCreateDTO, SystemConfigDTO, SystemConfigListDTO, SystemConfigUpdateDTO,
    },
    model::user::User,
    use_case::system_config::{
        create_system_config_use_case, delete_system_config_use_case, get_system_config_use_case,
        search_system_config_use_case, update_system_config_use_case,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/admin/config/",
    tags = ["Admin"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::OK, body = SystemConfigListDTO)),
)]
pub async fn search_system_config(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<SystemConfigListDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, ROLE_ADMIN)?;
    search_system_config_use_case::execute(&context).await
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/config/",
    tags = ["Admin"],
    security(("bearer_auth" = [])),
    request_body(content = SystemConfigCreateDTO),
    responses((status = StatusCode::CREATED, body = SystemConfigDTO)),
)]
pub async fn create_system_config(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Json(dto): Json<SystemConfigCreateDTO>,
) -> Result<ResponseDTO<SystemConfigDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, ROLE_ADMIN)?;
    create_system_config_use_case::execute(&context, dto).await
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/config/{key}/",
    tags = ["Admin"],
    security(("bearer_auth" = [])),
    params(("key" = String, Path)),
    responses((status = StatusCode::OK, body = SystemConfigDTO)),
)]
pub async fn get_system_config(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(key): Path<String>,
) -> Result<ResponseDTO<SystemConfigDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, ROLE_ADMIN)?;
    get_system_config_use_case::execute(&context, &key).await
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/config/{key}/",
    tags = ["Admin"],
    security(("bearer_auth" = [])),
    params(("key" = String, Path)),
    request_body(content = SystemConfigUpdateDTO),
    responses((status = StatusCode::OK, body = SystemConfigDTO)),
)]
pub async fn update_system_config(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(key): Path<String>,
    Json(dto): Json<SystemConfigUpdateDTO>,
) -> Result<ResponseDTO<SystemConfigDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, ROLE_ADMIN)?;
    update_system_config_use_case::execute(&context, &key, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/config/{key}/",
    tags = ["Admin"],
    security(("bearer_auth" = [])),
    params(("key" = String, Path)),
    responses((status = StatusCode::NO_CONTENT)),
)]
pub async fn delete_system_config(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
    Path(key): Path<String>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    authorize_role(&context, &current_user, ROLE_ADMIN)?;
    delete_system_config_use_case::execute(&context, &key).await
}
