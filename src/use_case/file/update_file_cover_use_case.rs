use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::{THUMBNAIL_MAX_SOURCE_BYTES, UploadKind},
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::{FileCoverDTO, FileDTO},
    model::upload::Upload,
    service::{cover_service, upload_service},
    util::thumbnail,
};

/// Sets the file's cover, shown as its thumbnail, from an uploaded picture or a library image.
pub async fn execute(
    context: &Context,
    id: i32,
    dto: FileCoverDTO,
) -> Result<ResponseDTO<FileDTO>, ErrorDTO> {
    let file = upload_service::find_attached(context, id, UploadKind::File).await?;
    let (source, uploaded) = match (dto.upload_id, dto.file_id) {
        (Some(upload_id), None) => (
            upload_service::attach(context, upload_id, UploadKind::Cover).await?,
            true,
        ),
        (None, Some(file_id)) => (
            upload_service::find_attached(context, file_id, UploadKind::File).await?,
            false,
        ),
        _ => return Err(bad_request(context, "file.cover.source_required")),
    };

    let rendered = render(context, &source).await;
    if uploaded {
        upload_service::delete_files(context, vec![source]).await?;
    }
    let rendered = rendered?;

    let file = cover_service::save(context, file, rendered).await?;
    Ok(ResponseDTO::new(
        StatusCode::OK,
        upload_service::file_dto(context, file).await?,
    ))
}

async fn render(context: &Context, source: &Upload) -> Result<thumbnail::Thumbnail, ErrorDTO> {
    if !source.content_type.starts_with("image/") || source.size > THUMBNAIL_MAX_SOURCE_BYTES {
        return Err(bad_request(context, "file.cover.not_image"));
    }
    let bytes = upload_service::storage(context)?
        .read(&source.object_key)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    tokio::task::spawn_blocking(move || thumbnail::render_cover(&bytes))
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok()
        .ok_or_else(|| bad_request(context, "file.cover.not_image"))
}

fn bad_request(context: &Context, key: &str) -> ErrorDTO {
    ErrorDTO::new(
        StatusCode::BAD_REQUEST,
        t!(key, locale = &context.locale).to_string(),
    )
}
