use std::collections::HashMap;

use axum::http::StatusCode;
use chrono::{DateTime, Datelike, FixedOffset, Utc};
use uuid::Uuid;

use crate::{
    constant::UploadKind,
    core::{
        context::Context,
        db::ordering::{SortOrder, parse_order_by},
        dto::{error_dto::ErrorDTO, response_dto::ResponseDTO},
    },
    dto::file_dto::{FileGroupBy, FileListDTO, FileSearchParamsDTO},
    model::{upload::Upload, user::User},
    repository::{
        folder_repository,
        upload_repository::{self, UploadOrderByField},
    },
    service::{folder_service, upload_service},
    util::text::{natural_cmp, nfc},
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
    // Groups are sorted here, so every page is loaded and the page is cut afterwards.
    let grouped = dto.group_by.is_some();
    // Folder groups match the name against the whole path, done after loading the folders.
    let path_search = dto.group_by == Some(FileGroupBy::Folder);
    let (uploads, count) = upload_repository::search_by_user(
        context,
        user_id,
        UploadKind::File.as_ref(),
        (!everywhere).then_some(dto.folder_id),
        name.filter(|_| !path_search),
        &extensions,
        content_type_prefixes,
        &parse_file_order_by(dto.order_by.as_deref()),
        dto.page.filter(|_| !grouped),
        dto.page_size.filter(|_| !grouped),
    )
    .await
    .map_err(ErrorDTO::map_internal_error)?;
    let (uploads, count) = match dto.group_by {
        Some(group_by) => {
            let paths = if path_search {
                folder_paths(context, user_id).await?
            } else {
                HashMap::new()
            };
            let mut uploads = sort_into_groups(uploads, group_by, &paths, dto.utc_offset);
            if let Some(name) = name.filter(|_| path_search) {
                let needle = path_text(name);
                uploads.retain(|upload| path_text(&full_path(upload, &paths)).contains(&needle));
            }
            let count = uploads.len();
            (page_of(uploads, dto.page, dto.page_size), count)
        }
        None => (uploads, count),
    };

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

/// Each folder's path of names from the top level down, by folder id.
async fn folder_paths(
    context: &Context,
    user_id: Uuid,
) -> Result<HashMap<Uuid, Vec<String>>, ErrorDTO> {
    let folders = folder_repository::find_by_user(context, user_id)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let parents: HashMap<_, _> = folders
        .iter()
        .map(|folder| (folder.id, (folder.parent_id, folder.name.clone())))
        .collect();
    let path = |mut id: Option<Uuid>| {
        let mut names = Vec::new();
        // Bounded by the folder count, in case a cycle ever slips in.
        while let Some((parent, name)) = id.and_then(|id| parents.get(&id)) {
            if names.len() > parents.len() {
                break;
            }
            names.push(name.clone());
            id = *parent;
        }
        names.reverse();
        names
    };
    Ok(folders
        .iter()
        .map(|folder| (folder.id, path(Some(folder.id))))
        .collect())
}

fn full_path(upload: &Upload, paths: &HashMap<Uuid, Vec<String>>) -> String {
    let mut parts = upload
        .folder_id
        .and_then(|id| paths.get(&id))
        .cloned()
        .unwrap_or_default();
    parts.push(upload.name.clone().unwrap_or_default());
    parts.join("/")
}

/// Lowercase and without spaces around `/`, so `Books / Novels` matches `books/novels`.
fn path_text(text: &str) -> String {
    nfc(text)
        .to_lowercase()
        .split('/')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("/")
}

fn page_of(uploads: Vec<Upload>, page: Option<u64>, page_size: Option<u64>) -> Vec<Upload> {
    let Some(size) = page_size else {
        return uploads;
    };
    let skip = page.unwrap_or(1).saturating_sub(1).saturating_mul(size) as usize;
    uploads.into_iter().skip(skip).take(size as usize).collect()
}

/// What a file is grouped and ordered by; files compare by this first, then by name.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum GroupKey {
    Rank(i64),
    Path(Vec<String>),
    Type(bool, String),
}

fn sort_into_groups(
    uploads: Vec<Upload>,
    group_by: FileGroupBy,
    paths: &HashMap<Uuid, Vec<String>>,
    utc_offset: Option<i32>,
) -> Vec<Upload> {
    let offset = FixedOffset::east_opt(utc_offset.unwrap_or(0) * 60)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
    let today = Utc::now().with_timezone(&offset).date_naive();
    let key = |upload: &Upload| -> GroupKey {
        let name = upload.name.as_deref().unwrap_or_default();
        match group_by {
            FileGroupBy::Folder => GroupKey::Path(
                upload
                    .folder_id
                    .and_then(|id| paths.get(&id))
                    .map(|path| path.iter().map(|part| part.to_lowercase()).collect())
                    .unwrap_or_default(),
            ),
            FileGroupBy::Type => {
                let ext = name
                    .rsplit_once('.')
                    .map(|(_, ext)| ext.to_uppercase())
                    .unwrap_or_default();
                GroupKey::Type(ext.is_empty(), ext)
            }
            FileGroupBy::Size => GroupKey::Rank(-(size_range(upload.size) as i64)),
            FileGroupBy::Date => {
                let Ok(created) = DateTime::parse_from_rfc3339(&upload.created_at) else {
                    return GroupKey::Rank(i64::MAX);
                };
                let day = created.with_timezone(&offset).date_naive();
                let days = (today - day).num_days();
                // The four recent ranges first, then months from the newest.
                GroupKey::Rank(match days {
                    ..=0 => 0,
                    1 => 1,
                    2..7 => 2,
                    7..30 => 3,
                    _ => {
                        4 + (today.year() as i64 * 12 + today.month() as i64)
                            - (day.year() as i64 * 12 + day.month() as i64)
                    }
                })
            }
        }
    };
    let mut keyed: Vec<_> = uploads
        .into_iter()
        .map(|upload| (key(&upload), upload))
        .collect();
    keyed.sort_by(|(key_a, a), (key_b, b)| {
        key_a
            .cmp(key_b)
            .then_with(|| {
                natural_cmp(
                    a.name.as_deref().unwrap_or_default(),
                    b.name.as_deref().unwrap_or_default(),
                )
            })
            .then_with(|| b.id.cmp(&a.id))
    });
    keyed.into_iter().map(|(_, upload)| upload).collect()
}

/// File Explorer's size ranges, from 0 (up to 16 KB) to 5 (over 4 GB).
fn size_range(size: i64) -> u8 {
    const LIMITS: [i64; 5] = [16 << 10, 1 << 20, 128 << 20, 1 << 30, 4 << 30];
    LIMITS.iter().take_while(|limit| size >= **limit).count() as u8
}
