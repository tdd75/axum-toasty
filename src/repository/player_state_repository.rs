use eyre::Result;
use toasty::stmt::{List, Query};

use crate::core::context::Context;
use crate::model::player_state::PlayerState;

pub async fn find_by_user(context: &Context, user_id: i32) -> Result<Option<PlayerState>> {
    let mut txn = context.txn();
    Ok(
        PlayerState::filter(PlayerState::fields().user_id().eq(user_id))
            .first()
            .exec(&mut txn)
            .await?,
    )
}

pub async fn create(context: &Context, state: PlayerState) -> Result<PlayerState> {
    let mut txn = context.txn();
    Ok(PlayerState::create()
        .user_id(state.user_id)
        .queue(state.queue)
        .current(state.current)
        .position_ms(state.position_ms)
        .shuffle(state.shuffle)
        .repeat(state.repeat)
        .updated_at(state.updated_at)
        .exec(&mut txn)
        .await?)
}

pub async fn update(context: &Context, mut stored: PlayerState, state: PlayerState) -> Result<()> {
    let mut txn = context.txn();
    stored
        .update()
        .queue(state.queue)
        .current(state.current)
        .position_ms(state.position_ms)
        .shuffle(state.shuffle)
        .repeat(state.repeat)
        .updated_at(state.updated_at)
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_user_id(context: &Context, user_id: i32) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<PlayerState>>::all()
        .filter(PlayerState::fields().user_id().eq(user_id))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
