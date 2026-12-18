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

impl Classifier {
    pub fn load() -> std::result::Result<Self, StateError> {
        Ok(Self {
            anchors: vec![
                load_anchor(
                    Screen::Home,
                    include_bytes!("../templates/home.png"),
                    Rect {
                        x: 380,
                        y: 1540,
                        width: 320,
                        height: 240,
                    },
                    0.98,
                )?,
                load_anchor(
                    Screen::Battle,
                    include_bytes!("../templates/battle.png"),
                    Rect {
                        x: 350,
                        y: 1960,
                        width: 600,
                        height: 400,
                    },
                    0.97,
                )?,
                load_anchor(
                    Screen::Result,
                    include_bytes!("../templates/result.png"),
                    Rect {
                        x: 300,
                        y: 1000,
                        width: 480,
                        height: 300,
                    },
                    0.97,
                )?,
                load_anchor(
                    Screen::Summary,
                    include_bytes!("../templates/summary.png"),
                    Rect {
                        x: 120,
                        y: 840,
                        width: 260,
                        height: 180,
                    },
                    0.97,
                )?,
                load_anchor(
                    Screen::FoodTab,
                    include_bytes!("../templates/food_tab.png"),
                    Rect {
                        x: 140,
                        y: 1920,
                        width: 480,
                        height: 230,
                    },
                    0.97,
                )?,
                load_anchor(
                    Screen::Offer,
                    include_bytes!("../templates/offer.png"),
                    Rect {
                        x: 300,
                        y: 650,
                        width: 480,
                        height: 190,
                    },
                    0.97,
                )?,
                load_anchor(
                    Screen::Victory,
                    include_bytes!("../templates/victory.png"),
                    Rect {
                        x: 340,
                        y: 680,
                        width: 420,
                        height: 180,
                    },
                    0.97,
                )?,
                load_anchor(
                    Screen::EndOfBattle,
                    include_bytes!("../templates/end_of_battle.png"),
                    Rect {
                        x: 340,
                        y: 1500,
                        width: 400,
                        height: 300,
                    },
                    0.97,
                )?,
            ],
        })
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

    fn classify(bytes: &[u8]) -> Screen {
        let screen = RgbImage::decode(bytes).unwrap();
        Classifier::load().unwrap().classify(&screen).unwrap()
    }

    #[test]
    fn classifies_every_fixture() {
        assert_eq!(
            classify(include_bytes!("../fixtures/home.png")),
            Screen::Home
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/home_after.png")),
            Screen::Home
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/battle_start.png")),
            Screen::Battle
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/battle_spawned.png")),
            Screen::Battle
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/after_battle_1.png")),
            Screen::Result
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/after_battle_2.png")),
            Screen::EndOfBattle
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/end_of_battle.png")),
            Screen::EndOfBattle
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/summary.png")),
            Screen::Summary
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/food_tab.png")),
            Screen::FoodTab
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/coin_offer.png")),
            Screen::Offer
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/coin_offer_variant.png")),
            Screen::Offer
        );
        assert_eq!(
            classify(include_bytes!("../fixtures/victory.png")),
            Screen::Victory
        );
    }
}
