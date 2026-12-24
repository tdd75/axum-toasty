use eyre::Result;
use toasty::stmt::{List, Query};
use uuid::Uuid;

use crate::core::context::Context;
use crate::model::auth::passkey::Passkey;

pub async fn create(context: &Context, passkey: Passkey) -> Result<Passkey> {
    let mut txn = context.txn();
    Ok(Passkey::create()
        .user_id(passkey.user_id)
        .user_handle(passkey.user_handle)
        .credential_id(passkey.credential_id)
        .name(passkey.name)
        .credential(passkey.credential)
        .created_at(chrono::Utc::now().to_rfc3339())
        .last_used_at(passkey.last_used_at)
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_user(context: &Context, user_id: Uuid) -> Result<Vec<Passkey>> {
    let mut txn = context.txn();
    let mut passkeys = Passkey::filter(Passkey::fields().user_id().eq(user_id))
        .exec(&mut txn)
        .await?;
    passkeys.sort_by_key(|p| p.id);
    Ok(passkeys)
}

pub async fn find_by_credential_id(
    context: &Context,
    credential_id: &str,
) -> Result<Option<Passkey>> {
    let mut txn = context.txn();
    Ok(
        Passkey::filter(Passkey::fields().credential_id().eq(credential_id))
            .first()
            .exec(&mut txn)
            .await?,
    )
}

pub async fn find_by_id(context: &Context, id: Uuid) -> Result<Option<Passkey>> {
    let mut txn = context.txn();
    Ok(Passkey::filter(Passkey::fields().id().eq(id))
        .first()
        .exec(&mut txn)
        .await?)
}

/// Saves the credential state after a sign-in and stamps its use.
pub async fn record_use(context: &Context, mut passkey: Passkey, credential: String) -> Result<()> {
    let mut txn = context.txn();
    passkey
        .update()
        .credential(credential)
        .last_used_at(Some(chrono::Utc::now().to_rfc3339()))
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete(context: &Context, passkey: Passkey) -> Result<()> {
    let mut txn = context.txn();
    passkey.delete().exec(&mut txn).await?;
    Ok(())
}

pub async fn delete_by_user_id(context: &Context, user_id: Uuid) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<Passkey>>::all()
        .filter(Passkey::fields().user_id().eq(user_id))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
