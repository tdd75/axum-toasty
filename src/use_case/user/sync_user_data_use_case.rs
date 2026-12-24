use crate::config::app::AppState;
use crate::constant::ROLE_ADMIN;
use crate::core::db::uow::new_transaction;
use crate::core::dto::error_dto::ErrorDTO;
use crate::core::dto::response_dto::ResponseDTO;
use crate::core::dto::util::ToJson;
use crate::core::layer::auth_layer::authorize_role;
use crate::dto::user_dto::UserDTO;
use crate::model::user::User;
use crate::repository::user_repository;
use crate::service::user_service;
use axum::extract::ws::Message;
use axum::extract::ws::Utf8Bytes;
use axum::extract::ws::WebSocket;
#[allow(unused_imports)]
use axum::http::StatusCode;
use rust_i18n::t;
use uuid::Uuid;

pub async fn execute(
    mut socket: WebSocket,
    app_state: AppState,
    current_user: User,
    locale: String,
) {
    while let Some(msg) = socket.recv().await {
        match msg {
            Ok(Message::Text(text)) => {
                tracing::info!("Received from client: {}", text);

                let response_text: String = match fetch_user_data(
                    app_state.clone(),
                    current_user.clone(),
                    text,
                    locale.clone(),
                )
                .await
                {
                    Ok(response_dto) => response_dto.to_json_string(),
                    Err(error_dto) => error_dto.to_json_string(),
                };

                if socket
                    .send(Message::Text(response_text.into()))
                    .await
                    .is_err()
                {
                    tracing::warn!("Client disconnected while sending");
                }
            }
            Ok(Message::Close(_)) => {
                tracing::info!("Client closed connection");
                break;
            }
            Err(e) => {
                tracing::error!("WebSocket error: {}", e);
                break;
            }
            _ => {}
        }
    }

    tracing::info!("WebSocket disconnected: user_id={}", current_user.id);
}

pub async fn fetch_user_data(
    app_state: AppState,
    current_user: User,
    user_id: Utf8Bytes,
    locale: String,
) -> Result<ResponseDTO<UserDTO>, ErrorDTO> {
    let user_id: Uuid = match user_id.parse() {
        Ok(id) => id,
        Err(_) => {
            return Err(ErrorDTO::new(
                StatusCode::BAD_REQUEST,
                t!("user.invalid_id_format", locale = &locale).to_string(),
            ));
        }
    };

    new_transaction(
        &app_state,
        Some(current_user.clone()),
        Some(locale),
        move |context| {
            Box::pin(async move {
                // Users only sync themselves; reading anyone else is an admin action.
                if user_id != current_user.id {
                    authorize_role(context, &current_user, ROLE_ADMIN)?;
                }
                let user = user_repository::find_by_id(context, user_id)
                    .await
                    .map_err(ErrorDTO::map_internal_error);

                match user {
                    Ok(Some(user_model)) => {
                        let user_dto = user_service::model_to_dto(context, &user_model).await?;
                        Ok(ResponseDTO::new(StatusCode::OK, user_dto))
                    }
                    Ok(None) => Err(ErrorDTO::new(
                        StatusCode::NOT_FOUND,
                        t!("user.not_found", locale = &context.locale).to_string(),
                    )),
                    Err(e) => Err(e),
                }
            })
        },
    )
    .await
    .map_err(|e: ErrorDTO| {
        tracing::error!("Transaction error: {}", e);
        e
    })
}
