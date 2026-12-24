use axum::{
    Router,
    routing::{any, delete, get, patch, post, put},
};
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config, SwaggerUi};

use crate::{
    api::{
        admin_api, auth_api, drive_api, feedback_api, file_api, folder_api, health_api,
        passkey_api, session_api, system_config_api, task_api, upload_api, user_api,
    },
    config::app::AppState,
    core::layer::{
        auth_layer::auth_middleware, lang_layer::lang_middleware,
        page_size_limit_layer::page_size_limit_middleware,
        transaction_layer::transaction_middleware,
    },
};
use crate::{
    api::{runbook_api, task_ws, user_ws},
    core::api::openapi::ApiDoc,
};

pub const SWAGGER_UI_PATH: &str = "/docs";
pub const OPENAPI_JSON_PATH: &str = "/docs/openapi.json";

pub fn get_route(app_state: AppState) -> Router<AppState> {
    let swagger_route = Router::new().merge(
        SwaggerUi::new(SWAGGER_UI_PATH)
            .url(OPENAPI_JSON_PATH, ApiDoc::openapi())
            .config(Config::default().persist_authorization(true)),
    );

    let runbook_route = Router::new()
        .route("/api/v1/runbook/", get(runbook_api::list_runbooks))
        .route("/api/v1/runbook/run/", post(runbook_api::run_runbook))
        .route_layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            transaction_middleware,
        ))
        .route_layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            auth_middleware,
        ));

    let no_auth_route = Router::new()
        .route("/api/v1/health/", get(health_api::check_health))
        .route("/api/v1/auth/login/", post(auth_api::login))
        .route("/api/v1/auth/register/", post(auth_api::register))
        .route("/api/v1/auth/refresh-token/", post(auth_api::refresh_token))
        .route("/api/v1/auth/logout/", post(auth_api::logout))
        .route("/api/v1/share/{token}/", get(file_api::open_shared_file))
        .route(
            "/api/v1/share/folder/{token}/",
            get(folder_api::get_shared_folder),
        )
        .route(
            "/api/v1/share/folder/{token}/file/{id}/",
            get(folder_api::open_shared_folder_file),
        )
        .route(
            "/api/v1/auth/verify-email-code/",
            post(auth_api::verify_email_code),
        )
        .route(
            "/api/v1/auth/resend-verification/",
            post(auth_api::resend_verification),
        )
        .route(
            "/api/v1/auth/passkey/options/",
            post(passkey_api::passkey_login_options),
        )
        .route("/api/v1/auth/passkey/", post(passkey_api::passkey_login))
        .route("/api/v1/auth/google/", get(auth_api::google_login))
        .route("/api/v1/drive/callback/", get(drive_api::drive_callback))
        .route(
            "/api/v1/auth/google/callback/",
            get(auth_api::google_callback),
        )
        .route(
            "/api/v1/auth/forgot-password/",
            post(auth_api::forgot_password),
        )
        .route(
            "/api/v1/auth/verify-reset-otp/",
            post(auth_api::verify_reset_otp),
        )
        .route(
            "/api/v1/auth/reset-password/",
            post(auth_api::reset_password),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            transaction_middleware,
        ))
        .route_layer(axum::middleware::from_fn(lang_middleware))
        .layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            page_size_limit_middleware,
        ));

    let auth_route = Router::new()
        .route("/ws/v1/task/{task_id}/", any(task_ws::get_task_progress))
        .route("/ws/v1/user/", any(user_ws::sync_user_data))
        .route("/ws/v1/session/", any(session_api::watch_session))
        .route(
            "/api/v1/user/profile/",
            get(user_api::get_profile)
                .patch(user_api::update_profile)
                .delete(user_api::delete_account),
        )
        .route(
            "/api/v1/user/profile/passkeys/",
            get(passkey_api::search_passkey).post(passkey_api::create_passkey),
        )
        .route(
            "/api/v1/user/profile/passkeys/options/",
            post(passkey_api::passkey_registration_options),
        )
        .route(
            "/api/v1/user/profile/passkeys/{id}/",
            axum::routing::delete(passkey_api::delete_passkey),
        )
        .route(
            "/api/v1/user/profile/sessions/",
            get(session_api::search_session),
        )
        .route(
            "/api/v1/user/profile/sessions/{id}/",
            axum::routing::delete(session_api::delete_session),
        )
        .route(
            "/api/v1/user/profile/sessions/sign-out-others/",
            post(session_api::sign_out_other_sessions),
        )
        .route(
            "/api/v1/auth/change-password/",
            post(auth_api::change_password),
        )
        .route(
            "/api/v1/user/",
            get(user_api::search_user).post(user_api::create_user),
        )
        .route(
            "/api/v1/file/",
            get(file_api::search_file).post(file_api::create_file),
        )
        .route(
            "/api/v1/file/{id}/",
            get(file_api::get_file)
                .patch(file_api::update_file)
                .delete(file_api::delete_file),
        )
        .route("/api/v1/file/export/", post(file_api::export_file))
        .route(
            "/api/v1/file/export/{task_id}/",
            axum::routing::delete(file_api::cancel_export),
        )
        .route("/api/v1/file/move/", post(file_api::move_file))
        .route(
            "/api/v1/file/conflicts/",
            post(file_api::check_file_conflicts),
        )
        .route(
            "/api/v1/folder/",
            get(folder_api::search_folder).post(folder_api::create_folder),
        )
        .route(
            "/api/v1/folder/{id}/",
            get(folder_api::get_folder)
                .patch(folder_api::update_folder)
                .delete(folder_api::delete_folder),
        )
        .route(
            "/api/v1/folder/{id}/share/",
            post(folder_api::share_folder).delete(folder_api::unshare_folder),
        )
        .route(
            "/api/v1/file/{id}/share/",
            post(file_api::share_file).delete(file_api::unshare_file),
        )
        .route(
            "/api/v1/drive/",
            get(drive_api::get_drive).delete(drive_api::delete_drive),
        )
        .route("/api/v1/drive/item/", get(drive_api::search_drive_item))
        .route("/api/v1/drive/connect/", get(drive_api::connect_drive))
        .route("/api/v1/drive/transfer/", post(drive_api::transfer_drive))
        .route("/api/v1/upload/presign/", post(upload_api::presign_upload))
        .route("/api/v1/upload/{id}/", delete(upload_api::cancel_upload))
        .route("/api/v1/task/", get(task_api::search_task_progress))
        .route("/api/v1/task/{task_id}/", delete(task_api::cancel_task))
        .route(
            "/api/v1/feedback/",
            get(feedback_api::search_feedback).post(feedback_api::create_feedback),
        )
        .route(
            "/api/v1/feedback/{id}/",
            patch(feedback_api::update_feedback).delete(feedback_api::delete_feedback),
        )
        .route("/api/v1/admin/stats/", get(admin_api::get_stats))
        .route(
            "/api/v1/admin/config/",
            get(system_config_api::search_system_config)
                .post(system_config_api::create_system_config),
        )
        .route(
            "/api/v1/admin/config/{key}/",
            get(system_config_api::get_system_config)
                .patch(system_config_api::update_system_config)
                .delete(system_config_api::delete_system_config),
        )
        .route(
            "/api/v1/user/{id}/",
            get(user_api::get_user)
                .patch(user_api::update_user)
                .delete(user_api::delete_user),
        )
        .route(
            "/api/v1/user/{id}/password/",
            put(user_api::set_user_password),
        )
        .route("/api/v1/user/{id}/status/", put(user_api::set_user_status))
        .route(
            "/api/v1/user/{id}/email-verification/",
            put(user_api::set_user_email_verification),
        )
        .route("/api/v1/user/{id}/role/", put(user_api::set_user_role))
        .route("/api/v1/user/{id}/quota/", put(user_api::set_user_quota))
        .route(
            "/api/v1/user/{id}/sessions/",
            axum::routing::delete(user_api::revoke_user_sessions),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            transaction_middleware,
        ))
        .route_layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            auth_middleware,
        ))
        .route_layer(axum::middleware::from_fn(lang_middleware))
        .layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            page_size_limit_middleware,
        ));

    swagger_route
        .merge(runbook_route)
        .merge(no_auth_route)
        .merge(auth_route)
}
