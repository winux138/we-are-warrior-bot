mod adb;
mod image;
mod state;
mod template;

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
    /// Copy a rectangle from a PNG file
    Crop {
        input: PathBuf,
        output: PathBuf,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    /// Shrink a PNG file by an integer factor
    Scale {
        input: PathBuf,
        output: PathBuf,
        factor: u32,
    },
    /// Classify the current phone screen, or a PNG file when given
    State { file: Option<PathBuf> },
    /// Report the bounding box of changed pixels between two PNG files
    Diff {
        a: PathBuf,
        b: PathBuf,
        #[arg(long, default_value_t = 8)]
        threshold: u8,
    },
    /// Find a template inside a screenshot
    Find {
        screen: PathBuf,
        template: PathBuf,
        /// Minimum normalised cross-correlation score (0-1)
        #[arg(long, default_value_t = 0.9)]
        threshold: f32,
    },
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
        Command::Crop {
            input,
            output,
            x,
            y,
            width,
            height,
        } => {
            let source = std::fs::read(&input)?;
            let image = image::RgbImage::decode(&source)?;
            let cropped = image.crop(image::Rect {
                x,
                y,
                width,
                height,
            })?;
            std::fs::write(&output, cropped.encode()?)?;
            info!(path = %output.display(), width, height, "cropped");
        }
        Command::Scale {
            input,
            output,
            factor,
        } => {
            let source = std::fs::read(&input)?;
            let image = image::RgbImage::decode(&source)?;
            let small = image.downscale(factor)?;
            std::fs::write(&output, small.encode()?)?;
            info!(path = %output.display(), factor, "scaled");
        }
        Command::State { file } => {
            let started = Instant::now();
            let bytes = match file {
                Some(path) => std::fs::read(path)?,
                None => adb::screenshot()?,
            };
            let screen = image::RgbImage::decode(&bytes)?;
            let screen_state = state::Classifier::load()?.classify(&screen)?;
            info!(
                screen = screen_state.as_str(),
                ms = started.elapsed().as_millis(),
                "classified"
            );
        }
        Command::Diff { a, b, threshold } => {
            let first = image::RgbImage::decode(&std::fs::read(&a)?)?;
            let second = image::RgbImage::decode(&std::fs::read(&b)?)?;
            if let Some(rect) = first.changed_bounds(&second, threshold)? {
                info!(
                    x = rect.x,
                    y = rect.y,
                    width = rect.width,
                    height = rect.height,
                    "changed"
                );
            } else {
                info!("identical");
            }
        }
        Command::Find {
            screen,
            template,
            threshold,
        } => {
            let screen_bytes = std::fs::read(&screen)?;
            let template_bytes = std::fs::read(&template)?;
            let screen = image::RgbImage::decode(&screen_bytes)?;
            let template = image::RgbImage::decode(&template_bytes)?;
            let found = template::locate(&screen, &template, None, threshold)?;
            match found {
                Some(template::Found { x, y, score }) => {
                    info!(x, y, score, "found");
                }
                None => {
                    info!(threshold, "not found");
                }
            }
        }
    }
    Ok(())
}
