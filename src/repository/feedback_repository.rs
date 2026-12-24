use chrono::Utc;
use eyre::Result;
use toasty::stmt::{List, Query};
use uuid::Uuid;

use crate::core::context::Context;
use crate::core::db::pagination::calculate_offset;
use crate::model::feedback::Feedback;

pub struct NewFeedback {
    pub kind: String,
    pub status: String,
    pub title: String,
    pub message: String,
    pub page_url: String,
    pub user_agent: String,
}

#[derive(Default)]
pub struct FeedbackSearchParams<'a> {
    pub user_id: Option<Uuid>,
    pub kind: Option<&'a str>,
    pub status: Option<&'a str>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

pub async fn search(
    context: &Context,
    params: &FeedbackSearchParams<'_>,
) -> Result<(Vec<Feedback>, usize)> {
    let mut txn = context.txn();
    let mut query = Query::<List<Feedback>>::all();
    if let Some(user_id) = params.user_id {
        query = query.filter(Feedback::fields().user_id().eq(user_id));
    }
    if let Some(kind) = params.kind {
        query = query.filter(Feedback::fields().kind().eq(kind));
    }
    if let Some(status) = params.status {
        query = query.filter(Feedback::fields().status().eq(status));
    }

    let total_count = query.clone().count().exec(&mut txn).await? as usize;

    query = query.order_by(Feedback::fields().created_at().desc());
    if let Some(page_size) = params.page_size {
        query = query.limit(page_size as usize);
        let offset = calculate_offset(params.page, page_size) as usize;
        if offset > 0 {
            query = query.offset(offset);
        }
    }

    let items = query.exec(&mut txn).await?;
    Ok((items, total_count))
}

pub async fn find_by_id(context: &Context, id: Uuid) -> Result<Option<Feedback>> {
    let mut txn = context.txn();
    Ok(Query::<List<Feedback>>::all()
        .filter(Feedback::fields().id().eq(id))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn create(context: &Context, user_id: Uuid, new: NewFeedback) -> Result<Feedback> {
    let now = Utc::now().to_rfc3339();
    let mut txn = context.txn();
    Ok(Feedback::create()
        .user_id(user_id)
        .kind(new.kind)
        .status(new.status)
        .title(new.title)
        .message(new.message)
        .page_url(new.page_url)
        .user_agent(new.user_agent)
        .admin_note(String::new())
        .created_at(now.clone())
        .updated_at(now)
        .exec(&mut txn)
        .await?)
}

pub async fn update(
    context: &Context,
    feedback: &mut Feedback,
    status: String,
    admin_note: String,
) -> Result<()> {
    let mut txn = context.txn();
    feedback
        .update()
        .status(status)
        .admin_note(admin_note)
        .updated_at(Utc::now().to_rfc3339())
        .exec(&mut txn)
        .await?;
    Ok(())
}

pub async fn delete(context: &Context, feedback: Feedback) -> Result<()> {
    let mut txn = context.txn();
    feedback.delete().exec(&mut txn).await?;
    Ok(())
}

pub async fn delete_by_user_id(context: &Context, user_id: Uuid) -> Result<()> {
    let mut txn = context.txn();
    Query::<List<Feedback>>::all()
        .filter(Feedback::fields().user_id().eq(user_id))
        .delete()
        .exec(&mut txn)
        .await?;
    Ok(())
}
