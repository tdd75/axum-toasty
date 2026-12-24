use std::collections::HashMap;
use uuid::Uuid;

use eyre::Result;
use toasty::Executor;
use toasty::stmt::{List, Query};

use crate::core::context::Context;
use crate::core::db::ordering::SortOrder;
use crate::core::db::pagination::calculate_offset;
use crate::model::upload::Upload;
use crate::util::text::nfc;

pub async fn create(context: &Context, upload: Upload) -> Result<Upload> {
    let mut txn = context.txn();

    Ok(Upload::create()
        .user_id(upload.user_id)
        .kind(upload.kind)
        .object_key(upload.object_key)
        .folder_id(upload.folder_id)
        .name(upload.name.as_deref().map(nfc))
        .thumbnail_key(upload.thumbnail_key)
        .storyboard_key(upload.storyboard_key)
        .share_token(upload.share_token)
        .content_type(upload.content_type)
        .size(upload.size)
        .status(upload.status)
        .created_at(chrono::Utc::now().to_rfc3339())
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_id(context: &Context, id: Uuid) -> Result<Option<Upload>> {
    let mut txn = context.txn();
    Ok(Upload::filter(Upload::fields().id().eq(id))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_object_key(context: &Context, object_key: &str) -> Result<Option<Upload>> {
    let mut txn = context.txn();
    Ok(Query::<List<Upload>>::all()
        .filter(Upload::fields().object_key().eq(object_key))
        .exec(&mut txn)
        .await?
        .into_iter()
        .next())
}

pub async fn find_by_share_token(context: &Context, token: &str) -> Result<Option<Upload>> {
    let mut txn = context.txn();
    Ok(Upload::filter(Upload::fields().share_token().eq(token))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_user(context: &Context, user_id: Uuid) -> Result<Vec<Upload>> {
    let mut txn = context.txn();
    Ok(Query::<List<Upload>>::all()
        .filter(Upload::fields().user_id().eq(user_id))
        .exec(&mut txn)
        .await?)
}

pub async fn find_stale(
    context: &Context,
    status: &str,
    created_before: &str,
) -> Result<Vec<Upload>> {
    let mut txn = context.txn();
    Ok(Query::<List<Upload>>::all()
        .filter(Upload::fields().status().eq(status))
        .filter(Upload::fields().created_at().lt(created_before))
        .exec(&mut txn)
        .await?)
}

/// The user's exports queued or running since `created_after`, oldest first.
pub async fn find_unfinished_exports(
    context: &Context,
    user_id: Uuid,
    kind: &str,
    status: &str,
    created_after: &str,
) -> Result<Vec<Upload>> {
    let mut txn = context.txn();
    let mut uploads = Query::<List<Upload>>::all()
        .filter(Upload::fields().user_id().eq(user_id))
        .filter(Upload::fields().kind().eq(kind))
        .filter(Upload::fields().status().eq(status))
        .filter(Upload::fields().created_at().gt(created_after))
        .exec(&mut txn)
        .await?;
    uploads.sort_by_key(|upload| upload.id);
    Ok(uploads)
}

pub async fn update_thumbnail(
    context: &Context,
    mut upload: Upload,
    thumbnail_key: &str,
) -> Result<Upload> {
    let mut txn = context.txn();
    upload
        .update()
        .thumbnail_key(Some(thumbnail_key.to_string()))
        .exec(&mut txn)
        .await?;
    Ok(upload)
}

pub async fn update_storyboard(
    context: &Context,
    mut upload: Upload,
    storyboard_key: &str,
) -> Result<Upload> {
    let mut txn = context.txn();
    upload
        .update()
        .storyboard_key(Some(storyboard_key.to_string()))
        .exec(&mut txn)
        .await?;
    Ok(upload)
}

pub async fn update_share_token(
    context: &Context,
    mut upload: Upload,
    share_token: Option<String>,
) -> Result<Upload> {
    let mut txn = context.txn();
    upload
        .update()
        .share_token(share_token)
        .exec(&mut txn)
        .await?;
    Ok(upload)
}

pub async fn update_name(context: &Context, mut upload: Upload, name: String) -> Result<Upload> {
    let mut txn = context.txn();
    upload
        .update()
        .name(Some(nfc(&name)))
        .exec(&mut txn)
        .await?;
    Ok(upload)
}

pub async fn update_folder(
    context: &Context,
    mut upload: Upload,
    folder_id: Option<Uuid>,
) -> Result<Upload> {
    let mut txn = context.txn();
    upload.update().folder_id(folder_id).exec(&mut txn).await?;
    Ok(upload)
}

/// Points an upload at new content after it changed elsewhere.
pub async fn update_content(
    context: &Context,
    mut upload: Upload,
    content_type: String,
    size: i64,
) -> Result<Upload> {
    let mut txn = context.txn();
    upload
        .update()
        .content_type(content_type)
        .size(size)
        .thumbnail_key(None)
        .storyboard_key(None)
        .exec(&mut txn)
        .await?;
    Ok(upload)
}

pub async fn update_status(context: &Context, mut upload: Upload, status: &str) -> Result<Upload> {
    let mut txn = context.txn();
    upload.update().status(status).exec(&mut txn).await?;
    Ok(upload)
}

pub async fn delete_by_object_keys(context: &Context, object_keys: &[String]) -> Result<()> {
    if object_keys.is_empty() {
        return Ok(());
    }

    let mut txn = context.txn();
    Query::<List<Upload>>::all()
        .filter(Upload::fields().object_key().in_list(object_keys.to_vec()))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub enum UploadOrderByField {
    Name,
    Size,
    CreatedAt,
}

/// `folder` limits the search to one folder (`Some(None)` is the top level); `None` searches all.
#[allow(clippy::too_many_arguments)]
pub async fn search_by_user(
    context: &Context,
    user_id: Uuid,
    kind: &str,
    folder: Option<Option<Uuid>>,
    name: Option<&str>,
    extensions: &[&str],
    content_type_prefixes: Option<&[&str]>,
    order_by: &[(UploadOrderByField, SortOrder)],
    page: Option<u64>,
    page_size: Option<u64>,
) -> Result<(Vec<Upload>, usize)> {
    let mut txn = context.txn();
    let mut query = Query::<List<Upload>>::all()
        .filter(Upload::fields().user_id().eq(user_id))
        .filter(Upload::fields().kind().eq(kind))
        .filter(
            Upload::fields()
                .status()
                .eq(crate::constant::UPLOAD_STATUS_ATTACHED),
        );
    match folder {
        Some(Some(folder_id)) => {
            query = query.filter(Upload::fields().folder_id().eq(Some(folder_id)));
        }
        Some(None) => query = query.filter(Upload::fields().folder_id().is_none()),
        None => {}
    }
    if let Some(prefixes) = content_type_prefixes {
        let matches = prefixes
            .iter()
            .map(|prefix| {
                Upload::fields()
                    .content_type()
                    .starts_with(prefix.to_string())
            })
            .reduce(|any, next| any.or(next));
        if let Some(matches) = matches {
            query = query.filter(matches);
        }
    }
    // Postgres needs ILIKE to ignore case; SQLite's LIKE already does.
    let native_ilike = txn.capability().native_ilike;
    let name_like = |pattern: String| {
        if native_ilike {
            Upload::fields().name().ilike(pattern)
        } else {
            Upload::fields().name().like_with_escape(pattern, '\\')
        }
    };
    if let Some(name) = name {
        query = query.filter(name_like(format!("%{}%", escape_like(&nfc(name)))));
    }
    let any_extension = extensions
        .iter()
        .map(|extension| name_like(format!("%.{}", escape_like(&nfc(extension)))))
        .reduce(|any, next| any.or(next));
    if let Some(any_extension) = any_extension {
        query = query.filter(any_extension);
    }
    let total_count = query.clone().count().exec(&mut txn).await? as usize;

    for (field, order) in order_by {
        query = match (field, order) {
            (UploadOrderByField::Name, SortOrder::Asc) => {
                query.order_by(Upload::fields().name().asc())
            }
            (UploadOrderByField::Name, SortOrder::Desc) => {
                query.order_by(Upload::fields().name().desc())
            }
            (UploadOrderByField::Size, SortOrder::Asc) => {
                query.order_by(Upload::fields().size().asc())
            }
            (UploadOrderByField::Size, SortOrder::Desc) => {
                query.order_by(Upload::fields().size().desc())
            }
            (UploadOrderByField::CreatedAt, SortOrder::Asc) => {
                query.order_by(Upload::fields().id().asc())
            }
            (UploadOrderByField::CreatedAt, SortOrder::Desc) => {
                query.order_by(Upload::fields().id().desc())
            }
        };
    }
    let mut query = query.order_by(Upload::fields().id().desc());
    if let Some(page_size) = page_size {
        query = query.limit(page_size as usize);
        let offset = calculate_offset(page, page_size) as usize;
        if offset > 0 {
            query = query.offset(offset);
        }
    }
    Ok((query.exec(&mut txn).await?, total_count))
}

/// Makes `%`, `_` and `\` match literally; `\` is also the default LIKE escape in Postgres.
fn escape_like(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

pub async fn delete(context: &Context, upload: Upload) -> Result<()> {
    let mut txn = context.txn();
    upload.delete().exec(&mut txn).await?;
    Ok(())
}

pub async fn find_attached_by_ids(
    context: &Context,
    user_id: Uuid,
    kind: &str,
    ids: &[Uuid],
) -> Result<Vec<Upload>> {
    let mut txn = context.txn();
    Ok(Query::<List<Upload>>::all()
        .filter(Upload::fields().id().in_list(ids.to_vec()))
        .filter(Upload::fields().user_id().eq(user_id))
        .filter(Upload::fields().kind().eq(kind))
        .filter(
            Upload::fields()
                .status()
                .eq(crate::constant::UPLOAD_STATUS_ATTACHED),
        )
        .order_by(Upload::fields().id().desc())
        .exec(&mut txn)
        .await?)
}

pub async fn find_attached_in_folders(
    context: &Context,
    user_id: Uuid,
    kind: &str,
    folder_ids: &[Uuid],
) -> Result<Vec<Upload>> {
    if folder_ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut txn = context.txn();
    Ok(Query::<List<Upload>>::all()
        .filter(Upload::fields().user_id().eq(user_id))
        .filter(Upload::fields().kind().eq(kind))
        .filter(
            Upload::fields()
                .status()
                .eq(crate::constant::UPLOAD_STATUS_ATTACHED),
        )
        .filter(
            Upload::fields()
                .folder_id()
                .in_list(folder_ids.iter().map(|id| Some(*id)).collect::<Vec<_>>()),
        )
        .exec(&mut txn)
        .await?)
}

/// Attached uploads directly inside one folder; `None` is the top level.
pub async fn find_attached_in_folder(
    context: &Context,
    user_id: Uuid,
    kind: &str,
    folder_id: Option<Uuid>,
) -> Result<Vec<Upload>> {
    let mut txn = context.txn();
    let query = Query::<List<Upload>>::all()
        .filter(Upload::fields().user_id().eq(user_id))
        .filter(Upload::fields().kind().eq(kind))
        .filter(
            Upload::fields()
                .status()
                .eq(crate::constant::UPLOAD_STATUS_ATTACHED),
        );
    let query = match folder_id {
        Some(id) => query.filter(Upload::fields().folder_id().eq(Some(id))),
        None => query.filter(Upload::fields().folder_id().is_none()),
    };
    Ok(query.exec(&mut txn).await?)
}

pub async fn find_attached_without_thumbnail(context: &Context, kind: &str) -> Result<Vec<Upload>> {
    let mut txn = context.txn();
    Ok(Query::<List<Upload>>::all()
        .filter(Upload::fields().kind().eq(kind))
        .filter(
            Upload::fields()
                .status()
                .eq(crate::constant::UPLOAD_STATUS_ATTACHED),
        )
        .filter(Upload::fields().thumbnail_key().is_none())
        .exec(&mut txn)
        .await?)
}

pub async fn find_attached_without_storyboard(
    context: &Context,
    kind: &str,
) -> Result<Vec<Upload>> {
    let mut txn = context.txn();
    Ok(Query::<List<Upload>>::all()
        .filter(Upload::fields().kind().eq(kind))
        .filter(
            Upload::fields()
                .status()
                .eq(crate::constant::UPLOAD_STATUS_ATTACHED),
        )
        .filter(Upload::fields().storyboard_key().is_none())
        .exec(&mut txn)
        .await?)
}

/// Bytes a user holds for a kind, counting uploads still in progress.
pub async fn used_bytes(context: &Context, user_id: Uuid, kind: &str) -> Result<u64> {
    let uploads = counted_uploads(context, user_id, kind).await?;
    Ok(uploads.iter().map(|upload| upload.size.max(0) as u64).sum())
}

/// Bytes used, as for quotas, and the extensions of attached uploads, most common first.
pub async fn used_bytes_and_extensions(
    context: &Context,
    user_id: Uuid,
    kind: &str,
) -> Result<(u64, Vec<String>)> {
    let uploads = counted_uploads(context, user_id, kind).await?;
    let used = uploads.iter().map(|upload| upload.size.max(0) as u64).sum();
    let mut counts = std::collections::HashMap::<String, usize>::new();
    for upload in &uploads {
        if upload.status != crate::constant::UPLOAD_STATUS_ATTACHED {
            continue;
        }
        if let Some(extension) = upload.name.as_deref().and_then(extension_of) {
            *counts.entry(extension).or_default() += 1;
        }
    }
    let mut extensions: Vec<_> = counts.into_iter().collect();
    extensions.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Ok((
        used,
        extensions
            .into_iter()
            .map(|(extension, _)| extension)
            .collect(),
    ))
}

fn extension_of(name: &str) -> Option<String> {
    let (stem, extension) = name.rsplit_once('.')?;
    (!stem.is_empty()
        && (1..=10).contains(&extension.chars().count())
        && extension.chars().all(char::is_alphanumeric))
    .then(|| extension.to_lowercase())
}

async fn counted_uploads(context: &Context, user_id: Uuid, kind: &str) -> Result<Vec<Upload>> {
    let mut txn = context.txn();
    Ok(Query::<List<Upload>>::all()
        .filter(Upload::fields().user_id().eq(user_id))
        .filter(Upload::fields().kind().eq(kind))
        .filter(Upload::fields().status().in_list(vec![
            crate::constant::UPLOAD_STATUS_ATTACHED.to_string(),
            crate::constant::UPLOAD_STATUS_PENDING.to_string(),
        ]))
        .exec(&mut txn)
        .await?)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct UploadUsage {
    pub file_count: u64,
    /// Includes uploads still in progress, matching quota checks.
    pub used_bytes: u64,
    pub shared_count: u64,
}

impl UploadUsage {
    fn add(&mut self, upload: &Upload) {
        self.used_bytes += upload.size.max(0) as u64;
        if upload.status == crate::constant::UPLOAD_STATUS_ATTACHED {
            self.file_count += 1;
        }
        if upload.share_token.is_some() {
            self.shared_count += 1;
        }
    }
}

fn live_uploads(kind: &str) -> Query<List<Upload>> {
    Query::<List<Upload>>::all()
        .filter(Upload::fields().kind().eq(kind))
        .filter(Upload::fields().status().in_list(vec![
            crate::constant::UPLOAD_STATUS_ATTACHED.to_string(),
            crate::constant::UPLOAD_STATUS_PENDING.to_string(),
        ]))
}

pub async fn usage_by_users(
    context: &Context,
    user_ids: &[Uuid],
    kind: &str,
) -> Result<HashMap<Uuid, UploadUsage>> {
    let mut usage = HashMap::new();
    if user_ids.is_empty() {
        return Ok(usage);
    }
    let mut txn = context.txn();
    let uploads = live_uploads(kind)
        .filter(Upload::fields().user_id().in_list(user_ids.to_vec()))
        .exec(&mut txn)
        .await?;
    for upload in &uploads {
        usage
            .entry(upload.user_id)
            .or_insert_with(UploadUsage::default)
            .add(upload);
    }
    Ok(usage)
}

pub async fn total_usage(context: &Context, kind: &str) -> Result<UploadUsage> {
    let mut txn = context.txn();
    let uploads = live_uploads(kind).exec(&mut txn).await?;
    let mut usage = UploadUsage::default();
    for upload in &uploads {
        usage.add(upload);
    }
    Ok(usage)
}
