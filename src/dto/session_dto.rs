use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::model::auth::user_session::UserSession;

/// A device signed in to the account.
#[derive(Debug, Serialize, ToSchema)]
pub struct SessionDTO {
    pub id: Uuid,
    /// The browser's user agent.
    pub device_info: Option<String>,
    pub ip_address: Option<String>,
    pub city: Option<String>,
    /// ISO 3166-1 alpha-2 code.
    pub country: Option<String>,
    pub created_at: String,
    pub last_active_at: String,
    /// The device making this request.
    pub current: bool,
}

impl SessionDTO {
    pub fn from_model(session: UserSession, current: Option<Uuid>) -> Self {
        Self {
            current: current == Some(session.id),
            id: session.id,
            device_info: session.device_info,
            ip_address: session.ip_address,
            city: session.city,
            country: session.country,
            created_at: session.created_at,
            last_active_at: session.last_active_at,
        }
    }
}
