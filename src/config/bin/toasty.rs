use axum_toasty::{config::setting::Setting, core::db::connection::get_db};
use dotenvy::dotenv;
use eyre::eyre;
use std::env;
use toasty_cli::{Config, ToastyCli};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    color_eyre::install()?;

    if env::args()
        .skip(1)
        .any(|arg| arg == "-h" || arg == "--help")
    {
        print_help();
        return Ok(());
    }

    let _ = dotenv();
    let setting = Setting::new();
    let db = get_db(&setting).await?;
    let config = Config::load().map_err(|err| eyre!("{err}"))?;

    ToastyCli::with_config(db, config)
        .parse_and_run()
        .await
        .map_err(|err| eyre!("{err}"))?;

    Ok(())
}

fn print_help() {
    println!("Toasty CLI - Database migration and management tool");
    println!();
    println!("Usage: toasty migration <COMMAND>");
    println!();
    println!("Commands:");
    println!("  generate  Generate a SQL migration from current Toasty models");
    println!("  apply     Apply pending migrations");
    println!("  snapshot  Print the current schema snapshot");
    println!("  drop      Remove a migration from history and disk");
    println!("  reset     Drop all tables and optionally re-apply migrations");
    println!();
    println!("Examples:");
    println!("  cargo run --bin toasty -- migration generate");
    println!("  cargo run --bin toasty -- migration apply");
}
