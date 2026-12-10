use crate::{
    core::{context::Context, dto::error_dto::ErrorDTO},
    model::upload::Upload,
    repository::upload_repository,
    service::upload_service,
    util::thumbnail::Thumbnail,
};

/// Stores a rendered cover as the file's thumbnail, replacing any earlier one.
pub async fn save(context: &Context, file: Upload, cover: Thumbnail) -> Result<Upload, ErrorDTO> {
    let storage = upload_service::storage(context)?;
    // A new key each time, so browsers never show the old cover from cache.
    let key = format!(
        "thumb/{}.{}.{}",
        file.object_key,
        &uuid::Uuid::new_v4().simple().to_string()[..8],
        cover.extension
    );
    storage
        .write(&key, cover.bytes, cover.content_type)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    let old_key = file.thumbnail_key.clone();
    let file = upload_repository::update_thumbnail(context, file, &key)
        .await
        .map_err(ErrorDTO::map_internal_error)?;
    if let Some(old_key) = old_key {
        storage.delete_many([old_key]).await;
    }
    Ok(file)
}
