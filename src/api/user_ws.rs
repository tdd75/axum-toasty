use crate::config::app::AppState;
use crate::core::layer::lang_layer::RequestLocale;
use crate::model::user::User;
use crate::use_case::user::sync_user_data_use_case;
#[allow(unused_imports)]
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{
    Extension,
    extract::{State, WebSocketUpgrade},
};

pub async fn sync_user_data(
    ws: WebSocketUpgrade,
    app_state: State<AppState>,
    Extension(current_user): Extension<User>,
    Extension(locale): Extension<RequestLocale>,
) -> impl IntoResponse {
    let locale = locale.as_str().to_string();
    ws.on_upgrade(move |socket| {
        sync_user_data_use_case::execute(socket, app_state.0, current_user, locale)
    })
}
