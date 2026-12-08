use axum::http::StatusCode;
use rust_i18n::t;

use crate::{
    constant::{SYSTEM_CONFIGS, SystemConfigDef},
    core::{context::Context, dto::error_dto::ErrorDTO},
    dto::system_config_dto::SystemConfigDTO,
    model::system_config::SystemConfig,
    repository::system_config_repository,
};

/// The value in effect for `key`; falls back to the default when unset or unreadable.
pub async fn get(context: &Context, key: &str) -> eyre::Result<i64> {
    let def = def(key).ok_or_else(|| eyre::eyre!("Unknown config {key}"))?;
    let stored = system_config_repository::find_by_key(context, key).await?;
    Ok(stored
        .and_then(|config| serde_json::from_str::<i64>(&config.value).ok())
        .filter(|value| (def.min..=def.max).contains(value))
        .unwrap_or(def.default))
}

pub fn def(key: &str) -> Option<&'static SystemConfigDef> {
    SYSTEM_CONFIGS.iter().find(|def| def.key == key)
}

/// The declared config for `key`, or a 404 for keys the app does not know.
pub fn read_def(context: &Context, key: &str) -> Result<&'static SystemConfigDef, ErrorDTO> {
    def(key).ok_or_else(|| {
        ErrorDTO::new(
            StatusCode::NOT_FOUND,
            t!("config.not_found", locale = &context.locale).to_string(),
        )
    })
}

pub fn validate(context: &Context, def: &SystemConfigDef, value: i64) -> Result<(), ErrorDTO> {
    if (def.min..=def.max).contains(&value) {
        return Ok(());
    }
    Err(ErrorDTO::new(
        StatusCode::BAD_REQUEST,
        t!(
            "config.out_of_range",
            locale = &context.locale,
            min = def.min,
            max = def.max
        )
        .to_string(),
    ))
}

pub fn dto(
    context: &Context,
    def: &SystemConfigDef,
    stored: Option<&SystemConfig>,
) -> SystemConfigDTO {
    let value = stored
        .and_then(|config| serde_json::from_str::<i64>(&config.value).ok())
        .unwrap_or(def.default);
    SystemConfigDTO {
        key: def.key.to_string(),
        value,
        default_value: def.default,
        min: def.min,
        max: def.max,
        description: t!(format!("config.{}", def.key), locale = &context.locale).to_string(),
        updated_at: stored.map(|config| config.updated_at.clone()),
    }
}
