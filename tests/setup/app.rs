use axum_toasty::config::telemetry::{get_subscriber, init_subscriber};
use axum_toasty::{
    config::{app::App, setting::Setting},
    core::db::{
        connection::get_db,
        instrumented::{InstrumentedDb, InstrumentedTransaction},
    },
    util::storage::Storage,
};
use dotenvy::dotenv;
use std::sync::LazyLock;
use toasty::Db;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

// Runs before the global Setting loads so a real .env cannot turn on Turnstile in tests.
static TEST_ENV: LazyLock<()> = LazyLock::new(|| {
    // SAFETY: set once, before any test reads the environment.
    unsafe { std::env::set_var("TURNSTILE_SECRET_KEY", "") };
    // Google calls go to a local mock, with credentials set whatever the .env holds.
    unsafe {
        std::env::set_var(
            "GOOGLE_API_URL",
            super::google_mock::GOOGLE_API_URL.as_str(),
        );
        std::env::set_var("GOOGLE_CLIENT_ID", "test-client");
        std::env::set_var("GOOGLE_CLIENT_SECRET", "test-secret");
    }
    let _ = dotenv();
});

static TRACING: LazyLock<()> = LazyLock::new(|| {
    LazyLock::force(&TEST_ENV);
    let setting = Setting::new();
    let subscriber = get_subscriber("logs/test", setting.echo_sql, None);
    init_subscriber(subscriber);
    let _ = color_eyre::install();
});

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub enum DatabaseType {
    Postgres,
    Sqlite,
}

#[allow(dead_code)]
pub struct TestApp {
    pub base_url: String,
    pub db: Db,
    pub db_url: String,
    pub setting: Setting,
    pub storage: Option<Storage>,
    pub shutdown_token: CancellationToken,
}

#[allow(dead_code)]
impl TestApp {
    pub async fn spawn_app() -> Self {
        Self::spawn_app_with_db(DatabaseType::Sqlite).await
    }

    pub async fn spawn_app_with_page_size_limit(page_size_limit: u64) -> Self {
        LazyLock::force(&TEST_ENV);
        LazyLock::force(&TRACING);

        let test_db_name = Self::random_db_name().await;
        let test_db_url = Self::get_sqlite_memory_url(&test_db_name);

        let mut setting = Setting::new();
        setting.database_url = test_db_url.clone();
        setting.app_port = 0;
        setting.messaging.message_broker = None;
        setting.page_size_limit = Some(page_size_limit);

        let db = get_db(&setting).await.unwrap();
        Self::create_schema_from_models(&db).await.unwrap();

        let app = App::new_with_db(setting, db.clone()).await.unwrap();
        let base_url = app.base_url.clone();
        let setting = (*app.app_state.setting).clone();
        let shutdown_token = app.app_state.shutdown_token.clone();
        let db = app.app_state.db.inner().clone();

        tokio::spawn(app.run_until_stopped());

        Self {
            base_url,
            db,
            db_url: test_db_url,
            setting,
            storage: None,
            shutdown_token,
        }
    }

    pub async fn spawn_db_only() -> Self {
        LazyLock::force(&TEST_ENV);
        LazyLock::force(&TRACING);

        let test_db_name = Self::random_db_name().await;
        let test_db_url = Self::get_sqlite_memory_url(&test_db_name);

        let mut setting = Setting::new();
        setting.database_url = test_db_url.clone();
        setting.messaging.message_broker = None;

        let db = get_db(&setting).await.unwrap();
        Self::create_schema_from_models(&db).await.unwrap();

        Self {
            base_url: String::new(),
            db,
            db_url: test_db_url,
            setting,
            storage: None,
            shutdown_token: CancellationToken::new(),
        }
    }

    pub async fn create_schema_from_models(db: &Db) -> eyre::Result<()> {
        db.push_schema().await?;
        Ok::<_, eyre::Report>(())
    }

    pub fn create_app_state(&self) -> axum_toasty::config::app::AppState {
        axum_toasty::config::app::AppState {
            db: self.db.clone().into(),
            setting: std::sync::Arc::new(self.setting.clone()),
            producer: None,
            storage: None,
            shutdown_token: CancellationToken::new(),
        }
    }

    pub async fn begin_transaction(&self) -> InstrumentedTransaction {
        InstrumentedDb::from(self.db.clone())
            .begin_transaction()
            .await
            .unwrap()
    }

    /// Compute database type from URL
    pub fn get_db_type(&self) -> DatabaseType {
        if self.db_url.starts_with("sqlite:") {
            DatabaseType::Sqlite
        } else if self.db_url.starts_with("postgres://") || self.db_url.starts_with("postgresql://")
        {
            DatabaseType::Postgres
        } else {
            panic!("Unsupported database URL format: {}", self.db_url)
        }
    }

    /// Extract database name from URL
    pub fn get_db_name(&self) -> Option<String> {
        match self.get_db_type() {
            DatabaseType::Sqlite => {
                // Extract file path from sqlite:path/to/file.db
                self.db_url
                    .strip_prefix("sqlite:")
                    .map(|path| path.to_string())
            }
            DatabaseType::Postgres => {
                // Extract database name from postgres://user:pass@host:port/dbname
                if let Some(last_slash) = self.db_url.rfind('/') {
                    let db_name = &self.db_url[last_slash + 1..];
                    if !db_name.is_empty() {
                        Some(db_name.to_string())
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        }
    }

    pub async fn spawn_app_with_db(db_type: DatabaseType) -> Self {
        match db_type {
            DatabaseType::Sqlite => Self::spawn_app_sqlite().await,
            DatabaseType::Postgres => Self::spawn_app_postgres().await,
        }
    }

    async fn random_db_name() -> String {
        format!("test_db_{}", Uuid::new_v4().to_string().replace("-", "_"))
    }

    async fn create_and_run_app(test_db_url: String) -> (String, Db, CancellationToken) {
        LazyLock::force(&TRACING);
        // Build the app
        let mut setting = Setting::new();
        setting.database_url = test_db_url;
        setting.app_port = 0;
        setting.messaging.message_broker = None; // Disable message broker for tests
        let app = App::new(setting).await.unwrap();

        let base_url = app.base_url.clone();
        let shutdown_token = app.app_state.shutdown_token.clone();

        let db_clone = get_db(&app.app_state.setting).await.unwrap();

        tokio::spawn(app.run_until_stopped());

        (base_url, db_clone, shutdown_token)
    }

    async fn create_and_run_app_with_db(
        test_db_url: String,
        db: Db,
    ) -> (String, Db, Storage, CancellationToken) {
        LazyLock::force(&TRACING);
        let mut setting = Setting::new();
        setting.database_url = test_db_url;
        setting.app_port = 0;
        setting.messaging.message_broker = None;

        let db_clone = db.clone();

        let mut app = App::new_with_db(setting, db).await.unwrap();
        let storage = Storage::memory("http://storage.test").unwrap();
        app.app_state.storage = Some(storage.clone());
        let base_url = app.base_url.clone();
        let shutdown_token = app.app_state.shutdown_token.clone();

        tokio::spawn(app.run_until_stopped());

        (base_url, db_clone, storage, shutdown_token)
    }

    async fn connect_sqlite_memory_db(database_url: &str) -> eyre::Result<Db> {
        let mut setting = Setting::new();
        setting.database_url = database_url.to_string();
        get_db(&setting).await
    }

    async fn spawn_app_sqlite() -> Self {
        LazyLock::force(&TEST_ENV);

        let test_db_name = Self::random_db_name().await;
        let test_db_url = Self::get_sqlite_memory_url(&test_db_name);
        let db = Self::connect_sqlite_memory_db(&test_db_url).await.unwrap();
        Self::create_schema_from_models(&db).await.unwrap();

        let (base_url, db, storage, shutdown_token) =
            Self::create_and_run_app_with_db(test_db_url.clone(), db).await;

        let mut setting = Setting::new();
        setting.database_url = test_db_url.clone();

        Self {
            base_url,
            db,
            db_url: test_db_url,
            setting,
            storage: Some(storage),
            shutdown_token,
        }
    }

    fn get_sqlite_memory_url(_test_db_name: &str) -> String {
        "sqlite::memory:".to_string()
    }

    /// Spawn test app with PostgreSQL (dedicated test database)
    async fn spawn_app_postgres() -> Self {
        LazyLock::force(&TEST_ENV);

        let test_db_name = Self::random_db_name().await;
        let test_db_url = Self::setup_postgres_database(&test_db_name).await;

        let (base_url, db, shutdown_token) = Self::create_and_run_app(test_db_url.clone()).await;

        let mut setting = Setting::new();
        setting.database_url = test_db_url.clone();

        Self {
            base_url,
            db,
            db_url: test_db_url,
            setting,
            storage: None,
            shutdown_token,
        }
    }

    fn get_postgres_test_url(test_db_name: &str) -> String {
        let setting = Setting::new();
        let db_url = &setting.database_url;
        if let Some(last_slash) = db_url.rfind('/') {
            format!("{}/{}", &db_url[..last_slash], test_db_name)
        } else {
            panic!("Invalid DATABASE_URL format: {}", db_url)
        }
    }

    async fn setup_postgres_database(test_db_name: &str) -> String {
        let test_db_url = Self::get_postgres_test_url(test_db_name);
        // Postgres setup requires db operations, for toasty, we use sqlite in memory for tests.
        test_db_url
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {}
}
