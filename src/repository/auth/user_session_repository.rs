use chrono::Utc;
use eyre::Result;
use toasty::stmt::{List, Query};
use uuid::Uuid;

use crate::core::context::Context;
use crate::model::auth::user_session::UserSession;

pub async fn create(context: &Context, session: UserSession) -> Result<UserSession> {
    let mut txn = context.txn();
    let now = Utc::now().to_rfc3339();
    Ok(UserSession::create()
        .user_id(session.user_id)
        .device_info(session.device_info)
        .ip_address(session.ip_address)
        .city(session.city)
        .country(session.country)
        .created_at(now.clone())
        .last_active_at(now)
        .expires_at(session.expires_at)
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_id(context: &Context, id: Uuid) -> Result<Option<UserSession>> {
    let mut txn = context.txn();
    Ok(UserSession::filter(UserSession::fields().id().eq(id))
        .first()
        .exec(&mut txn)
        .await?)
}

/// Sessions not yet expired, most recently active first.
pub async fn find_active_by_user(context: &Context, user_id: Uuid) -> Result<Vec<UserSession>> {
    let mut txn = context.txn();
    let now = Utc::now().to_rfc3339();
    let mut sessions = Query::<List<UserSession>>::all()
        .filter(UserSession::fields().user_id().eq(user_id))
        .filter(UserSession::fields().expires_at().gt(now))
        .exec(&mut txn)
        .await?;
    sessions.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));
    Ok(sessions)
}

/// Records where and when the device was last seen, and how long the session now lasts.
pub async fn touch(context: &Context, mut session: UserSession, seen: UserSession) -> Result<()> {
    let mut txn = context.txn();
    let device_info = seen.device_info.or(session.device_info.clone());
    let ip_address = seen.ip_address.or(session.ip_address.clone());
    // A request without location keeps the last one known.
    let (city, country) = match seen.country {
        Some(country) => (seen.city, Some(country)),
        None => (session.city.clone(), session.country.clone()),
    };
    session
        .update()
        .device_info(device_info)
        .ip_address(ip_address)
        .city(city)
        .country(country)
        .last_active_at(Utc::now().to_rfc3339())
        .expires_at(seen.expires_at)
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_ids(context: &Context, ids: &[Uuid]) -> Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let mut txn = context.txn();
    Query::<List<UserSession>>::all()
        .filter(UserSession::fields().id().in_list(ids.to_vec()))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete_by_user_id(context: &Context, user_id: Uuid) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<UserSession>>::all()
        .filter(UserSession::fields().user_id().eq(user_id))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
