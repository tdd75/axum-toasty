use crate::config::setting::Setting;
use std::time::Duration;
use toasty::Db;

pub async fn get_db(setting: &Setting) -> eyre::Result<Db> {
    let db = Db::builder()
        .models(toasty::models!(
            crate::model::user::User,
            crate::model::auth::password_reset_token::PasswordResetToken,
            crate::model::auth::refresh_token::RefreshToken,
            crate::model::auth::email_verify_code::EmailVerifyCode,
            crate::model::auth::passkey::Passkey,
            crate::model::auth::passkey_challenge::PasskeyChallenge,
            crate::model::upload::Upload,
            crate::model::folder::Folder,
            crate::model::system_config::SystemConfig,
            crate::model::drive_account::DriveAccount,
            crate::model::auth::user_session::UserSession,
            crate::model::feedback::Feedback
        ))
        .max_pool_size(32)
        .pool_max_connection_idle_time(Some(Duration::from_secs(60)))
        .pool_max_connection_lifetime(Some(Duration::from_secs(1800)))
        .connect(&setting.database_url)
        .await?;

    Ok(db)
}
