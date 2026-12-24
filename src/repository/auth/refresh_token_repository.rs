use chrono::Utc;
use eyre::Result;
use uuid::Uuid;

use crate::core::{context::Context, db::pagination::calculate_offset};
use crate::model::auth::refresh_token::RefreshToken;
use toasty::stmt::{List, Query};

#[derive(Default)]
pub struct RefreshTokenSearchParams<'a> {
    pub ids: Option<&'a [Uuid]>,
    pub user_id: Option<Uuid>,
    pub token: Option<&'a str>,
    pub is_expired: Option<bool>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

pub async fn search(
    context: &Context,
    params: &RefreshTokenSearchParams<'_>,
) -> Result<(Vec<RefreshToken>, usize)> {
    let mut txn = context.txn();
    let now = Utc::now().to_rfc3339();
    let mut query = Query::<List<RefreshToken>>::all();
    if let Some(ids) = params.ids {
        query = if ids.is_empty() {
            query.filter(RefreshToken::fields().id().eq(Uuid::nil()))
        } else {
            query.filter(RefreshToken::fields().id().in_list(ids.to_vec()))
        };
    }
    if let Some(user_id) = params.user_id {
        query = query.filter(RefreshToken::fields().user_id().eq(user_id));
    }
    if let Some(token) = params.token {
        let pattern = format!("%{token}%");
        query = query.filter(RefreshToken::fields().token().like(pattern));
    }
    if let Some(is_expired) = params.is_expired {
        query = if is_expired {
            query.filter(RefreshToken::fields().expires_at().le(now.as_str()))
        } else {
            query.filter(RefreshToken::fields().expires_at().gt(now.as_str()))
        };
    }

    let total_count = query.clone().count().exec(&mut txn).await? as usize;

    if let Some(page_size) = params.page_size {
        let offset = calculate_offset(params.page, page_size) as usize;
        query = query.limit(page_size as usize);
        if offset > 0 {
            query = query.offset(offset);
        }
    }

    let tokens = query.exec(&mut txn).await?;

    Ok((tokens, total_count))
}

pub async fn find_by_token(context: &Context, token: &str) -> Result<Option<RefreshToken>> {
    let mut txn = context.txn();
    Ok(
        RefreshToken::filter(RefreshToken::fields().token().eq(token))
            .first()
            .exec(&mut txn)
            .await?,
    )
}

pub async fn find_by_user_and_token(
    context: &Context,
    user_id: Uuid,
    token: &str,
) -> Result<Option<RefreshToken>> {
    let mut txn = context.txn();
    let now = Utc::now().to_rfc3339();

    Ok(Query::<List<RefreshToken>>::all()
        .filter(RefreshToken::fields().user_id().eq(user_id))
        .filter(RefreshToken::fields().token().eq(token))
        .filter(RefreshToken::fields().expires_at().gt(now))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn create(context: &Context, refresh_token: RefreshToken) -> Result<RefreshToken> {
    let mut txn = context.txn();

    let token = RefreshToken::create()
        .user_id(refresh_token.user_id)
        .token(refresh_token.token)
        .session_id(refresh_token.session_id)
        .device_info(refresh_token.device_info)
        .ip_address(refresh_token.ip_address)
        .expires_at(refresh_token.expires_at)
        .created_at(Some(Utc::now().to_rfc3339()))
        .exec(&mut txn)
        .await?;

    Ok(token)
}

/// Moves the expiry earlier, never later.
pub async fn expire_by(context: &Context, mut token: RefreshToken, expires_at: &str) -> Result<()> {
    if token.expires_at.as_str() <= expires_at {
        return Ok(());
    }
    let mut txn = context.txn();
    token
        .update()
        .expires_at(expires_at.to_string())
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_token(context: &Context, token: &str) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<RefreshToken>>::all()
        .filter(RefreshToken::fields().token().eq(token))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_tokens(context: &Context, token_strings: &[String]) -> Result<()> {
    let mut txn = context.txn();

    if token_strings.is_empty() {
        return Ok(());
    }

    Query::<List<RefreshToken>>::all()
        .filter(
            RefreshToken::fields()
                .token()
                .in_list(token_strings.to_vec()),
        )
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_user_id(context: &Context, user_id: Uuid) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<RefreshToken>>::all()
        .filter(RefreshToken::fields().user_id().eq(user_id))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_session_ids(context: &Context, session_ids: &[Uuid]) -> Result<()> {
    if session_ids.is_empty() {
        return Ok(());
    }
    let mut txn = context.txn();
    Query::<List<RefreshToken>>::all()
        .filter(
            RefreshToken::fields()
                .session_id()
                .in_list(session_ids.to_vec()),
        )
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
