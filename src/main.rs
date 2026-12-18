mod adb;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::time::Instant;
use tracing::info;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "we-are-warrior-bot",
    version,
    about = "ADB bot for We Are Warrior"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Save a PNG of the phone screen
    Shot {
        /// Output file path
        path: PathBuf,
    },
    /// Tap a point on the phone screen
    Tap { x: u32, y: u32 },
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();

    match Cli::parse().command {
        Command::Shot { path } => {
            let started = Instant::now();
            let png = adb::screenshot()?;
            let ms = started.elapsed().as_millis();
            std::fs::write(&path, png)?;
            info!(path = %path.display(), ms, "screenshot saved");
        }
        Command::Tap { x, y } => {
            let started = Instant::now();
            adb::tap(adb::Point { x, y })?;
            info!(x, y, ms = started.elapsed().as_millis(), "tapped");
        }
    }
    Ok(())
}
