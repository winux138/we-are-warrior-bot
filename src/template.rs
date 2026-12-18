use crate::image::{ImageError, Rect, RgbImage};
use image::GrayImage;
use imageproc::template_matching::{MatchTemplateMethod, find_extremes, match_template};
use thiserror::Error;

const COARSE_SCALE: u32 = 4;
const COARSE_MIN_SIDE: u32 = 16;

#[derive(Debug, Error)]
pub enum MatchError {
    #[error("search region is outside the screen")]
    RegionOutOfBounds,
    #[error("template is larger than the search region")]
    TemplateTooLarge,
    #[error("image error: {0}")]
    Image(#[from] ImageError),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Found {
    pub x: u32,
    pub y: u32,
    pub score: f32,
}

fn to_gray(image: &RgbImage) -> GrayImage {
    let pixels = image
        .pixels()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| {
            let luma =
                (299 * u32::from(p[0]) + 587 * u32::from(p[1]) + 114 * u32::from(p[2])) / 1000;
            u8::try_from(luma).expect("luma value fits in u8")
        })
        .collect();
    GrayImage::from_raw(image.width(), image.height(), pixels)
        .expect("pixel count matches image dimensions")
}

fn best_match(image: &GrayImage, template: &GrayImage) -> Option<Found> {
    if template.width() > image.width() || template.height() > image.height() {
        return None;
    }
    let scores = match_template(
        image,
        template,
        MatchTemplateMethod::CrossCorrelationNormalized,
    );
    let extremes = find_extremes(&scores);
    if extremes.max_value.is_finite() {
        Some(Found {
            x: extremes.max_value_location.0,
            y: extremes.max_value_location.1,
            score: extremes.max_value,
        })
    } else {
        None
    }
}

fn locate_in_region(
    screen_region: &RgbImage,
    template: &RgbImage,
    template_gray: &GrayImage,
    region: Rect,
) -> Option<Found> {
    let min_side = template.width().min(template.height());
    let scale = if min_side >= COARSE_MIN_SIDE {
        COARSE_SCALE
    } else {
        1
    };
    if scale == 1 {
        let found = best_match(&to_gray(screen_region), template_gray)?;
        return Some(Found {
            x: region.x + found.x,
            y: region.y + found.y,
            score: found.score,
        });
    }

    let screen_small = screen_region.downscale(scale).ok()?;
    let template_small = template.downscale(scale).ok()?;
    let coarse = best_match(&to_gray(&screen_small), &to_gray(&template_small))?;

    let tw = template.width();
    let th = template.height();
    let extra = scale * 2;
    let expected_x = region.x + coarse.x * scale;
    let expected_y = region.y + coarse.y * scale;
    let max_x = region.x + region.width - tw;
    let max_y = region.y + region.height - th;
    let win_x = expected_x.saturating_sub(extra).clamp(region.x, max_x);
    let win_y = expected_y.saturating_sub(extra).clamp(region.y, max_y);
    let right = (expected_x + tw + extra)
        .min(region.x + region.width)
        .max(win_x + tw);
    let bottom = (expected_y + th + extra)
        .min(region.y + region.height)
        .max(win_y + th);
    let window = screen_region
        .crop(Rect {
            x: win_x - region.x,
            y: win_y - region.y,
            width: right - win_x,
            height: bottom - win_y,
        })
        .ok()?;
    let refined = best_match(&to_gray(&window), template_gray)?;
    Some(Found {
        x: win_x + refined.x,
        y: win_y + refined.y,
        score: refined.score,
    })
}

pub fn locate(
    screen: &RgbImage,
    template: &RgbImage,
    region: Option<Rect>,
    threshold: f32,
) -> std::result::Result<Option<Found>, MatchError> {
    let region = region.unwrap_or_else(|| Rect {
        x: 0,
        y: 0,
        width: screen.width(),
        height: screen.height(),
    });
    let x_end = region
        .x
        .checked_add(region.width)
        .filter(|&end| end <= screen.width())
        .ok_or(MatchError::RegionOutOfBounds)?;
    let y_end = region
        .y
        .checked_add(region.height)
        .filter(|&end| end <= screen.height())
        .ok_or(MatchError::RegionOutOfBounds)?;
    let _ = (x_end, y_end);
    if template.width() > region.width || template.height() > region.height {
        return Err(MatchError::TemplateTooLarge);
    }

    let screen_region = screen.crop(region)?;
    let template_gray = to_gray(template);
    let found = locate_in_region(&screen_region, template, &template_gray, region);
    Ok(found.filter(|found| found.score >= threshold))
}

#[cfg(test)]
// Source-local tests: matching helpers are private.
mod tests {
    use super::*;

    fn gradient_image() -> RgbImage {
        let mut pixels = Vec::new();
        for y in 0..12u8 {
            for x in 0..12u8 {
                let value = if (4..9).contains(&x) && (4..9).contains(&y) {
                    40 + (x - 4) * 20 + (y - 4) * 10
                } else {
                    20
                };
                pixels.extend([value, value, value]);
            }
        }
        RgbImage::new(12, 12, pixels).unwrap()
    }

    #[test]
    fn finds_template_under_brightness_shift() {
        let screen = gradient_image();
        let template = screen
            .crop(Rect {
                x: 4,
                y: 4,
                width: 5,
                height: 5,
            })
            .unwrap();
        let found = locate(&screen, &template, None, 0.99).unwrap().unwrap();
        assert_eq!((found.x, found.y), (4, 4));
        assert!(found.score > 0.99);

        let shifted = RgbImage::new(
            12,
            12,
            screen
                .pixels()
                .iter()
                .map(|&pixel| pixel.saturating_add(25))
                .collect(),
        )
        .unwrap();
        let found = locate(&shifted, &template, None, 0.95).unwrap().unwrap();
        assert_eq!((found.x, found.y), (4, 4));
    }

    #[test]
    fn rejects_bad_region_and_oversized_template() {
        let screen = gradient_image();
        let template = RgbImage::new(13, 13, vec![0; 13 * 13 * 3]).unwrap();
        assert!(matches!(
            locate(&screen, &template, None, 0.9),
            Err(MatchError::TemplateTooLarge)
        ));
        let region = Rect {
            x: 10,
            y: 0,
            width: 5,
            height: 5,
        };
        let template = screen
            .crop(Rect {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            })
            .unwrap();
        assert!(matches!(
            locate(&screen, &template, Some(region), 0.9),
            Err(MatchError::RegionOutOfBounds)
        ));
    }
}
