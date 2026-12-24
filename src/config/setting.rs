use serde::Deserialize;
use std::{env::var, sync::LazyLock};
use strum::{AsRefStr, VariantNames};

use crate::{
    core::r#async::messaging::{ConsumerConfig, ProducerConfig},
    util::mail::{
        mailer::Mailer,
        resend::ResendClient,
        smtp::{SmtpClient, SmtpConfig},
    },
};
use std::sync::Arc;

#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MessageBrokerType {
    Redis,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MailProvider {
    Smtp,
    Resend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr, VariantNames)]
#[strum(serialize_all = "lowercase")]
pub enum MessageType {
    Events,
    Tasks,
    Emails,
}

impl MessageType {
    pub fn all_as_string() -> String {
        Self::VARIANTS.join(",")
    }

    pub fn default_str() -> &'static str {
        MessageType::Tasks.as_ref()
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct Setting {
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub echo_sql: bool,
    pub redis_url: String,
    pub jwt_secret: String,
    pub jwt_access_token_expires: i64,
    pub jwt_refresh_token_expires: i64,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_tls: bool,
    pub app_url: String,
    pub smtp_user: Option<String>,
    pub smtp_password: Option<String>,
    pub mail_provider: MailProvider,
    pub resend_api_key: Option<String>,
    pub resend_from: Option<String>,
    pub admin_email: Option<String>,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    /// Serves every Google API from one base URL instead of Google's hosts; tests point it at a mock.
    pub google_api_url: Option<String>,
    pub turnstile_secret_key: Option<String>,
    pub allowed_origins: Vec<String>,
    pub page_size_limit: Option<u64>,
    pub messaging: MessagingSetting,
    pub s3: Option<S3Setting>,
    pub backup_bucket: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct S3Setting {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
    pub public_url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct MessagingSetting {
    // Message broker type. Redis is the only supported broker.
    pub message_broker: Option<MessageBrokerType>,
    // Worker settings
    pub worker_pool_size: usize,
    // Redis settings
    pub redis_url: String,
    pub redis_channels: String,
    pub redis_default_channel: String,
}

// Global cached instance - initialized once on first access
static SETTING: LazyLock<Setting> = LazyLock::new(Setting::load_from_env);

impl Default for Setting {
    fn default() -> Self {
        Self::new()
    }
}

impl Setting {
    /// Get a cached reference to the global Setting instance
    pub fn new() -> Self {
        SETTING.clone()
    }

    /// Load settings from environment variables (internal use)
    fn load_from_env() -> Self {
        Self {
            app_host: var("APP_HOST").unwrap_or_else(|_| "localhost".to_string()),
            app_port: var("APP_PORT")
                .unwrap_or_else(|_| "8000".to_string())
                .parse()
                .unwrap_or(8000),
            database_url: var("DATABASE_URL").unwrap_or_else(|_| {
                "postgresql://postgres:password@localhost:5432/axum_toasty".to_string()
            }),
            echo_sql: var("ECHO_SQL")
                .map(|value| matches!(value.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
                .unwrap_or(false),
            redis_url: var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            jwt_secret: var("JWT_SECRET").unwrap_or_else(|_| "very-secured-secret".to_string()),
            jwt_access_token_expires: var("JWT_ACCESS_TOKEN_EXPIRES")
                .unwrap_or_else(|_| "1800".to_string()) // 30 minutes
                .parse()
                .unwrap_or(1800),
            jwt_refresh_token_expires: var("JWT_REFRESH_TOKEN_EXPIRES")
                .unwrap_or_else(|_| "604800".to_string()) // 7 days
                .parse()
                .unwrap_or(604800),
            app_url: var("APP_URL").unwrap_or_else(|_| "http://localhost:8000".to_string()),
            smtp_host: var("SMTP_HOST").unwrap_or_else(|_| "smtp.gmail.com".to_string()),
            smtp_port: var("SMTP_PORT")
                .unwrap_or_else(|_| "465".to_string())
                .parse()
                .unwrap_or(465),
            smtp_tls: var("SMTP_TLS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            smtp_user: var("SMTP_USER").ok().filter(|s| !s.is_empty()),
            smtp_password: var("SMTP_PASSWORD").ok().filter(|s| !s.is_empty()),
            mail_provider: match var("MAIL_PROVIDER")
                .unwrap_or_default()
                .to_lowercase()
                .as_str()
            {
                "resend" => MailProvider::Resend,
                _ => MailProvider::Smtp,
            },
            resend_api_key: var("RESEND_API_KEY").ok().filter(|s| !s.is_empty()),
            resend_from: var("RESEND_FROM").ok().filter(|s| !s.is_empty()),
            admin_email: var("ADMIN_EMAIL").ok().filter(|s| !s.is_empty()),
            google_client_id: var("GOOGLE_CLIENT_ID").ok().filter(|s| !s.is_empty()),
            google_client_secret: var("GOOGLE_CLIENT_SECRET").ok().filter(|s| !s.is_empty()),
            google_api_url: var("GOOGLE_API_URL")
                .ok()
                .map(|s| s.trim_end_matches('/').to_string())
                .filter(|s| !s.is_empty()),
            turnstile_secret_key: var("TURNSTILE_SECRET_KEY").ok().filter(|s| !s.is_empty()),
            allowed_origins: var("ALLOWED_ORIGINS")
                .unwrap_or_else(|_| "*".to_string())
                .split(',')
                .map(|s| s.trim().to_string())
                .collect(),
            page_size_limit: var("PAGE_SIZE_LIMIT")
                .ok()
                .and_then(|value| value.parse().ok())
                .filter(|limit| *limit > 0),
            // Messaging settings
            messaging: MessagingSetting {
                message_broker: var("MESSAGE_BROKER").ok().and_then(|s| {
                    match s.to_lowercase().as_str() {
                        "redis" => Some(MessageBrokerType::Redis),
                        _ => None,
                    }
                }),
                worker_pool_size: var("WORKER_POOL_SIZE")
                    .unwrap_or_else(|_| "10".to_string())
                    .parse()
                    .unwrap_or(10),
                // Redis
                redis_url: var("REDIS_URL")
                    .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
                redis_channels: var("REDIS_CHANNELS")
                    .unwrap_or_else(|_| MessageType::all_as_string()),
                redis_default_channel: var("REDIS_DEFAULT_CHANNEL")
                    .unwrap_or_else(|_| MessageType::default_str().to_string()),
            },
            s3: Self::load_s3_from_env(),
            backup_bucket: var("BACKUP_S3_BUCKET").ok().filter(|s| !s.is_empty()),
        }
    }

    /// The upload storage credentials pointed at the private backup bucket.
    pub fn backup_s3(&self) -> Option<S3Setting> {
        let bucket = self.backup_bucket.clone()?;
        let s3 = self.s3.clone()?;
        Some(S3Setting { bucket, ..s3 })
    }

    fn load_s3_from_env() -> Option<S3Setting> {
        let get = |key: &str| var(key).ok().filter(|s| !s.is_empty());
        let endpoint = get("S3_ENDPOINT")?;
        let bucket = get("S3_BUCKET")?;
        let public_url = get("S3_PUBLIC_URL").unwrap_or_else(|| format!("{endpoint}/{bucket}"));

        Some(S3Setting {
            region: get("S3_REGION").unwrap_or_else(|| "auto".to_string()),
            access_key: get("S3_ACCESS_KEY")?,
            secret_key: get("S3_SECRET_KEY")?,
            public_url: public_url.trim_end_matches('/').to_string(),
            endpoint,
            bucket,
        })
    }

    pub fn get_smtp_client(&self) -> Result<SmtpClient, eyre::Report> {
        if self.smtp_user.is_none() || self.smtp_password.is_none() {
            return Err(eyre::eyre!(
                "SMTP_USER or SMTP_PASSWORD is not set in environment"
            ));
        }

        let smtp_config = SmtpConfig::new(
            self.smtp_host.clone(),
            self.smtp_port,
            self.smtp_user.clone().unwrap(),
            self.smtp_password.clone().unwrap(),
            self.smtp_tls,
        );

        let smtp_client = SmtpClient::new(smtp_config)
            .map_err(|e| eyre::eyre!("Failed to create SMTP client: {}", e))?;

        Ok(smtp_client)
    }

    pub fn get_resend_client(&self) -> Result<ResendClient, eyre::Report> {
        match (&self.resend_api_key, &self.resend_from) {
            (Some(key), Some(from)) => Ok(ResendClient::new(key.clone(), from.clone())),
            _ => Err(eyre::eyre!(
                "RESEND_API_KEY or RESEND_FROM is not set in environment"
            )),
        }
    }

    pub fn get_mailer(&self) -> Result<Arc<dyn Mailer>, eyre::Report> {
        Ok(match self.mail_provider {
            MailProvider::Smtp => Arc::new(self.get_smtp_client()?),
            MailProvider::Resend => Arc::new(self.get_resend_client()?),
        })
    }

    /// Create ConsumerConfig from settings
    pub fn to_consumer_config(&self) -> eyre::Result<ConsumerConfig> {
        self.messaging.to_consumer_config()
    }

    /// Create ProducerConfig from settings
    pub fn to_producer_config(&self) -> Option<ProducerConfig> {
        self.messaging.to_producer_config()
    }
}

impl MessagingSetting {
    /// Create ConsumerConfig from messaging settings
    pub fn to_consumer_config(&self) -> eyre::Result<ConsumerConfig> {
        let broker_type = self
            .message_broker
            .as_ref()
            .ok_or_else(|| eyre::eyre!("Message broker is not configured"))?;

        match broker_type {
            MessageBrokerType::Redis => {
                let channels: Vec<String> = self
                    .redis_channels
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect();

                Ok(ConsumerConfig::redis(self.redis_url.clone(), channels))
            }
        }
    }

    /// Create ProducerConfig from settings
    pub fn to_producer_config(&self) -> Option<ProducerConfig> {
        self.message_broker
            .as_ref()
            .map(|broker_type| match broker_type {
                MessageBrokerType::Redis => ProducerConfig::redis(
                    self.redis_url.clone(),
                    self.redis_default_channel.clone(),
                ),
            })
    }
}
