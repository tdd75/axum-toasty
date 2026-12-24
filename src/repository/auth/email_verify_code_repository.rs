use eyre::Result;
use uuid::Uuid;

use crate::core::context::Context;
use crate::model::auth::email_verify_code::EmailVerifyCode;
use toasty::stmt::{List, Query};

pub async fn find_by_user_id(context: &Context, user_id: Uuid) -> Result<Option<EmailVerifyCode>> {
    let mut txn = context.txn();
    Ok(
        EmailVerifyCode::filter(EmailVerifyCode::fields().user_id().eq(user_id))
            .first()
            .exec(&mut txn)
            .await?,
    )
}

pub async fn create(context: &Context, code: EmailVerifyCode) -> Result<EmailVerifyCode> {
    let mut txn = context.txn();
    Ok(EmailVerifyCode::create()
        .user_id(code.user_id)
        .code(code.code)
        .retry_count(code.retry_count)
        .expires_at(code.expires_at)
        .exec(&mut txn)
        .await?)
}

pub async fn update_retry_count(context: &Context, mut code: EmailVerifyCode) -> Result<()> {
    let mut txn = context.txn();
    let retry_count = code.retry_count;
    code.update()
        .retry_count(retry_count)
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_user_id(context: &Context, user_id: Uuid) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<EmailVerifyCode>>::all()
        .filter(EmailVerifyCode::fields().user_id().eq(user_id))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
