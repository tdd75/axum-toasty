use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        db::ordering::{SortOrder, parse_order_by},
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::user_dto::{UserListDTO, UserSearchParamsDTO, UserStorageDTO},
    repository::{
        upload_repository,
        user_repository::{self, UserOrderByField, UserSearchParams},
    },
    service::{upload_service, user_service},
};
use axum::http::StatusCode;

pub async fn execute(
    context: &Context,
    dto: UserSearchParamsDTO,
) -> Result<ResponseDTO<UserListDTO>, ErrorDTO> {
    let (users, total_count) = user_repository::search(
        context,
        &UserSearchParams {
            email: dto.email.as_deref(),
            first_name: dto.first_name.as_deref(),
            last_name: dto.last_name.as_deref(),
            role: dto.role.as_deref(),
            pinned_id: context.user.as_ref().map(|user| user.id),
            order_by: parse_user_order_by(dto.order_by.as_deref()),
            page: dto.page,
            page_size: dto.page_size,
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;

    let mut user_dtos = user_service::models_to_dtos(context, &users).await?;
    let ids: Vec<i32> = users.iter().map(|user| user.id).collect();
    let usage = upload_repository::usage_by_users(context, &ids, UploadKind::File.as_ref())
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    for (dto, user) in user_dtos.iter_mut().zip(&users) {
        let used = usage.get(&dto.id).copied().unwrap_or_default();
        dto.storage = Some(UserStorageDTO {
            file_count: used.file_count,
            used_bytes: used.used_bytes,
            shared_count: used.shared_count,
            quota_bytes: upload_service::quota_for(user, UploadKind::File),
        });
    }

    Ok(ResponseDTO::new(
        StatusCode::OK,
        UserListDTO {
            items: user_dtos,
            count: total_count,
        },
    ))
}

pub fn parse_user_order_by(order_by: Option<&str>) -> Vec<(UserOrderByField, SortOrder)> {
    parse_order_by(order_by, |field| match field {
        "id" => Some(UserOrderByField::Id),
        "email" => Some(UserOrderByField::Email),
        "first_name" => Some(UserOrderByField::FirstName),
        "last_name" => Some(UserOrderByField::LastName),
        "created_at" => Some(UserOrderByField::CreatedAt),
        "updated_at" => Some(UserOrderByField::UpdatedAt),
        _ => None,
    })
}
