use serde::{Deserialize, Serialize};
use strum::{AsRefStr, EnumString};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::model::{feedback::Feedback, user::User};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, AsRefStr, EnumString,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum FeedbackKind {
    Bug,
    Suggestion,
    Other,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, AsRefStr, EnumString,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum FeedbackStatus {
    Open,
    InProgress,
    Resolved,
    Closed,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FeedbackDTO {
    pub id: Uuid,
    pub user_id: Uuid,
    pub user_email: Option<String>,
    pub user_name: Option<String>,
    pub kind: FeedbackKind,
    pub status: FeedbackStatus,
    pub title: String,
    pub message: String,
    pub page_url: String,
    pub user_agent: String,
    pub admin_note: String,
    pub created_at: String,
    pub updated_at: String,
}

impl FeedbackDTO {
    pub fn from_model(feedback: Feedback, author: Option<&User>) -> Self {
        Self {
            id: feedback.id,
            user_id: feedback.user_id,
            user_email: author.map(|u| u.email.clone()),
            user_name: author.map(User::resolved_display_name),
            kind: feedback.kind.parse().unwrap_or(FeedbackKind::Other),
            status: feedback.status.parse().unwrap_or(FeedbackStatus::Open),
            title: feedback.title,
            message: feedback.message,
            page_url: feedback.page_url,
            user_agent: feedback.user_agent,
            admin_note: feedback.admin_note,
            created_at: feedback.created_at,
            updated_at: feedback.updated_at,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FeedbackListDTO {
    pub items: Vec<FeedbackDTO>,
    pub count: usize,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SearchFeedbackDTO {
    pub kind: Option<FeedbackKind>,
    pub status: Option<FeedbackStatus>,
    /// When true, admins also receive only their own submissions.
    pub mine: Option<bool>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateFeedbackDTO {
    pub kind: FeedbackKind,
    pub title: String,
    pub message: String,
    #[serde(default)]
    pub page_url: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateFeedbackDTO {
    pub status: Option<FeedbackStatus>,
    pub admin_note: Option<String>,
}
