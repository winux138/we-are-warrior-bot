mod adb;
mod bot;
mod image;
mod state;
mod template;

use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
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
    /// Play the battle loop on the phone
    Run {
        /// Maximum number of state machine steps (0 = unlimited)
        #[arg(long, default_value_t = 0)]
        steps: u32,
        /// Re-enter the event world via the shop before each battle cycle
        #[arg(long)]
        event: bool,
    },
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
        Command::Shot { path } => shot(&path),
        Command::Tap { x, y } => tap(x, y),
        Command::Crop {
            input,
            output,
            x,
            y,
            width,
            height,
        } => crop(&input, &output, x, y, width, height),
        Command::Scale {
            input,
            output,
            factor,
        } => scale(&input, &output, factor),
        Command::State { file } => show_state(file.as_deref()),
        Command::Run { steps, event } => run(steps, event),
        Command::Diff { a, b, threshold } => diff(&a, &b, threshold),
        Command::Find {
            screen,
            template,
            threshold,
        } => find(&screen, &template, threshold),
    }
}

fn shot(path: &Path) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let started = Instant::now();
    let png = adb::screenshot()?;
    let ms = started.elapsed().as_millis();
    std::fs::write(path, png)?;
    info!(path = %path.display(), ms, "screenshot saved");
    Ok(())
}

fn tap(x: u32, y: u32) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let started = Instant::now();
    adb::tap(adb::Point { x, y })?;
    info!(x, y, ms = started.elapsed().as_millis(), "tapped");
    Ok(())
}

fn read_image(path: &Path) -> std::result::Result<image::RgbImage, Box<dyn std::error::Error>> {
    Ok(image::RgbImage::decode(&std::fs::read(path)?)?)
}

fn crop(
    input: &Path,
    output: &Path,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let source = read_image(input)?;
    let cropped = source.crop(image::Rect {
        x,
        y,
        width,
        height,
    })?;
    std::fs::write(output, cropped.encode()?)?;
    info!(path = %output.display(), width, height, "cropped");
    Ok(())
}

fn scale(
    input: &Path,
    output: &Path,
    factor: u32,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let source = read_image(input)?;
    let small = source.downscale(factor)?;
    std::fs::write(output, small.encode()?)?;
    info!(path = %output.display(), factor, "scaled");
    Ok(())
}

fn show_state(file: Option<&Path>) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let started = Instant::now();
    let screen = match file {
        Some(path) => read_image(path)?,
        None => image::RgbImage::decode(&adb::screenshot()?)?,
    };
    let classified = state::Classifier::load()?.classify(&screen)?;
    info!(
        screen = classified.as_str(),
        ms = started.elapsed().as_millis(),
        "classified"
    );
    Ok(())
}

fn run(steps: u32, event: bool) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let classifier = state::Classifier::load()?;
    bot::run(&classifier, steps, event)?;
    Ok(())
}

fn diff(a: &Path, b: &Path, threshold: u8) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let first = read_image(a)?;
    let second = read_image(b)?;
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
    Ok(())
}

fn find(
    screen: &Path,
    template: &Path,
    threshold: f32,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let screen = read_image(screen)?;
    let template = read_image(template)?;
    if let Some(template::Found { x, y, score }) =
        template::locate(&screen, &template, None, threshold)?
    {
        info!(x, y, score, "found");
    } else {
        info!(threshold, "not found");
    }
    Ok(())
}
