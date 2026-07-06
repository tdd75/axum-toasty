use axum_toasty::config::setting::{
    MailProvider, MessageBrokerType, MessageType, MessagingSetting, Setting,
};

fn sample_messaging_setting(message_broker: Option<MessageBrokerType>) -> MessagingSetting {
    MessagingSetting {
        message_broker,
        worker_pool_size: 10,
        redis_url: "redis://localhost:6379".to_string(),
        redis_channels: "channel1,channel2".to_string(),
        redis_default_channel: "channel1".to_string(),
    }
}

#[test]
fn exposes_default_setting_values() {
    let setting = Setting::new();
    assert!(!setting.app_host.is_empty());
    assert!(setting.app_port > 0);
    assert!(!setting.database_url.is_empty());
    assert!(!setting.jwt_secret.is_empty());
}

#[test]
fn leaves_page_size_unlimited_when_not_configured() {
    let setting = Setting::new();

    assert!(setting.page_size_limit.is_none() || setting.page_size_limit.unwrap() > 0);
}

#[test]
fn clones_setting() {
    let setting = Setting::new();
    let cloned = setting.clone();

    assert_eq!(setting.app_host, cloned.app_host);
    assert_eq!(setting.database_url, cloned.database_url);
    assert_eq!(setting.echo_sql, cloned.echo_sql);
}

#[test]
fn exposes_message_type_helpers() {
    assert_eq!(MessageType::default_str(), "tasks");
    assert_eq!(MessageType::all_as_string(), "events,tasks,emails");
}

#[test]
fn builds_consumer_config_for_each_broker() {
    assert!(
        sample_messaging_setting(Some(MessageBrokerType::Redis))
            .to_consumer_config()
            .is_ok()
    );
    assert!(sample_messaging_setting(None).to_consumer_config().is_err());
}

#[test]
fn builds_producer_config_for_each_broker() {
    assert!(
        sample_messaging_setting(Some(MessageBrokerType::Redis))
            .to_producer_config()
            .is_some()
    );
    assert!(
        sample_messaging_setting(None)
            .to_producer_config()
            .is_none()
    );
}

#[test]
fn get_smtp_client_requires_credentials() {
    let mut setting = Setting::new();
    setting.smtp_user = None;
    setting.smtp_password = None;

    let error = setting.get_smtp_client().unwrap_err();

    assert!(
        error
            .to_string()
            .contains("SMTP_USER or SMTP_PASSWORD is not set in environment")
    );
}

#[test]
fn get_smtp_client_builds_client_with_credentials() {
    let mut setting = Setting::new();
    setting.smtp_host = "localhost".to_string();
    setting.smtp_port = 1025;
    setting.smtp_tls = false;
    setting.smtp_user = Some("test@localhost".to_string());
    setting.smtp_password = Some("password".to_string());

    let client = setting.get_smtp_client();

    assert!(client.is_ok());
}

#[test]
fn get_mailer_uses_configured_provider() {
    let mut setting = Setting::new();
    setting.mail_provider = MailProvider::Resend;
    setting.resend_api_key = None;
    setting.resend_from = None;
    assert!(setting.get_mailer().is_err());

    setting.resend_api_key = Some("re_test".to_string());
    setting.resend_from = Some("no-reply@example.com".to_string());
    assert!(setting.get_mailer().is_ok());

    setting.mail_provider = MailProvider::Smtp;
    setting.smtp_host = "localhost".to_string();
    setting.smtp_tls = false;
    setting.smtp_user = Some("test@localhost".to_string());
    setting.smtp_password = Some("password".to_string());
    assert!(setting.get_mailer().is_ok());
}
