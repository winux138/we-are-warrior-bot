use crate::adb::{self, AdbError, Point};
use crate::image::{ImageError, RgbImage};
use crate::state::{Classifier, Screen, StateError};
use std::thread::sleep;
use std::time::Duration;
use thiserror::Error;
use tracing::{info, warn};

const HOME_START: Point = Point { x: 540, y: 1650 };
const BATTLE_TROOP: Point = Point { x: 855, y: 2030 };
const RESULT_CONTINUE: Point = Point { x: 540, y: 1500 };
const SUMMARY_CONTINUE: Point = Point { x: 540, y: 1690 };
const END_OF_BATTLE_CONTINUE: Point = Point { x: 540, y: 1680 };

const BATTLE_TAPS_PER_CHECK: u32 = 3;
const UNKNOWN_RETRIES: u32 = 5;
const TAP_PAUSE: Duration = Duration::from_millis(150);
const SCREEN_PAUSE: Duration = Duration::from_millis(600);
const UNKNOWN_PAUSE: Duration = Duration::from_millis(400);

#[derive(Debug, Error)]
pub enum BotError {
    #[error("adb error: {0}")]
    Adb(#[from] AdbError),
    #[error("image error: {0}")]
    Image(#[from] ImageError),
    #[error("state error: {0}")]
    State(#[from] StateError),
}

pub const fn action_for(screen: Screen) -> Option<Point> {
    match screen {
        Screen::Home => Some(HOME_START),
        Screen::Battle => Some(BATTLE_TROOP),
        Screen::Result => Some(RESULT_CONTINUE),
        Screen::Summary => Some(SUMMARY_CONTINUE),
        Screen::EndOfBattle => Some(END_OF_BATTLE_CONTINUE),
        Screen::Unknown => None,
    }
}

fn observe(classifier: &Classifier) -> std::result::Result<Screen, BotError> {
    for attempt in 0..UNKNOWN_RETRIES {
        let png = adb::screenshot()?;
        let image = RgbImage::decode(&png)?;
        let screen = classifier.classify(&image)?;
        if screen != Screen::Unknown || attempt + 1 == UNKNOWN_RETRIES {
            return Ok(screen);
        }
        sleep(UNKNOWN_PAUSE);
    }
    Ok(Screen::Unknown)
}

pub fn run(classifier: &Classifier, max_steps: u32) -> std::result::Result<(), BotError> {
    for step in 1..=max_steps {
        let screen = observe(classifier)?;
        let Some(point) = action_for(screen) else {
            warn!(step, screen = screen.as_str(), "unknown screen, stopping");
            return Ok(());
        };

        let taps = if screen == Screen::Battle {
            BATTLE_TAPS_PER_CHECK
        } else {
            1
        };
        for _ in 0..taps {
            adb::tap(point)?;
            sleep(TAP_PAUSE);
        }
        info!(
            step,
            screen = screen.as_str(),
            x = point.x,
            y = point.y,
            taps,
            "acted"
        );
        sleep(SCREEN_PAUSE);
    }
    Ok(())
}

#[cfg(test)]
// Source-local tests: action bindings are private to the loop.
mod tests {
    use super::*;

    #[test]
    fn maps_every_known_screen_to_a_point() {
        assert_eq!(action_for(Screen::Home), Some(HOME_START));
        assert_eq!(action_for(Screen::Battle), Some(BATTLE_TROOP));
        assert_eq!(action_for(Screen::Result), Some(RESULT_CONTINUE));
        assert_eq!(action_for(Screen::Summary), Some(SUMMARY_CONTINUE));
        assert_eq!(
            action_for(Screen::EndOfBattle),
            Some(END_OF_BATTLE_CONTINUE)
        );
        assert_eq!(action_for(Screen::Unknown), None);
    }
}
