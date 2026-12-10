use axum::http::StatusCode;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::{
        file_dto::FileDTO,
        folder_dto::{FolderRefDTO, SharedFolderDTO, SharedFolderParamsDTO},
    },
    repository::upload_repository,
    service::{folder_service, upload_service},
};

/// One folder of a shared folder tree, for anyone with the link.
pub async fn execute(
    context: &Context,
    token: &str,
    params: SharedFolderParamsDTO,
) -> Result<ResponseDTO<SharedFolderDTO>, ErrorDTO> {
    let shared = folder_service::find_shared(context, token).await?;
    let folder_id = params.folder_id.unwrap_or(shared.root.id);
    if !shared.contains(folder_id) {
        return Err(folder_service::not_found(context));
    }
    let path = folder_service::path(&shared.folders, folder_id)
        .into_iter()
        .skip_while(|folder| folder.id != shared.root.id)
        .collect::<Vec<_>>();
    let name = path
        .last()
        .map(|folder| folder.name.clone())
        .unwrap_or_default();
    let mut folders: Vec<FolderRefDTO> = shared
        .folders
        .iter()
        .filter(|folder| folder.parent_id == Some(folder_id))
        .map(|folder| FolderRefDTO {
            id: folder.id,
            name: folder.name.clone(),
        })
        .collect();
    folders.sort_by_key(|folder| folder.name.to_lowercase());

    let mut uploads = upload_repository::find_attached_in_folder(
        context,
        shared.root.user_id,
        UploadKind::File.as_ref(),
        Some(folder_id),
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    uploads.sort_by_key(|upload| upload.name.clone().unwrap_or_default().to_lowercase());
    let mut files = Vec::with_capacity(uploads.len());
    for upload in uploads {
        let id = upload.id;
        files.push(FileDTO {
            share_token: None,
            download_url: Some(format!("/api/v1/share/folder/{token}/file/{id}/")),
            ..upload_service::file_dto(context, upload).await?
        });
    }
    Ok(ResponseDTO::new(
        StatusCode::OK,
        SharedFolderDTO {
            id: folder_id,
            name,
            path,
            folders,
            files,
        },
    ))
}
