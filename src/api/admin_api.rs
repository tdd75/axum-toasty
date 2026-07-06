use crate::constant::ROLE_ADMIN;
use crate::core::context::Context;
use crate::core::dto::error_dto::ErrorDTO;
use crate::core::dto::response_dto::ResponseDTO;
use crate::core::layer::auth_layer::authorize_role;
use crate::dto::admin_dto::AdminStatsDTO;
use crate::model::user::User;
use crate::use_case::admin::get_stats_use_case;
use axum::Extension;
#[allow(unused_imports)]
use axum::http::StatusCode;

#[utoipa::path(
    get,
    path = "/api/v1/admin/stats/",
    tags = ["Admin"],
    security(("bearer_auth" = [])),
    responses((status = StatusCode::OK, body = AdminStatsDTO)),
)]
pub async fn get_stats(
    Extension(current_user): Extension<User>,
    Extension(context): Extension<Context>,
) -> Result<ResponseDTO<AdminStatsDTO>, ErrorDTO> {
    authorize_role(&context, &current_user, ROLE_ADMIN)?;

    get_stats_use_case::execute(&context).await
}
