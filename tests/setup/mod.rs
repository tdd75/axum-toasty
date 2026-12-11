use tokio::sync::Mutex;

pub mod app;
pub mod fixture;
pub mod google_mock;

pub static WEBSOCKET_TEST_LOCK: Mutex<()> = Mutex::const_new(());
