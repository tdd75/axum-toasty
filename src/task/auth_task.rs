use crate::{
    core::{context::Context, db::instrumented::InstrumentedDb},
    repository::{
        auth::passkey_challenge_repository,
        auth::refresh_token_repository::{self, RefreshTokenSearchParams},
    },
};
use toasty::Db;

pub async fn clean_expired_tokens(db: Db) -> Result<(), eyre::Report> {
    tracing::info!("Starting cleanup of expired refresh tokens");

    let txn = InstrumentedDb::from(db).begin_transaction().await?;
    let context = Context::builder(txn).build();

    let (expired_tokens, _) = refresh_token_repository::search(
        &context,
        &RefreshTokenSearchParams {
            is_expired: Some(true),
            ..Default::default()
        },
    )
    .await?;

    // Delete tokens in batches
    const BATCH_SIZE: usize = 100;
    for chunk in expired_tokens.chunks(BATCH_SIZE) {
        let tokens: Vec<String> = chunk.iter().map(|token| token.token.clone()).collect();
        refresh_token_repository::delete_by_tokens(&context, &tokens).await?;
    }
    passkey_challenge_repository::delete_expired(&context).await?;

    context.commit().await?;

    Ok(())
}
