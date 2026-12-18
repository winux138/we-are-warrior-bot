use crate::image::{Rect, RgbImage};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MatchError {
    #[error("search region is outside the screen")]
    RegionOutOfBounds,
    #[error("template is larger than the search region")]
    TemplateTooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub x: u32,
    pub y: u32,
}

struct GrayImage {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl GrayImage {
    fn from_rgb(image: &RgbImage) -> Self {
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
        Self {
            width: image.width() as usize,
            height: image.height() as usize,
            pixels,
        }
    }
}

fn max_sum(tolerance: u8, template: &GrayImage) -> u64 {
    u64::from(tolerance) * (template.width * template.height) as u64
}

fn matches_at(
    screen: &GrayImage,
    template: &GrayImage,
    x: usize,
    y: usize,
    step: usize,
    limit: u64,
) -> bool {
    let mut sum = 0u64;
    let mut ty = 0;
    while ty < template.height {
        let screen_row = (y + ty) * screen.width + x;
        let template_row = ty * template.width;
        let mut tx = 0;
        while tx < template.width {
            let diff = u32::abs_diff(
                u32::from(screen.pixels[screen_row + tx]),
                u32::from(template.pixels[template_row + tx]),
            );
            sum += u64::from(diff);
            if sum > limit {
                return false;
            }
            tx += step;
        }
        ty += step;
    }
    true
}

const fn sample_count(template: &GrayImage, step: usize) -> u64 {
    let cols = template.width.div_ceil(step);
    let rows = template.height.div_ceil(step);
    (cols * rows) as u64
}

pub fn locate(
    screen: &RgbImage,
    template: &RgbImage,
    region: Option<Rect>,
    tolerance: u8,
) -> std::result::Result<Option<Found>, MatchError> {
    let region = region.unwrap_or_else(|| Rect {
        x: 0,
        y: 0,
        width: screen.width(),
        height: screen.height(),
    });
    let screen = GrayImage::from_rgb(screen);
    let template = GrayImage::from_rgb(template);
    let x_end = region
        .x
        .checked_add(region.width)
        .filter(|&end| end as usize <= screen.width)
        .ok_or(MatchError::RegionOutOfBounds)?;
    let y_end = region
        .y
        .checked_add(region.height)
        .filter(|&end| end as usize <= screen.height)
        .ok_or(MatchError::RegionOutOfBounds)?;
    if template.width > region.width as usize || template.height > region.height as usize {
        return Err(MatchError::TemplateTooLarge);
    }

    let full_limit = max_sum(tolerance, &template);
    let step = (template.width.min(template.height) / 16).max(1);
    let coarse_limit = u64::from(tolerance) * sample_count(&template, step);
    let last_x = x_end as usize - template.width;
    let last_y = y_end as usize - template.height;
    for y in region.y as usize..=last_y {
        for x in region.x as usize..=last_x {
            let coarse = matches_at(&screen, &template, x, y, step, coarse_limit);
            if coarse && matches_at(&screen, &template, x, y, 1, full_limit) {
                return Ok(Some(Found {
                    x: u32::try_from(x).expect("x fits in the screen width"),
                    y: u32::try_from(y).expect("y fits in the screen height"),
                }));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
// Source-local tests: GrayImage and matches_at are private helpers.
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, rgb: [u8; 3]) -> RgbImage {
        RgbImage::new(width, height, rgb.repeat((width * height) as usize)).unwrap()
    }

    #[test]
    fn locates_template_and_rejects_changed_pixels() {
        let mut pixels = vec![10u8; 10 * 10 * 3];
        for y in 3usize..6 {
            for x in 4usize..7 {
                let start = (y * 10 + x) * 3;
                pixels[start..start + 3].copy_from_slice(&[250, 250, 250]);
            }
        }
        let screen = RgbImage::new(10, 10, pixels).unwrap();
        let template = screen
            .crop(Rect {
                x: 4,
                y: 3,
                width: 3,
                height: 3,
            })
            .unwrap();
        assert_eq!(
            locate(&screen, &template, None, 0).unwrap(),
            Some(Found { x: 4, y: 3 })
        );

        let wrong = solid(3, 3, [0, 0, 0]);
        assert_eq!(locate(&screen, &wrong, None, 0).unwrap(), None);
        let big = solid(11, 11, [0, 0, 0]);
        let screen = solid(10, 10, [0, 0, 0]);
        assert!(matches!(
            locate(&screen, &big, None, 0),
            Err(MatchError::TemplateTooLarge)
        ));
    }
}
