use eyre::Result;
use toasty::stmt::{List, Query};

use crate::core::context::Context;
use crate::model::playlist_item::PlaylistItem;

/// Items of the given playlists, oldest first.
pub async fn find_by_playlists(
    context: &Context,
    playlist_ids: &[i32],
) -> Result<Vec<PlaylistItem>> {
    if playlist_ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut txn = context.txn();
    Ok(Query::<List<PlaylistItem>>::all()
        .filter(
            PlaylistItem::fields()
                .playlist_id()
                .in_list(playlist_ids.to_vec()),
        )
        .order_by(PlaylistItem::fields().id().asc())
        .exec(&mut txn)
        .await?)
}

pub async fn create_many(context: &Context, playlist_id: i32, upload_ids: &[i32]) -> Result<()> {
    let mut txn = context.txn();
    let created_at = chrono::Utc::now().to_rfc3339();
    for upload_id in upload_ids {
        PlaylistItem::create()
            .playlist_id(playlist_id)
            .upload_id(*upload_id)
            .created_at(created_at.clone())
            .exec(&mut txn)
            .await?;
    }
    Ok(())
}

pub async fn delete_uploads(context: &Context, playlist_id: i32, upload_ids: &[i32]) -> Result<()> {
    if upload_ids.is_empty() {
        return Ok(());
    }
    let mut txn = context.txn();
    Query::<List<PlaylistItem>>::all()
        .filter(PlaylistItem::fields().playlist_id().eq(playlist_id))
        .filter(
            PlaylistItem::fields()
                .upload_id()
                .in_list(upload_ids.to_vec()),
        )
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_playlists(context: &Context, playlist_ids: &[i32]) -> Result<()> {
    if playlist_ids.is_empty() {
        return Ok(());
    }
    let mut txn = context.txn();
    Query::<List<PlaylistItem>>::all()
        .filter(
            PlaylistItem::fields()
                .playlist_id()
                .in_list(playlist_ids.to_vec()),
        )
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
