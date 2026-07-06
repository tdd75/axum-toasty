use axum::http::StatusCode;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        db::ordering::{SortOrder, parse_order_by},
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::{FileListDTO, FileSearchParamsDTO},
    model::user::User,
    repository::upload_repository::{self, UploadOrderByField},
    service::{folder_service, upload_service},
};

pub async fn execute(
    context: &Context,
    user: &User,
    dto: FileSearchParamsDTO,
) -> Result<ResponseDTO<FileListDTO>, ErrorDTO> {
    let user_id = user.id;
    let name = dto
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty());
    if name.is_none() {
        folder_service::ensure_target(context, dto.folder_id).await?;
    }
    let (uploads, count) = upload_repository::search_by_user(
        context,
        user_id,
        UploadKind::File.as_ref(),
        name.is_none().then_some(dto.folder_id),
        name,
        &parse_file_order_by(dto.order_by.as_deref()),
        dto.page,
        dto.page_size,
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;

    let mut items = Vec::with_capacity(uploads.len());
    for upload in uploads {
        items.push(upload_service::file_dto(context, upload).await?);
    }
    let used_bytes = upload_repository::used_bytes(context, user_id, UploadKind::File.as_ref())
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        FileListDTO {
            items,
            count,
            used_bytes,
            quota_bytes: upload_service::quota_for(user, UploadKind::File),
        },
    ))
}

fn parse_file_order_by(order_by: Option<&str>) -> Vec<(UploadOrderByField, SortOrder)> {
    parse_order_by(order_by, |field| match field {
        "name" => Some(UploadOrderByField::Name),
        "size" => Some(UploadOrderByField::Size),
        "created_at" => Some(UploadOrderByField::CreatedAt),
        _ => None,
    })
}
