use chrono::Utc;
use eyre::Result;
use toasty::stmt::{List, Query};

use crate::core::context::Context;
use crate::model::auth::passkey_challenge::PasskeyChallenge;

pub async fn create(context: &Context, challenge: PasskeyChallenge) -> Result<PasskeyChallenge> {
    let mut txn = context.txn();
    Ok(PasskeyChallenge::create()
        .token(challenge.token)
        .user_id(challenge.user_id)
        .state(challenge.state)
        .expires_at(challenge.expires_at)
        .exec(&mut txn)
        .await?)
}

/// Removes and returns an unexpired challenge, so each one is usable once.
pub async fn take(context: &Context, token: &str) -> Result<Option<PasskeyChallenge>> {
    let mut txn = context.txn();
    let Some(challenge) = PasskeyChallenge::filter(PasskeyChallenge::fields().token().eq(token))
        .first()
        .exec(&mut txn)
        .await?
    else {
        return Ok(None);
    };
    let expired = challenge.expires_at < Utc::now().to_rfc3339();
    challenge.clone().delete().exec(&mut txn).await?;
    Ok((!expired).then_some(challenge))
}

pub async fn delete_expired(context: &Context) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<PasskeyChallenge>>::all()
        .filter(
            PasskeyChallenge::fields()
                .expires_at()
                .lt(Utc::now().to_rfc3339()),
        )
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
