use std::collections::{HashMap, HashSet};

use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::UploadKind,
    core::{context::Context, dto::error_dto::ErrorDTO},
    dto::folder_dto::FolderRefDTO,
    model::folder::Folder,
    repository::{folder_repository, upload_repository},
    service::upload_service,
};

const MAX_NAME_CHARS: usize = 255;

fn user_id(context: &Context) -> i32 {
    context
        .user
        .as_ref()
        .map(|user| user.id)
        .unwrap_or_default()
}

pub fn not_found(context: &Context) -> ErrorDTO {
    ErrorDTO::new(
        StatusCode::NOT_FOUND,
        t!("folder.not_found", locale = &context.locale).to_string(),
    )
}

/// A shared folder with every folder of its owner, to walk the shared tree.
pub struct SharedTree {
    pub root: Folder,
    pub folders: Vec<Folder>,
    ids: HashSet<i32>,
}

impl SharedTree {
    /// Whether the folder is the shared one or nested inside it.
    pub fn contains(&self, folder_id: i32) -> bool {
        self.ids.contains(&folder_id)
    }
}

/// The folder shared under `token`, or `404`.
pub async fn find_shared(context: &Context, token: &str) -> Result<SharedTree, ErrorDTO> {
    let root = folder_repository::find_by_share_token(context, token)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .ok_or_else(|| not_found(context))?;
    let folders = folder_repository::find_by_user(context, root.user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let ids = with_descendants(&folders, &[root.id]).into_iter().collect();
    Ok(SharedTree { root, folders, ids })
}

/// A folder of the current user, or `404`.
pub async fn find_owned(context: &Context, id: i32) -> Result<Folder, ErrorDTO> {
    folder_repository::find_by_id(context, id)
        .await
        .map_err(ErrorDTO::map_internal_error)?
        .filter(|folder| folder.user_id == user_id(context))
        .ok_or_else(|| {
            ErrorDTO::new(
                StatusCode::NOT_FOUND,
                t!("folder.not_found", locale = &context.locale).to_string(),
            )
        })
}

/// Checks that an optional destination folder belongs to the current user.
pub async fn ensure_target(context: &Context, folder_id: Option<i32>) -> Result<(), ErrorDTO> {
    if let Some(id) = folder_id {
        find_owned(context, id).await?;
    }
    Ok(())
}

/// Trims a file or folder name and rejects empty, overlong or path-like names.
pub fn validate_name(context: &Context, name: &str) -> Result<String, ErrorDTO> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_CHARS || name.contains(['/', '\\']) {
        return Err(ErrorDTO::new(
            StatusCode::BAD_REQUEST,
            t!("file.name_invalid", locale = &context.locale).to_string(),
        ));
    }
    Ok(name.to_string())
}

/// The given folders and everything nested inside them.
pub fn with_descendants(folders: &[Folder], roots: &[i32]) -> Vec<i32> {
    let mut children: HashMap<i32, Vec<i32>> = HashMap::new();
    for folder in folders {
        if let Some(parent) = folder.parent_id {
            children.entry(parent).or_default().push(folder.id);
        }
    }
    let mut seen = HashSet::new();
    let mut stack: Vec<i32> = roots.to_vec();
    while let Some(id) = stack.pop() {
        if seen.insert(id) {
            stack.extend(children.get(&id).into_iter().flatten());
        }
    }
    let mut ids: Vec<i32> = seen.into_iter().collect();
    ids.sort_unstable();
    ids
}

/// Ancestors of a folder from the top level down, ending with the folder itself.
pub fn path(folders: &[Folder], folder_id: i32) -> Vec<FolderRefDTO> {
    let by_id: HashMap<i32, &Folder> = folders.iter().map(|folder| (folder.id, folder)).collect();
    let mut path = Vec::new();
    let mut current = Some(folder_id);
    while let Some(id) = current {
        let Some(folder) = by_id.get(&id) else { break };
        // A cycle cannot be created through the API, but never loop forever.
        if path.len() > folders.len() {
            break;
        }
        path.push(FolderRefDTO {
            id: folder.id,
            name: folder.name.clone(),
        });
        current = folder.parent_id;
    }
    path.reverse();
    path
}

/// Deletes folders with their subfolders, files and stored objects.
pub async fn delete_folders(context: &Context, roots: &[i32]) -> Result<(), ErrorDTO> {
    let user_id = user_id(context);
    let folders = folder_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let ids = with_descendants(&folders, roots);
    let uploads = upload_repository::find_attached_in_folders(
        context,
        user_id,
        UploadKind::File.as_ref(),
        &ids,
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    let object_keys: Vec<String> = uploads
        .iter()
        .map(|upload| upload.object_key.clone())
        .collect();
    upload_repository::delete_by_object_keys(context, &object_keys)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    folder_repository::delete_by_ids(context, &ids)
        .await
        .map_err(ErrorDTO::map_internal_error)?;

    if !uploads.is_empty() {
        let storage = upload_service::storage(context)?;
        let keys = uploads
            .into_iter()
            .flat_map(|upload| std::iter::once(upload.object_key).chain(upload.thumbnail_key));
        storage.delete_many(keys).await;
    }
    Ok(())
}
