use std::time::Duration;

use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

use crate::{
    constant::{UPLOAD_STATUS_PENDING, UPLOAD_URL_EXPIRES_SECS, UploadKind},
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::upload_dto::{PresignUploadDTO, PresignedUploadDTO},
    model::upload::Upload,
    repository::upload_repository,
    service::{upload_service, user_service},
};

pub async fn execute(
    context: &Context,
    dto: PresignUploadDTO,
) -> Result<ResponseDTO<PresignedUploadDTO>, ErrorDTO> {
    let user = context.user.as_ref().ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::UNAUTHORIZED,
            t!("auth.user_not_authenticated", locale = &context.locale).to_string(),
        )
    })?;
    if dto.kind == UploadKind::File && !user_service::can_store_files(user) {
        return Err(ErrorDTO::new(
            StatusCode::FORBIDDEN,
            t!("upload.email_unverified", locale = &context.locale).to_string(),
        ));
    }
    let storage = upload_service::storage(context)?;
    let extension = upload_service::validate(
        context,
        dto.kind,
        &dto.content_type,
        dto.size,
        dto.file_name.as_deref(),
    )?;
    upload_service::check_quota(context, user, dto.kind, dto.size).await?;

    let object_key = format!(
        "{}/{}/{}.{}",
        dto.kind.as_ref(),
        user.id,
        Uuid::new_v4(),
        extension
    );
    let presigned = storage
        .presign_upload(
            &object_key,
            &dto.content_type,
            Duration::from_secs(UPLOAD_URL_EXPIRES_SECS),
        )
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    let upload = upload_repository::create(
        context,
        Upload {
            user_id: user.id,
            kind: dto.kind.as_ref().to_string(),
            object_key,
            name: dto.file_name,
            content_type: dto.content_type,
            size: dto.size as i64,
            status: UPLOAD_STATUS_PENDING.to_string(),
            ..Default::default()
        },
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;

    Ok(ResponseDTO::new(
        StatusCode::OK,
        PresignedUploadDTO {
            upload_id: upload.id,
            method: presigned.method,
            upload_url: presigned.url,
            headers: presigned.headers,
            expires_in: UPLOAD_URL_EXPIRES_SECS,
        },
    ))
}
