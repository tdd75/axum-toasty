use axum_toasty::config::{
    app::{App, render_startup_banner},
    setting::Setting,
};
use axum_toasty::util::redact_url_credentials;

use crate::setup::app::TestApp;

#[tokio::test]
async fn test_app_new_with_invalid_database_url() {
    let mut setting = Setting::new();
    setting.database_url = "invalid://invalid".to_string();

    assert!(App::new(setting).await.is_err());
}

#[tokio::test]
async fn test_app_state_is_cloneable() {
    let test_app = TestApp::spawn_db_only().await;
    let app_state = test_app.create_app_state();
    let cloned = app_state.clone();

    let _db_1 = &app_state.db;
    let _db_2 = &cloned.db;
}

#[test]
fn redacts_database_url_password_before_logging() {
    let redacted = redact_url_credentials(
        "postgresql://postgres:password@localhost:5432/axum_toasty?sslmode=disable",
    );

    assert_eq!(
        redacted,
        "postgresql://postgres:***@localhost:5432/axum_toasty?sslmode=disable"
    );
    assert!(!redacted.contains("password"));
}

#[test]
fn leaves_urls_without_credentials_unchanged() {
    let url = "sqlite::memory:";

    assert_eq!(redact_url_credentials(url), url);
}

#[test]
fn renders_startup_banner_as_complete_block() {
    let banner = render_startup_banner("http://127.0.0.1:8000");

    assert!(banner.starts_with('\n'));
    assert!(banner.ends_with("\n\n"));
    assert!(banner.contains("Axum Toasty Server Started"));
    assert!(banner.contains("Server URL"));
    assert!(banner.contains("Swagger UI"));
    assert!(banner.contains("OpenAPI JSON"));
    assert!(banner.contains("http://127.0.0.1:8000/docs"));
    assert!(banner.contains("http://127.0.0.1:8000/docs/openapi.json"));
}
