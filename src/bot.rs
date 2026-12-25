use crate::adb::{self, AdbError, Point};
use crate::image::{ImageError, RgbImage};
use crate::state::{Classifier, Screen, StateError};
use crate::template::{self, MatchError};
use std::thread::sleep;
use std::time::Duration;
use thiserror::Error;
use tracing::{info, warn};

const HOME_START: Point = Point { x: 540, y: 1650 };
const RESULT_CONTINUE: Point = Point { x: 540, y: 1500 };
const SUMMARY_CONTINUE: Point = Point { x: 540, y: 1690 };
const END_OF_BATTLE_CONTINUE: Point = Point { x: 540, y: 1680 };
const FOOD_TAB: Point = Point { x: 300, y: 2230 };
const HOME_TAB: Point = Point { x: 530, y: 2230 };
const UPGRADE_BUY: Point = Point { x: 885, y: 1425 };
const TROOP_BUY_MID: Point = Point { x: 534, y: 1015 };
const TROOP_BUY_RIGHT: Point = Point { x: 840, y: 1015 };
/// Red close cross on the coin offer popup. Never tap any purchase button there.
const OFFER_CLOSE: Point = Point { x: 540, y: 1455 };
const OFFER_BOLTS_CLOSE: Point = Point { x: 540, y: 1505 };
const OFFER_CURRENCY_CLOSE: Point = Point { x: 540, y: 1470 };
const HERO_SPAWN: Point = Point { x: 165, y: 1816 };
const SKILL_LEFT: Point = Point { x: 562, y: 1816 };
const SKILL_ZOMBIE: Point = Point { x: 751, y: 1816 };
const SKILL_RIGHT: Point = Point { x: 940, y: 1816 };
/// Red close cross on the rewarded-ad popup. Never tap any claim button there.
const AD_CLOSE: Point = Point { x: 540, y: 2050 };
const NOTICE_CLOSE: Point = Point { x: 540, y: 1815 };
const SHOP_TAB: Point = Point { x: 930, y: 2230 };
const SPACE_CHEST_GET: Point = Point { x: 885, y: 1975 };
const CHEST_BLUE_GET: Point = Point { x: 540, y: 1790 };
const EVENT_INTRO_ENTER: Point = Point { x: 540, y: 1726 };
const EVOLUTION_CONFIRM: Point = Point { x: 540, y: 1580 };
const NEW_WORLD_CONTINUE: Point = Point { x: 540, y: 2000 };
const STATS_CLOSE: Point = Point { x: 540, y: 1875 };
const CONNECT_CLOSE: Point = Point { x: 540, y: 1880 };
const REWARD_CONTINUE: Point = Point { x: 540, y: 1200 };

const STAGES: u32 = 6;
const BATTLE_TAPS_PER_CHECK: u32 = 3;
const UNKNOWN_RETRIES: u32 = 15;
const TAP_PAUSE: Duration = Duration::from_millis(150);
const SCREEN_PAUSE: Duration = Duration::from_millis(600);
const UNKNOWN_PAUSE: Duration = Duration::from_millis(400);
const ZOMBIE_DELAY_CHECKS: u32 = 12;
const UPGRADE_HOLD: Duration = Duration::from_secs(5);

#[derive(Debug, Error)]
pub enum BotError {
    #[error("adb error: {0}")]
    Adb(#[from] AdbError),
    #[error("image error: {0}")]
    Image(#[from] ImageError),
    #[error("state error: {0}")]
    State(#[from] StateError),
    #[error("match error: {0}")]
    Match(#[from] MatchError),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum EventState {
    #[default]
    Normal,
    Outside,
    Inside,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum UpgradePhase {
    #[default]
    TroopMid,
    TroopRight,
    Food,
    Done,
}

#[derive(Debug)]
struct Context {
    battles_done: u32,
    in_battle: bool,
    event: EventState,
    troops: u32,
    stage: u32,
    upgrade_phase: UpgradePhase,
    check_evolution: bool,
    battle_checks: u32,
    zombies_used: bool,
}

impl Default for Context {
    fn default() -> Self {
        Self {
            battles_done: 0,
            in_battle: false,
            event: EventState::Normal,
            troops: 0,
            stage: 1,
            upgrade_phase: UpgradePhase::TroopMid,
            check_evolution: false,
            battle_checks: 0,
            zombies_used: false,
        }
    }
}

const fn troop_point(troops: u32) -> Point {
    match troops {
        0 | 1 => Point { x: 675, y: 2135 },
        2 => Point { x: 780, y: 2135 },
        _ => Point { x: 885, y: 2135 },
    }
}

fn rightmost_troop_card(image: &RgbImage) -> Option<Point> {
    let width = image.width();
    let luminance = |x: u32, y: u32| -> i32 {
        let idx = ((y * width + x) * 3) as usize;
        let pixel = &image.pixels()[idx..idx + 3];
        i32::from(pixel[0]) + i32::from(pixel[1]) + i32::from(pixel[2])
    };
    let mut best_runs: Vec<(u32, u32)> = Vec::new();
    let mut best_total = 0u32;
    for y in 1995..2015 {
        let mut runs = Vec::new();
        let mut start = None;
        for x in 350..=1000 {
            let edge = x < 1000 && (luminance(x, y) - luminance(x, y - 2)).abs() > 80;
            if edge && start.is_none() {
                start = Some(x);
            } else if !edge && let Some(run_start) = start.take() {
                let run_width = x - run_start;
                if (80..=300).contains(&run_width) {
                    runs.push((run_start, x - 1));
                }
            }
        }
        let total: u32 = runs
            .iter()
            .map(|&(start_x, end_x)| end_x - start_x + 1)
            .sum();
        if total > best_total {
            best_total = total;
            best_runs = runs;
        }
    }
    let &(start_x, end_x) = best_runs.last()?;
    Some(Point {
        x: u32::midpoint(start_x, end_x),
        y: 2135,
    })
}

const fn next_stage(stage: u32) -> u32 {
    if stage >= STAGES { 1 } else { stage + 1 }
}

const fn advance_upgrade_phase_after_offer(ctx: &mut Context) {
    ctx.upgrade_phase = match ctx.upgrade_phase {
        UpgradePhase::TroopMid | UpgradePhase::TroopRight => UpgradePhase::Food,
        UpgradePhase::Food | UpgradePhase::Done => UpgradePhase::Done,
    };
}

fn slot_has_card(image: &RgbImage, x: u32) -> bool {
    let mut blue = 0u32;
    let mut total = 0u32;
    for y in 680..840 {
        for px in x..x + 150 {
            let idx = ((y * image.width() + px) * 3) as usize;
            let pixel = &image.pixels()[idx..idx + 3];
            let red = i32::from(pixel[0]);
            let green = i32::from(pixel[1]);
            let channel_blue = i32::from(pixel[2]);
            if channel_blue > 100 && channel_blue > red + 30 && channel_blue > green + 10 {
                blue += 1;
            }
            total += 1;
        }
    }
    blue * 10 > total
}

fn count_troop_cards(image: &RgbImage) -> u32 {
    let count = [140, 440, 745]
        .into_iter()
        .filter(|&x| slot_has_card(image, x))
        .count();
    u32::try_from(count).unwrap_or(1).clamp(1, 3)
}

fn in_event_world(image: &RgbImage) -> bool {
    let mut red = 0u32;
    let mut total = 0u32;
    for y in 2225..2390 {
        for x in 5..200 {
            let idx = ((y * image.width() + x) * 3) as usize;
            let p = &image.pixels()[idx..idx + 3];
            if p[0] > 150 && p[1] < 100 && p[2] < 100 {
                red += 1;
            }
            total += 1;
        }
    }
    red * 5 > total
}

const fn next_action(ctx: &mut Context, screen: Screen) -> Option<Point> {
    match screen {
        Screen::Battle => {
            ctx.in_battle = true;
            Some(troop_point(ctx.troops))
        }
        Screen::Unknown => None,
        Screen::Offer => {
            advance_upgrade_phase_after_offer(ctx);
            Some(OFFER_CLOSE)
        }
        Screen::OfferBolts => {
            advance_upgrade_phase_after_offer(ctx);
            Some(OFFER_BOLTS_CLOSE)
        }
        Screen::OfferCurrency => {
            advance_upgrade_phase_after_offer(ctx);
            Some(OFFER_CURRENCY_CLOSE)
        }
        Screen::AdReward => Some(AD_CLOSE),
        Screen::Shop => Some(SPACE_CHEST_GET),
        Screen::ChestPopup => Some(CHEST_BLUE_GET),
        Screen::EventIntro | Screen::EventExit => Some(EVENT_INTRO_ENTER),
        Screen::Notice => Some(NOTICE_CLOSE),
        Screen::Stats => {
            ctx.upgrade_phase = match ctx.upgrade_phase {
                UpgradePhase::TroopMid => UpgradePhase::TroopRight,
                UpgradePhase::TroopRight | UpgradePhase::Food | UpgradePhase::Done => {
                    UpgradePhase::Food
                }
            };
            Some(STATS_CLOSE)
        }
        Screen::ConnectAccount => Some(CONNECT_CLOSE),
        Screen::ChestReward => Some(REWARD_CONTINUE),
        Screen::Evolution => {
            ctx.check_evolution = false;
            Some(EVOLUTION_CONFIRM)
        }
        Screen::NewWorld => {
            ctx.troops = 0;
            ctx.battles_done = 0;
            ctx.stage = 1;
            ctx.upgrade_phase = UpgradePhase::TroopMid;
            Some(NEW_WORLD_CONTINUE)
        }
        Screen::Result => Some(RESULT_CONTINUE),
        Screen::Summary => Some(SUMMARY_CONTINUE),
        Screen::Victory => {
            ctx.check_evolution = true;
            Some(END_OF_BATTLE_CONTINUE)
        }
        Screen::EndOfBattle => Some(END_OF_BATTLE_CONTINUE),
        Screen::FoodTab => {
            ctx.check_evolution = false;
            match ctx.upgrade_phase {
                UpgradePhase::TroopMid => Some(TROOP_BUY_MID),
                UpgradePhase::TroopRight => Some(TROOP_BUY_RIGHT),
                UpgradePhase::Food => Some(UPGRADE_BUY),
                UpgradePhase::Done => {
                    ctx.upgrade_phase = UpgradePhase::TroopMid;
                    ctx.battles_done = 0;
                    ctx.stage = next_stage(ctx.stage);
                    Some(HOME_TAB)
                }
            }
        }
        Screen::Home => {
            if ctx.in_battle {
                ctx.in_battle = false;
                ctx.battles_done += 1;
            }
            if matches!(ctx.event, EventState::Outside) {
                Some(SHOP_TAB)
            } else if ctx.check_evolution
                || ctx.battles_done >= ctx.stage
                || (matches!(ctx.event, EventState::Inside) && ctx.troops == 0)
            {
                ctx.upgrade_phase = UpgradePhase::TroopMid;
                Some(FOOD_TAB)
            } else {
                Some(HOME_START)
            }
        }
    }
}

fn observe(classifier: &Classifier) -> std::result::Result<(Screen, RgbImage), BotError> {
    for attempt in 0..UNKNOWN_RETRIES {
        let png = adb::screenshot()?;
        let image = RgbImage::decode(&png)?;
        let screen = classifier.classify(&image)?;
        if screen != Screen::Unknown || attempt + 1 == UNKNOWN_RETRIES {
            return Ok((screen, image));
        }
        sleep(UNKNOWN_PAUSE);
    }
    let image = RgbImage::decode(&adb::screenshot()?)?;
    Ok((Screen::Unknown, image))
}

fn use_battle_skills(
    ctx: &mut Context,
    screen: Screen,
    step: u32,
) -> std::result::Result<(), BotError> {
    if screen != Screen::Battle {
        return Ok(());
    }
    if ctx.in_battle {
        ctx.battle_checks += 1;
        if ctx.battle_checks >= ZOMBIE_DELAY_CHECKS && !ctx.zombies_used {
            adb::tap(SKILL_ZOMBIE)?;
            sleep(TAP_PAUSE);
            ctx.zombies_used = true;
            info!(step, "used zombies skill");
        }
    } else {
        for point in [SKILL_LEFT, SKILL_RIGHT] {
            adb::tap(point)?;
            sleep(TAP_PAUSE);
        }
        ctx.battle_checks = 0;
        ctx.zombies_used = false;
        info!(step, "used start skills");
    }
    Ok(())
}

pub fn run(
    classifier: &Classifier,
    max_steps: u32,
    event: bool,
) -> std::result::Result<(), BotError> {
    let mut ctx = Context {
        event: if event {
            EventState::Outside
        } else {
            EventState::Normal
        },
        ..Context::default()
    };
    let get_button = RgbImage::decode(include_bytes!("../templates/shop_get.png"))?;
    let mut step = 0u32;
    loop {
        if max_steps > 0 && step >= max_steps {
            return Ok(());
        }
        step += 1;

        let (screen, image) = observe(classifier)?;
        if !matches!(ctx.event, EventState::Normal) {
            ctx.event = if in_event_world(&image) {
                EventState::Inside
            } else {
                EventState::Outside
            };
        }
        if screen == Screen::FoodTab {
            ctx.troops = count_troop_cards(&image);
            info!(step, troops = ctx.troops, "counted troop cards");
        }
        use_battle_skills(&mut ctx, screen, step)?;
        let Some(mut point) = next_action(&mut ctx, screen) else {
            warn!(step, screen = screen.as_str(), "unknown screen, stopping");
            return Ok(());
        };
        if screen == Screen::Battle
            && let Some(card) = rightmost_troop_card(&image)
        {
            point = card;
        }
        if screen == Screen::Shop
            && let Some(found) = template::locate(&image, &get_button, None, 0.98)?
        {
            point = Point {
                x: found.x + 70,
                y: found.y + 37,
            };
        }

        let holds_food = screen == Screen::FoodTab && ctx.upgrade_phase == UpgradePhase::Food;
        let taps = if screen == Screen::Battle {
            BATTLE_TAPS_PER_CHECK
        } else {
            1
        };
        let taps_hero = screen == Screen::Battle;
        if holds_food {
            adb::hold(point, UPGRADE_HOLD)?;
        } else {
            for _ in 0..taps {
                adb::tap(point)?;
                sleep(TAP_PAUSE);
            }
            if taps_hero {
                adb::tap(HERO_SPAWN)?;
                sleep(TAP_PAUSE);
            }
        }
        info!(
            step,
            screen = screen.as_str(),
            x = point.x,
            y = point.y,
            taps,
            hold = holds_food,
            hero = taps_hero,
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
    fn plays_stage_levels_then_upgrades_and_cycles() {
        let mut ctx = Context {
            troops: 3,
            ..Context::default()
        };
        for expected_stage in 1..=STAGES {
            assert_eq!(ctx.stage, expected_stage);
            for level in 1..=expected_stage {
                assert_eq!(next_action(&mut ctx, Screen::Home), Some(HOME_START));
                assert_eq!(
                    next_action(&mut ctx, Screen::Battle),
                    Some(troop_point(ctx.troops))
                );
                let action = next_action(&mut ctx, Screen::Home);
                if level < expected_stage {
                    assert_eq!(action, Some(HOME_START));
                } else {
                    assert_eq!(action, Some(FOOD_TAB));
                }
            }
            ctx.upgrade_phase = UpgradePhase::Food;
            assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(UPGRADE_BUY));
            assert_eq!(
                next_action(&mut ctx, Screen::OfferBolts),
                Some(OFFER_BOLTS_CLOSE)
            );
            assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(HOME_TAB));
            assert_eq!(ctx.battles_done, 0);
            assert_eq!(ctx.stage, next_stage(expected_stage));
        }
        assert_eq!(ctx.stage, 1);
    }

    #[test]
    fn spams_food_upgrade_until_buy_coins_popup() {
        let mut ctx = Context {
            troops: 3,
            upgrade_phase: UpgradePhase::Food,
            ..Context::default()
        };
        for _ in 0..20 {
            assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(UPGRADE_BUY));
        }
        assert_eq!(next_action(&mut ctx, Screen::Offer), Some(OFFER_CLOSE));
        assert_eq!(ctx.upgrade_phase, UpgradePhase::Done);
        assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(HOME_TAB));
    }

    #[test]
    fn skips_troop_buy_after_offer_then_tries_food() {
        let mut ctx = Context {
            troops: 1,
            ..Context::default()
        };
        assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(TROOP_BUY_MID));
        assert_eq!(next_action(&mut ctx, Screen::Offer), Some(OFFER_CLOSE));
        assert_eq!(ctx.upgrade_phase, UpgradePhase::Food);
        assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(UPGRADE_BUY));
        assert_eq!(
            next_action(&mut ctx, Screen::OfferBolts),
            Some(OFFER_BOLTS_CLOSE)
        );
        assert_eq!(ctx.upgrade_phase, UpgradePhase::Done);
        assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(HOME_TAB));
    }

    #[test]
    fn tries_third_troop_after_stats_from_unlocked_second() {
        let mut ctx = Context::default();
        assert_eq!(next_action(&mut ctx, Screen::FoodTab), Some(TROOP_BUY_MID));
        assert_eq!(next_action(&mut ctx, Screen::Stats), Some(STATS_CLOSE));
        assert_eq!(ctx.upgrade_phase, UpgradePhase::TroopRight);
        assert_eq!(
            next_action(&mut ctx, Screen::FoodTab),
            Some(TROOP_BUY_RIGHT)
        );
        assert_eq!(next_action(&mut ctx, Screen::Stats), Some(STATS_CLOSE));
        assert_eq!(ctx.upgrade_phase, UpgradePhase::Food);
    }

    #[test]
    fn enters_event_world_when_red_marker_is_absent() {
        let mut ctx = Context {
            event: EventState::Outside,
            troops: 1,
            ..Context::default()
        };
        assert_eq!(next_action(&mut ctx, Screen::Home), Some(SHOP_TAB));
        assert_eq!(next_action(&mut ctx, Screen::Shop), Some(SPACE_CHEST_GET));
        assert_eq!(
            next_action(&mut ctx, Screen::ChestPopup),
            Some(CHEST_BLUE_GET)
        );
        assert_eq!(
            next_action(&mut ctx, Screen::EventIntro),
            Some(EVENT_INTRO_ENTER)
        );
        ctx.event = EventState::Inside;
        assert_eq!(next_action(&mut ctx, Screen::Home), Some(HOME_START));
        assert_eq!(next_action(&mut ctx, Screen::Battle), Some(troop_point(1)));
        assert_eq!(next_action(&mut ctx, Screen::Notice), Some(NOTICE_CLOSE));
    }

    #[test]
    fn finds_rightmost_troop_card_in_battle() {
        let one = RgbImage::decode(include_bytes!("../fixtures/battle_main_one.png")).unwrap();
        let two = RgbImage::decode(include_bytes!("../fixtures/battle_two_cards.png")).unwrap();
        let old_three = RgbImage::decode(include_bytes!("../fixtures/battle_start.png")).unwrap();
        let event = RgbImage::decode(include_bytes!("../fixtures/event_battle.png")).unwrap();
        let one_card = rightmost_troop_card(&one).unwrap();
        let two_cards = rightmost_troop_card(&two).unwrap();
        let old_card = rightmost_troop_card(&old_three).unwrap();
        let event_card = rightmost_troop_card(&event).unwrap();
        assert!(one_card.x > 600 && one_card.x < 760);
        assert!(two_cards.x > 700 && two_cards.x < 850);
        assert!(old_card.x > 800 && old_card.x < 950);
        assert!(event_card.x > 600 && event_card.x < 760);
        for card in [one_card, two_cards, old_card, event_card] {
            assert_eq!(card.y, 2135);
        }
    }

    #[test]
    fn counts_troop_cards_per_world() {
        let old = RgbImage::decode(include_bytes!("../fixtures/food_tab.png")).unwrap();
        let event = RgbImage::decode(include_bytes!("../fixtures/food_tab_event.png")).unwrap();
        let main_one =
            RgbImage::decode(include_bytes!("../fixtures/food_tab_main_one.png")).unwrap();
        let main_new =
            RgbImage::decode(include_bytes!("../fixtures/food_tab_main_new.png")).unwrap();
        assert_eq!(count_troop_cards(&old), 3);
        assert_eq!(count_troop_cards(&event), 1);
        assert_eq!(count_troop_cards(&main_one), 1);
        assert_eq!(count_troop_cards(&main_new), 1);
    }

    #[test]
    fn detects_event_world_red_marker() {
        let event_home = RgbImage::decode(include_bytes!("../fixtures/event_home.png")).unwrap();
        let event_up = RgbImage::decode(include_bytes!("../fixtures/food_tab_event.png")).unwrap();
        let home = RgbImage::decode(include_bytes!("../fixtures/home.png")).unwrap();
        let old_up = RgbImage::decode(include_bytes!("../fixtures/food_tab.png")).unwrap();
        assert!(in_event_world(&event_home));
        assert!(in_event_world(&event_up));
        assert!(!in_event_world(&home));
        assert!(!in_event_world(&old_up));
    }

    #[test]
    fn checks_tab_two_for_evolution_after_victory() {
        let mut ctx = Context {
            troops: 1,
            ..Context::default()
        };
        assert_eq!(
            next_action(&mut ctx, Screen::Victory),
            Some(END_OF_BATTLE_CONTINUE)
        );
        assert!(ctx.check_evolution);
        assert_eq!(next_action(&mut ctx, Screen::Home), Some(FOOD_TAB));
        assert_eq!(
            next_action(&mut ctx, Screen::Evolution),
            Some(EVOLUTION_CONFIRM)
        );
        assert!(!ctx.check_evolution);
    }

    #[test]
    fn unknown_screen_stops_the_loop() {
        let mut ctx = Context::default();
        assert_eq!(next_action(&mut ctx, Screen::Unknown), None);
    }
}
