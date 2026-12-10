use crate::config::setting::Setting;
use std::time::Duration;
use toasty::Db;

pub async fn get_db(setting: &Setting) -> eyre::Result<Db> {
    let db = Db::builder()
        .models(toasty::models!(
            crate::model::user::User,
            crate::model::password_reset_token::PasswordResetToken,
            crate::model::refresh_token::RefreshToken,
            crate::model::email_verify_code::EmailVerifyCode,
            crate::model::passkey::Passkey,
            crate::model::passkey_challenge::PasskeyChallenge,
            crate::model::upload::Upload,
            crate::model::folder::Folder,
            crate::model::system_config::SystemConfig,
            crate::model::player_state::PlayerState,
            crate::model::playlist::Playlist,
            crate::model::playlist_item::PlaylistItem,
            crate::model::drive_account::DriveAccount
        ))
        .max_pool_size(32)
        .pool_max_connection_idle_time(Some(Duration::from_secs(60)))
        .pool_max_connection_lifetime(Some(Duration::from_secs(1800)))
        .connect(&setting.database_url)
        .await?;

    Ok(db)
}
