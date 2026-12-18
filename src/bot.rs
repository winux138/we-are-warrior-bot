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
const FOOD_TAB: Point = Point { x: 300, y: 2230 };
const HOME_TAB: Point = Point { x: 530, y: 2230 };
const UPGRADE_BUY: Point = Point { x: 885, y: 1425 };
/// Red close cross on the coin offer popup. Never tap any purchase button there.
const OFFER_CLOSE: Point = Point { x: 540, y: 1455 };
const SKILL_ONE: Point = Point { x: 766, y: 1824 };
const SKILL_TWO: Point = Point { x: 948, y: 1824 };
/// Red close cross on the rewarded-ad popup. Never tap any claim button there.
const AD_CLOSE: Point = Point { x: 540, y: 2070 };

const BATTLES_PER_CYCLE: u32 = 3;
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

#[derive(Debug, Default)]
struct Context {
    battles_done: u32,
    in_battle: bool,
    offer_seen: bool,
}

const fn next_action(ctx: &mut Context, screen: Screen) -> Option<Point> {
    match screen {
        Screen::Battle => {
            ctx.in_battle = true;
            Some(BATTLE_TROOP)
        }
        Screen::Unknown => None,
        Screen::Offer => {
            ctx.offer_seen = true;
            Some(OFFER_CLOSE)
        }
        Screen::AdReward => Some(AD_CLOSE),
        Screen::Result => Some(RESULT_CONTINUE),
        Screen::Summary => Some(SUMMARY_CONTINUE),
        Screen::Victory | Screen::EndOfBattle => Some(END_OF_BATTLE_CONTINUE),
        Screen::FoodTab => {
            if ctx.offer_seen {
                ctx.offer_seen = false;
                ctx.battles_done = 0;
                Some(HOME_TAB)
            } else {
                Some(UPGRADE_BUY)
            }
        }
        Screen::Home => {
            if ctx.in_battle {
                ctx.in_battle = false;
                ctx.battles_done += 1;
            }
            if ctx.battles_done >= BATTLES_PER_CYCLE {
                Some(FOOD_TAB)
            } else {
                Some(HOME_START)
            }
        }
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
    let mut ctx = Context::default();
    let mut step = 0u32;
    loop {
        if max_steps > 0 && step >= max_steps {
            return Ok(());
        }
        step += 1;

        let screen = observe(classifier)?;
        if screen == Screen::Battle && !ctx.in_battle {
            for point in [SKILL_ONE, SKILL_TWO] {
                adb::tap(point)?;
                sleep(TAP_PAUSE);
            }
            info!(step, "used battle skills");
        }
        let Some(point) = next_action(&mut ctx, screen) else {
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
}

#[cfg(test)]
// Source-local tests: the cycle rules are private to the loop.
mod tests {
    use super::*;

    #[test]
    fn plays_three_battles_then_upgrades_until_offer() {
        let mut ctx = Context::default();
        assert_eq!(next_action(&mut ctx, Screen::Home), Some(HOME_START));
        for battle in 1..=BATTLES_PER_CYCLE {
            assert_eq!(next_action(&mut ctx, Screen::Battle), Some(BATTLE_TROOP));
            assert_eq!(
                next_action(&mut ctx, Screen::EndOfBattle),
                Some(END_OF_BATTLE_CONTINUE)
            );
            let action = next_action(&mut ctx, Screen::Home);
            if battle < BATTLES_PER_CYCLE {
                assert_eq!(action, Some(HOME_START));
            } else {
                assert_eq!(action, Some(FOOD_TAB));
            }
        }

        assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(UPGRADE_BUY));
        assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(UPGRADE_BUY));
        assert_eq!(next_action(&mut ctx, Screen::Offer), Some(OFFER_CLOSE));
        assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(HOME_TAB));
        assert_eq!(next_action(&mut ctx, Screen::Home), Some(HOME_START));
        assert_eq!(ctx.battles_done, 0);
    }

    #[test]
    fn unknown_screen_stops_the_loop() {
        let mut ctx = Context::default();
        assert_eq!(next_action(&mut ctx, Screen::Unknown), None);
    }
}
