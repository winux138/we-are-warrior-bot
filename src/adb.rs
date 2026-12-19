use std::process::Command;
use std::time::Duration;
use thiserror::Error;

const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

#[derive(Debug, Error)]
pub enum AdbError {
    #[error("failed to run adb: {0}")]
    Spawn(#[from] std::io::Error),
    #[error("adb exited with status {0}")]
    Status(std::process::ExitStatus),
    #[error("screencap did not return PNG data")]
    NotPng,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: u32,
    pub y: u32,
}

fn run(args: &[&str]) -> std::result::Result<Vec<u8>, AdbError> {
    let output = Command::new("adb").args(args).output()?;
    if !output.status.success() {
        return Err(AdbError::Status(output.status));
    }
    Ok(output.stdout)
}

fn validate_png(data: &[u8]) -> std::result::Result<(), AdbError> {
    if data.starts_with(PNG_MAGIC) {
        Ok(())
    } else {
        Err(AdbError::NotPng)
    }
}

pub fn screenshot() -> std::result::Result<Vec<u8>, AdbError> {
    let data = run(&["exec-out", "screencap", "-p"])?;
    validate_png(&data)?;
    Ok(data)
}

pub fn tap(point: Point) -> std::result::Result<(), AdbError> {
    let x = point.x.to_string();
    let y = point.y.to_string();
    run(&["shell", "input", "tap", &x, &y])?;
    Ok(())
}

pub fn hold(point: Point, duration: Duration) -> std::result::Result<(), AdbError> {
    let x = point.x.to_string();
    let y = point.y.to_string();
    let millis = duration.as_millis().to_string();
    run(&["shell", "input", "swipe", &x, &y, &x, &y, &millis])?;
    Ok(())
}

#[cfg(test)]
// Source-local tests: validate_png is a private boundary check.
mod tests {
    use super::*;

    #[test]
    fn validate_png_accepts_magic_and_rejects_other_data() {
        assert!(validate_png(b"\x89PNG\r\n\x1a\nrest").is_ok());
        assert!(matches!(validate_png(b"not a png"), Err(AdbError::NotPng)));
    }
}
