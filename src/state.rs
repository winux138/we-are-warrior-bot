use crate::image::{ImageError, Rect, RgbImage};
use crate::template::{self, MatchError};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Battle,
    Result,
    Summary,
    FoodTab,
    Offer,
    OfferBolts,
    OfferCurrency,
    AdReward,
    Shop,
    ChestPopup,
    EventIntro,
    EventExit,
    Evolution,
    NewWorld,
    Stats,
    ChestReward,
    ConnectAccount,
    Notice,
    Victory,
    EndOfBattle,
    Unknown,
}

impl Screen {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Battle => "battle",
            Self::Result => "result",
            Self::Summary => "summary",
            Self::FoodTab => "food_tab",
            Self::Offer => "offer",
            Self::OfferBolts => "offer_bolts",
            Self::OfferCurrency => "offer_currency",
            Self::AdReward => "ad_reward",
            Self::Shop => "shop",
            Self::ChestPopup => "chest_popup",
            Self::EventIntro => "event_intro",
            Self::EventExit => "event_exit",
            Self::Evolution => "evolution",
            Self::NewWorld => "new_world",
            Self::Stats => "stats",
            Self::ChestReward => "chest_reward",
            Self::ConnectAccount => "connect_account",
            Self::Notice => "notice",
            Self::Victory => "victory",
            Self::EndOfBattle => "end_of_battle",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Error)]
pub enum StateError {
    #[error("image error: {0}")]
    Image(#[from] ImageError),
    #[error("match error: {0}")]
    Match(#[from] MatchError),
}

struct Anchor {
    screen: Screen,
    image: RgbImage,
    region: Rect,
    threshold: f32,
}

pub struct Classifier {
    anchors: Vec<Anchor>,
}

fn load_anchor(
    screen: Screen,
    bytes: &[u8],
    region: Rect,
    threshold: f32,
) -> std::result::Result<Anchor, StateError> {
    Ok(Anchor {
        screen,
        image: RgbImage::decode(bytes)?,
        region,
        threshold,
    })
}

const ANCHORS: &[(Screen, &[u8], Rect, f32)] = &[
    (
        Screen::Home,
        include_bytes!("../templates/home.png"),
        Rect {
            x: 380,
            y: 1540,
            width: 320,
            height: 240,
        },
        0.98,
    ),
    (
        Screen::Battle,
        include_bytes!("../templates/battle.png"),
        Rect {
            x: 350,
            y: 1960,
            width: 600,
            height: 400,
        },
        0.965,
    ),
    (
        Screen::Result,
        include_bytes!("../templates/result.png"),
        Rect {
            x: 300,
            y: 1000,
            width: 480,
            height: 300,
        },
        0.97,
    ),
    (
        Screen::Summary,
        include_bytes!("../templates/summary.png"),
        Rect {
            x: 120,
            y: 840,
            width: 260,
            height: 180,
        },
        0.97,
    ),
    (
        Screen::FoodTab,
        include_bytes!("../templates/food_tab.png"),
        Rect {
            x: 140,
            y: 1920,
            width: 480,
            height: 230,
        },
        0.97,
    ),
    (
        Screen::Offer,
        include_bytes!("../templates/offer.png"),
        Rect {
            x: 300,
            y: 650,
            width: 480,
            height: 190,
        },
        0.97,
    ),
    (
        Screen::OfferBolts,
        include_bytes!("../templates/offer_bolts.png"),
        Rect {
            x: 300,
            y: 650,
            width: 480,
            height: 190,
        },
        0.97,
    ),
    (
        Screen::OfferCurrency,
        include_bytes!("../templates/offer_currency.png"),
        Rect {
            x: 330,
            y: 740,
            width: 360,
            height: 110,
        },
        0.98,
    ),
    (
        Screen::AdReward,
        include_bytes!("../templates/ad_reward.png"),
        Rect {
            x: 340,
            y: 600,
            width: 400,
            height: 130,
        },
        0.97,
    ),
    (
        Screen::Shop,
        include_bytes!("../templates/shop.png"),
        Rect {
            x: 400,
            y: 100,
            width: 420,
            height: 160,
        },
        0.97,
    ),
    (
        Screen::ChestPopup,
        include_bytes!("../templates/chest_popup.png"),
        Rect {
            x: 300,
            y: 1050,
            width: 500,
            height: 250,
        },
        0.97,
    ),
    (
        Screen::EventIntro,
        include_bytes!("../templates/event_intro.png"),
        Rect {
            x: 380,
            y: 1630,
            width: 320,
            height: 190,
        },
        0.97,
    ),
    (
        Screen::Battle,
        include_bytes!("../templates/event_battle.png"),
        Rect {
            x: 20,
            y: 200,
            width: 320,
            height: 140,
        },
        0.90,
    ),
    (
        Screen::EventExit,
        include_bytes!("../templates/event_intro_exit.png"),
        Rect {
            x: 380,
            y: 1630,
            width: 320,
            height: 190,
        },
        0.97,
    ),
    (
        Screen::Evolution,
        include_bytes!("../templates/evolution.png"),
        Rect {
            x: 360,
            y: 110,
            width: 380,
            height: 130,
        },
        0.97,
    ),
    (
        Screen::NewWorld,
        include_bytes!("../templates/new_world_button.png"),
        Rect {
            x: 250,
            y: 1880,
            width: 620,
            height: 270,
        },
        0.97,
    ),
    (
        Screen::Stats,
        include_bytes!("../templates/stats_popup.png"),
        Rect {
            x: 400,
            y: 830,
            width: 320,
            height: 160,
        },
        0.97,
    ),
    (
        Screen::ChestReward,
        include_bytes!("../templates/chest_reward.png"),
        Rect {
            x: 100,
            y: 850,
            width: 860,
            height: 410,
        },
        0.97,
    ),
    (
        Screen::ConnectAccount,
        include_bytes!("../templates/connect_account.png"),
        Rect {
            x: 250,
            y: 720,
            width: 620,
            height: 160,
        },
        0.97,
    ),
    (
        Screen::Notice,
        include_bytes!("../templates/notice.png"),
        Rect {
            x: 400,
            y: 810,
            width: 300,
            height: 150,
        },
        0.97,
    ),
    (
        Screen::Victory,
        include_bytes!("../templates/victory.png"),
        Rect {
            x: 340,
            y: 680,
            width: 420,
            height: 180,
        },
        0.97,
    ),
    (
        Screen::EndOfBattle,
        include_bytes!("../templates/end_of_battle.png"),
        Rect {
            x: 340,
            y: 1500,
            width: 400,
            height: 300,
        },
        0.97,
    ),
    (
        Screen::Battle,
        include_bytes!("../templates/battle_title.png"),
        Rect {
            x: 400,
            y: 110,
            width: 320,
            height: 100,
        },
        0.96,
    ),
];

impl Classifier {
    pub fn load() -> std::result::Result<Self, StateError> {
        let anchors = ANCHORS
            .iter()
            .map(|&(screen, bytes, region, threshold)| {
                load_anchor(screen, bytes, region, threshold)
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(Self { anchors })
    }

    pub fn classify(&self, screen: &RgbImage) -> std::result::Result<Screen, StateError> {
        for anchor in &self.anchors {
            let found =
                template::locate(screen, &anchor.image, Some(anchor.region), anchor.threshold)?;
            if found.is_some() {
                return Ok(anchor.screen);
            }
        }
        Ok(Screen::Unknown)
    }
}

#[cfg(test)]
// Source-local tests: anchors and thresholds are private to the classifier.
mod tests {
    use super::*;

    const FIXTURES: &[(&[u8], Screen)] = &[
        (include_bytes!("../fixtures/home.png"), Screen::Home),
        (include_bytes!("../fixtures/home_after.png"), Screen::Home),
        (
            include_bytes!("../fixtures/battle_start.png"),
            Screen::Battle,
        ),
        (
            include_bytes!("../fixtures/battle_spawned.png"),
            Screen::Battle,
        ),
        (
            include_bytes!("../fixtures/after_battle_1.png"),
            Screen::Result,
        ),
        (
            include_bytes!("../fixtures/after_battle_2.png"),
            Screen::EndOfBattle,
        ),
        (
            include_bytes!("../fixtures/end_of_battle.png"),
            Screen::EndOfBattle,
        ),
        (include_bytes!("../fixtures/summary.png"), Screen::Summary),
        (include_bytes!("../fixtures/food_tab.png"), Screen::FoodTab),
        (
            include_bytes!("../fixtures/food_tab_event.png"),
            Screen::FoodTab,
        ),
        (include_bytes!("../fixtures/coin_offer.png"), Screen::Offer),
        (
            include_bytes!("../fixtures/coin_offer_variant.png"),
            Screen::Offer,
        ),
        (
            include_bytes!("../fixtures/offer_bolts.png"),
            Screen::OfferBolts,
        ),
        (include_bytes!("../fixtures/victory.png"), Screen::Victory),
        (
            include_bytes!("../fixtures/ad_reward.png"),
            Screen::AdReward,
        ),
        (include_bytes!("../fixtures/shop.png"), Screen::Shop),
        (
            include_bytes!("../fixtures/chest_popup.png"),
            Screen::ChestPopup,
        ),
        (
            include_bytes!("../fixtures/chest_popup_variant.png"),
            Screen::ChestPopup,
        ),
        (
            include_bytes!("../fixtures/chest_reward.png"),
            Screen::ChestReward,
        ),
        (
            include_bytes!("../fixtures/event_intro.png"),
            Screen::EventIntro,
        ),
        (
            include_bytes!("../fixtures/event_intro_exit.png"),
            Screen::EventExit,
        ),
        (
            include_bytes!("../fixtures/event_battle.png"),
            Screen::Battle,
        ),
        (
            include_bytes!("../fixtures/event_battle_mid.png"),
            Screen::Battle,
        ),
        (include_bytes!("../fixtures/notice.png"), Screen::Notice),
        (
            include_bytes!("../fixtures/world_preview.png"),
            Screen::Evolution,
        ),
        (
            include_bytes!("../fixtures/new_world.png"),
            Screen::NewWorld,
        ),
        (include_bytes!("../fixtures/stats_popup.png"), Screen::Stats),
        (
            include_bytes!("../fixtures/stage_progress.png"),
            Screen::Battle,
        ),
        (
            include_bytes!("../fixtures/new_world_main.png"),
            Screen::NewWorld,
        ),
        (
            include_bytes!("../fixtures/stage_progress_variant.png"),
            Screen::Battle,
        ),
        (
            include_bytes!("../fixtures/connect_account.png"),
            Screen::ConnectAccount,
        ),
        (include_bytes!("../fixtures/stats_new.png"), Screen::Stats),
        (
            include_bytes!("../fixtures/offer_orbs.png"),
            Screen::OfferCurrency,
        ),
        (
            include_bytes!("../fixtures/offer_candy.png"),
            Screen::OfferCurrency,
        ),
        (
            include_bytes!("../fixtures/ad_reward_new.png"),
            Screen::AdReward,
        ),
    ];

    #[test]
    fn classifies_every_fixture() {
        let classifier = Classifier::load().unwrap();
        for &(bytes, expected) in FIXTURES {
            let image = RgbImage::decode(bytes).unwrap();
            assert_eq!(classifier.classify(&image).unwrap(), expected);
        }
    }
}
