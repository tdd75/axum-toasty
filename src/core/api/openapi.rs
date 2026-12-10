use crate::api::{
    admin_api, auth_api, drive_api, file_api, folder_api, health_api, passkey_api, player_api,
    playlist_api, runbook_api, system_config_api, task_api, upload_api, user_api,
};
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    modifiers(&SecurityAddon),
    paths(
        auth_api::change_password,
        auth_api::forgot_password,
        auth_api::verify_reset_otp,
        auth_api::reset_password,
        auth_api::login,
        auth_api::register,
        auth_api::refresh_token,
        auth_api::logout,
        runbook_api::list_runbooks,
        runbook_api::run_runbook,
        user_api::search_user,
        user_api::get_user,
        user_api::create_user,
        user_api::update_user,
        user_api::delete_user,
        user_api::set_user_password,
        user_api::set_user_status,
        user_api::set_user_email_verification,
        user_api::set_user_role,
        user_api::set_user_quota,
        user_api::revoke_user_sessions,
        user_api::get_profile,
        user_api::update_profile,
        upload_api::presign_upload,
        upload_api::cancel_upload,
        file_api::search_file,
        file_api::create_file,
        file_api::get_file,
        file_api::update_file,
        file_api::delete_file,
        health_api::check_health,
        file_api::export_file,
        file_api::cancel_export,
        file_api::move_file,
        file_api::check_file_conflicts,
        file_api::share_file,
        file_api::unshare_file,
        file_api::open_shared_file,
        folder_api::search_folder,
        folder_api::create_folder,
        folder_api::get_folder,
        folder_api::update_folder,
        folder_api::delete_folder,
        folder_api::share_folder,
        folder_api::unshare_folder,
        folder_api::get_shared_folder,
        folder_api::open_shared_folder_file,
        admin_api::get_stats,
        system_config_api::search_system_config,
        system_config_api::create_system_config,
        system_config_api::get_system_config,
        system_config_api::update_system_config,
        system_config_api::delete_system_config,
        file_api::update_file_cover,
        file_api::find_file_cover,
        player_api::get_player_state,
        player_api::update_player_state,
        player_api::play_player,
        playlist_api::search_playlist,
        playlist_api::create_playlist,
        playlist_api::get_playlist,
        playlist_api::update_playlist,
        playlist_api::delete_playlist,
        playlist_api::search_playlist_track,
        playlist_api::add_playlist_track,
        playlist_api::remove_playlist_track,
        playlist_api::search_like,
        playlist_api::like_file,
        playlist_api::unlike_file,
        drive_api::search_drive_item,
        drive_api::get_drive,
        drive_api::delete_drive,
        drive_api::connect_drive,
        drive_api::drive_callback,
        drive_api::transfer_drive,
        task_api::search_task_progress,
        task_api::cancel_task,
        auth_api::verify_email_code,
        auth_api::resend_verification,
        auth_api::google_login,
        auth_api::google_callback,
        passkey_api::search_passkey,
        passkey_api::create_passkey,
        passkey_api::delete_passkey,
        passkey_api::passkey_registration_options,
        passkey_api::passkey_login_options,
        passkey_api::passkey_login,
    ),
)]
pub struct ApiDoc;
