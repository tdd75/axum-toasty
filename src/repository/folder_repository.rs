use eyre::Result;
use toasty::stmt::{List, Query};
use uuid::Uuid;

use crate::core::context::Context;
use crate::model::folder::Folder;
use crate::util::text::nfc;

pub async fn create(context: &Context, folder: Folder) -> Result<Folder> {
    let mut txn = context.txn();
    Ok(Folder::create()
        .user_id(folder.user_id)
        .parent_id(folder.parent_id)
        .name(nfc(&folder.name))
        .created_at(chrono::Utc::now().to_rfc3339())
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_id(context: &Context, id: Uuid) -> Result<Option<Folder>> {
    let mut txn = context.txn();
    Ok(Folder::filter(Folder::fields().id().eq(id))
        .first()
        .exec(&mut txn)
        .await?)
}

/// Every folder of a user; folder trees are small enough to walk in memory.
pub async fn find_by_user(context: &Context, user_id: Uuid) -> Result<Vec<Folder>> {
    let mut txn = context.txn();
    Ok(Query::<List<Folder>>::all()
        .filter(Folder::fields().user_id().eq(user_id))
        .order_by(Folder::fields().name().asc())
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_share_token(context: &Context, token: &str) -> Result<Option<Folder>> {
    let mut txn = context.txn();
    Ok(Folder::filter(Folder::fields().share_token().eq(token))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn update_share_token(
    context: &Context,
    mut folder: Folder,
    share_token: Option<String>,
) -> Result<Folder> {
    let mut txn = context.txn();
    folder
        .update()
        .share_token(share_token)
        .exec(&mut txn)
        .await?;
    Ok(folder)
}

pub async fn update_name(context: &Context, mut folder: Folder, name: String) -> Result<Folder> {
    let mut txn = context.txn();
    folder.update().name(nfc(&name)).exec(&mut txn).await?;
    Ok(folder)
}

pub async fn update_parent(
    context: &Context,
    mut folder: Folder,
    parent_id: Option<Uuid>,
) -> Result<Folder> {
    let mut txn = context.txn();
    folder.update().parent_id(parent_id).exec(&mut txn).await?;
    Ok(folder)
}

pub async fn delete_by_ids(context: &Context, ids: &[Uuid]) -> Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let mut txn = context.txn();
    Query::<List<Folder>>::all()
        .filter(Folder::fields().id().in_list(ids.to_vec()))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
