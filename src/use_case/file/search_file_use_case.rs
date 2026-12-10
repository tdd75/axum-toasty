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
    let extensions: Vec<&str> = dto
        .ext
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(|ext| ext.trim().trim_start_matches('.'))
        .filter(|ext| !ext.is_empty())
        .collect();
    let content_type_prefixes = dto.media.map(|media| media.content_type_prefixes());
    let everywhere = name.is_some() || !extensions.is_empty() || content_type_prefixes.is_some();
    if !everywhere {
        folder_service::ensure_target(context, dto.folder_id).await?;
    }
    let (uploads, count) = upload_repository::search_by_user(
        context,
        user_id,
        UploadKind::File.as_ref(),
        (!everywhere).then_some(dto.folder_id),
        name,
        &extensions,
        content_type_prefixes,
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
    let (used_bytes, extensions) =
        upload_repository::used_bytes_and_extensions(context, user_id, UploadKind::File.as_ref())
            .await
            .map_err(ErrorDTO::map_internal_error)?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        FileListDTO {
            items,
            count,
            used_bytes,
            extensions,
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
