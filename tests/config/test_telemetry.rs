use axum_toasty::config::telemetry::{get_subscriber, with_sql_filter};
use tracing::Level;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt};

#[test]
fn creates_subscriber() {
    let subscriber = get_subscriber("/tmp", false, None);
    assert!(std::mem::size_of_val(&subscriber) > 0);
}

#[test]
fn subscriber_can_be_used_as_default_without_panicking() {
    let result = std::panic::catch_unwind(|| {
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(Level::INFO)
            .with_test_writer()
            .finish();
        let _guard = tracing::subscriber::set_default(subscriber);
    });

    assert!(result.is_ok());
}

#[test]
fn sql_query_debug_is_disabled_when_echo_sql_is_false() {
    let subscriber =
        tracing_subscriber::registry().with(with_sql_filter(EnvFilter::new("debug"), false));

    tracing::subscriber::with_default(subscriber, || {
        assert!(!tracing::enabled!(target: "toasty::query", Level::DEBUG));
        assert!(!tracing::enabled!(target: "toasty_driver_postgresql", Level::DEBUG));
    });
}

#[test]
fn sql_query_debug_is_enabled_when_echo_sql_is_true() {
    let subscriber =
        tracing_subscriber::registry().with(with_sql_filter(EnvFilter::new("info"), true));

    tracing::subscriber::with_default(subscriber, || {
        assert!(tracing::enabled!(target: "toasty::query", Level::DEBUG));
        assert!(tracing::enabled!(target: "toasty_driver_postgresql", Level::DEBUG));
    });
}
