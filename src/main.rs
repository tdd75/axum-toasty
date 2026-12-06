use axum_toasty::config::{
    app::App,
    setting::Setting,
    telemetry::{OtelProviders, get_subscriber, init_subscriber},
};
use dotenvy::dotenv;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    color_eyre::install()?;

    // Load settings from .env file
    let _ = dotenv();
    let setting = Setting::new();

    // Initialize telemetry
    let otel = OtelProviders::from_env()?;
    let subscriber = get_subscriber("logs/axum", setting.echo_sql, otel.as_ref());
    init_subscriber(subscriber);

    // Run the application
    let app = App::new(setting).await?;
    let result = app.run_until_stopped().await;
    if let Some(otel) = otel {
        otel.shutdown();
    }
    result?;

    Ok(())
}
