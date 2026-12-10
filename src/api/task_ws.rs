use crate::core::translation::language::Language;
use crate::model::user::User;
use crate::use_case::task::get_task_progress_use_case;
#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::http::{HeaderMap, header::ACCEPT_LANGUAGE};
use axum::response::IntoResponse;
use axum::{
    Extension,
    extract::{Path, WebSocketUpgrade},
};

pub async fn get_task_progress(
    ws: WebSocketUpgrade,
    Path(task_id): Path<String>,
    Extension(current_user): Extension<User>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let accept = headers
        .get(ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("en");
    let locale = Language::from_accept_language(accept)
        .to_locale()
        .to_string();
    ws.on_upgrade(move |socket| {
        get_task_progress_use_case::execute(socket, task_id, current_user, locale)
    })
}
