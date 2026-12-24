use chrono::Utc;
use eyre::Result;
use uuid::Uuid;

use crate::core::context::Context;
use crate::model::auth::password_reset_token::PasswordResetToken;
use toasty::stmt::{List, Query};

pub async fn find_by_token(context: &Context, otp: &str) -> Result<Option<PasswordResetToken>> {
    let mut txn = context.txn();
    Ok(
        PasswordResetToken::filter(PasswordResetToken::fields().token().eq(otp))
            .first()
            .exec(&mut txn)
            .await?,
    )
}

pub async fn find_by_user_id(
    context: &Context,
    user_id: Uuid,
) -> Result<Option<PasswordResetToken>> {
    let mut txn = context.txn();
    Ok(
        PasswordResetToken::filter(PasswordResetToken::fields().user_id().eq(user_id))
            .first()
            .exec(&mut txn)
            .await?,
    )
}

pub async fn create(
    context: &Context,
    mut reset_token: PasswordResetToken,
) -> Result<PasswordResetToken> {
    let mut txn = context.txn();
    reset_token.created_at = Some(Utc::now().to_rfc3339());

    // Toasty does not natively support ActiveModel. We should use builder or similar.
    let token = PasswordResetToken::create()
        .user_id(reset_token.user_id)
        .token(reset_token.token)
        .retry_count(reset_token.retry_count)
        .expires_at(reset_token.expires_at)
        .created_at(reset_token.created_at)
        .exec(&mut txn)
        .await?;

    Ok(token)
}

pub async fn update(
    context: &Context,
    mut reset_token: PasswordResetToken,
) -> Result<PasswordResetToken> {
    let mut txn = context.txn();
    let user_id = reset_token.user_id;
    let token = reset_token.token.clone();
    let retry_count = reset_token.retry_count;
    let expires_at = reset_token.expires_at.clone();
    let created_at = reset_token.created_at.clone();

    reset_token
        .update()
        .user_id(user_id)
        .token(token)
        .retry_count(retry_count)
        .expires_at(expires_at)
        .created_at(created_at)
        .exec(&mut txn)
        .await?;
    Ok(reset_token)
}

pub async fn delete(context: &Context, reset_token: PasswordResetToken) -> Result<()> {
    let mut txn = context.txn();
    reset_token.delete().exec(&mut txn).await?;
    Ok(())
}

pub async fn delete_expired(context: &Context) -> Result<()> {
    let mut txn = context.txn();
    let now = Utc::now().to_rfc3339();

    Query::<List<PasswordResetToken>>::all()
        .filter(PasswordResetToken::fields().expires_at().lt(now))
        .delete()
        .exec(&mut txn)
        .await?;

    Ok(())
}

pub async fn delete_by_user_id(context: &Context, user_id: Uuid) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<PasswordResetToken>>::all()
        .filter(PasswordResetToken::fields().user_id().eq(user_id))
        .delete()
        .exec(&mut txn)
        .await?;

    Ok(())
}
