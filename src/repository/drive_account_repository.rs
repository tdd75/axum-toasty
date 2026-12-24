use eyre::Result;
use toasty::stmt::{List, Query};
use uuid::Uuid;

use crate::core::context::Context;
use crate::model::drive_account::DriveAccount;

pub async fn find_by_user(context: &Context, user_id: Uuid) -> Result<Option<DriveAccount>> {
    let mut txn = context.txn();
    Ok(
        DriveAccount::filter(DriveAccount::fields().user_id().eq(user_id))
            .first()
            .exec(&mut txn)
            .await?,
    )
}

pub async fn create(context: &Context, account: DriveAccount) -> Result<DriveAccount> {
    let mut txn = context.txn();
    Ok(DriveAccount::create()
        .user_id(account.user_id)
        .email(account.email)
        .refresh_token(account.refresh_token)
        .created_at(chrono::Utc::now().to_rfc3339())
        .exec(&mut txn)
        .await?)
}

pub async fn update_credentials(
    context: &Context,
    mut account: DriveAccount,
    email: String,
    refresh_token: String,
) -> Result<DriveAccount> {
    let mut txn = context.txn();
    account
        .update()
        .email(email)
        .refresh_token(refresh_token)
        .exec(&mut txn)
        .await?;
    Ok(account)
}

pub async fn delete_by_user_id(context: &Context, user_id: Uuid) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<DriveAccount>>::all()
        .filter(DriveAccount::fields().user_id().eq(user_id))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
