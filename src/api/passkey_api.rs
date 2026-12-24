use axum::extract::Path;
use axum::http::HeaderMap;
use axum::{Extension, Json};
use uuid::Uuid;

use crate::{
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::passkey_dto::{
        FinishPasskeyLoginDTO, FinishPasskeyRegistrationDTO, PasskeyDTO, PasskeyLoginOptionsDTO,
        PasskeyRegistrationOptionsDTO,
    },
    use_case::passkey::{
        delete_passkey_use_case, finish_passkey_login_use_case,
        finish_passkey_registration_use_case, list_passkeys_use_case, start_passkey_login_use_case,
        start_passkey_registration_use_case,
    },
};

#[utoipa::path(
    get,
    path = "/api/v1/user/profile/passkeys/",
    tags = ["Passkey"],
    security(("bearer_auth" = [])),
    responses((status = 200, body = Vec<PasskeyDTO>)),
)]
pub async fn search_passkey(
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<Vec<PasskeyDTO>>, ErrorDTO> {
    list_passkeys_use_case::execute(&context).await
}

#[utoipa::path(
    post,
    path = "/api/v1/user/profile/passkeys/",
    tags = ["Passkey"],
    security(("bearer_auth" = [])),
    request_body(content = FinishPasskeyRegistrationDTO),
    responses((status = 201, body = PasskeyDTO), (status = 400, body = ErrorDTO)),
)]
pub async fn create_passkey(
    Extension(context): Extension<Context>,
    Json(dto): Json<FinishPasskeyRegistrationDTO>,
) -> Result<ResponseDTO<PasskeyDTO>, ErrorDTO> {
    finish_passkey_registration_use_case::execute(&context, dto).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/user/profile/passkeys/{id}/",
    tags = ["Passkey"],
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorDTO)),
)]
pub async fn delete_passkey(
    Extension(context): Extension<Context>,
    Path(id): Path<Uuid>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    delete_passkey_use_case::execute(&context, id).await
}

#[utoipa::path(
    post,
    path = "/api/v1/user/profile/passkeys/options/",
    tags = ["Passkey"],
    security(("bearer_auth" = [])),
    responses((status = 200, body = PasskeyRegistrationOptionsDTO)),
)]
pub async fn passkey_registration_options(
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<PasskeyRegistrationOptionsDTO>, ErrorDTO> {
    start_passkey_registration_use_case::execute(&context).await
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkey/options/",
    tags = ["Passkey"],
    responses((status = 200, body = PasskeyLoginOptionsDTO)),
)]
pub async fn passkey_login_options(
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<PasskeyLoginOptionsDTO>, ErrorDTO> {
    start_passkey_login_use_case::execute(&context).await
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkey/",
    tags = ["Passkey"],
    request_body(content = FinishPasskeyLoginDTO),
    responses((status = 204), (status = 400, body = ErrorDTO)),
)]
pub async fn passkey_login(
    Extension(context): Extension<Context>,
    headers: HeaderMap,
    Json(dto): Json<FinishPasskeyLoginDTO>,
) -> Result<ResponseDTO<()>, ErrorDTO> {
    finish_passkey_login_use_case::execute(&context, dto, &headers).await
}
