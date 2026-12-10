use eyre::Result;
use toasty::stmt::{List, Query};

use crate::constant::PLAYLIST_KIND_LIKED;
use crate::core::context::Context;
use crate::model::playlist::Playlist;

pub async fn find_by_user(context: &Context, user_id: i32) -> Result<Vec<Playlist>> {
    let mut txn = context.txn();
    Ok(Query::<List<Playlist>>::all()
        .filter(Playlist::fields().user_id().eq(user_id))
        .order_by(Playlist::fields().id().asc())
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_id(context: &Context, id: i32) -> Result<Option<Playlist>> {
    let mut txn = context.txn();
    Ok(Playlist::filter(Playlist::fields().id().eq(id))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn find_liked(context: &Context, user_id: i32) -> Result<Option<Playlist>> {
    let mut txn = context.txn();
    Ok(Playlist::filter(Playlist::fields().user_id().eq(user_id))
        .filter(Playlist::fields().kind().eq(PLAYLIST_KIND_LIKED))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn create(context: &Context, playlist: Playlist) -> Result<Playlist> {
    let mut txn = context.txn();
    Ok(Playlist::create()
        .user_id(playlist.user_id)
        .name(playlist.name)
        .kind(playlist.kind)
        .created_at(playlist.created_at)
        .exec(&mut txn)
        .await?)
}

pub async fn update_name(
    context: &Context,
    mut playlist: Playlist,
    name: String,
) -> Result<Playlist> {
    let mut txn = context.txn();
    playlist.update().name(name).exec(&mut txn).await?;
    Ok(playlist)
}

pub async fn delete_by_ids(context: &Context, ids: &[i32]) -> Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let mut txn = context.txn();
    Query::<List<Playlist>>::all()
        .filter(Playlist::fields().id().in_list(ids.to_vec()))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
