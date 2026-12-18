use png::{BitDepth, ColorType, Decoder, Encoder};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ImageError {
    #[error("png decode failed: {0}")]
    Decode(#[from] png::DecodingError),
    #[error("png encode failed: {0}")]
    Encode(#[from] png::EncodingError),
    #[error("unsupported png color type: {0:?}")]
    UnsupportedColor(ColorType),
    #[error("crop is outside the image bounds")]
    CropOutOfBounds,
    #[error("image is too large")]
    TooLarge,
    #[error("scale factor must be at least 1")]
    BadFactor,
    #[error("pixel buffer length does not match the image dimensions")]
    BadDimensions,
    #[error("images have different dimensions")]
    DimensionMismatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbImage {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> std::result::Result<Self, ImageError> {
        let expected = u64::from(width) * u64::from(height) * 3;
        if u64::try_from(pixels.len()) != Ok(expected) {
            return Err(ImageError::BadDimensions);
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn decode(data: &[u8]) -> std::result::Result<Self, ImageError> {
        let decoder = Decoder::new(std::io::Cursor::new(data));
        let mut reader = decoder.read_info()?;
        let size = reader.output_buffer_size().ok_or(ImageError::TooLarge)?;
        let mut buf = vec![0; size];
        let frame = reader.next_frame(&mut buf)?;
        let data = &buf[..frame.buffer_size()];
        let (width, height) = (frame.width, frame.height);

        let pixels = match frame.color_type {
            ColorType::Rgb => data.to_vec(),
            ColorType::Rgba => data
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2]])
                .collect(),
            ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g]).collect(),
            ColorType::GrayscaleAlpha => data
                .as_chunks::<2>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[0], p[0]])
                .collect(),
            other @ ColorType::Indexed => return Err(ImageError::UnsupportedColor(other)),
        };

        Self::new(width, height, pixels)
    }

    pub fn encode(&self) -> std::result::Result<Vec<u8>, ImageError> {
        let mut out = Vec::new();
        let mut encoder = Encoder::new(&mut out, self.width, self.height);
        encoder.set_color(ColorType::Rgb);
        encoder.set_depth(BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.pixels)?;
        drop(writer);
        Ok(out)
    }

    pub fn crop(&self, rect: Rect) -> std::result::Result<Self, ImageError> {
        let (_, y_end) = rect
            .x
            .checked_add(rect.width)
            .zip(rect.y.checked_add(rect.height))
            .filter(|&(x_end, y_end)| x_end <= self.width && y_end <= self.height)
            .ok_or(ImageError::CropOutOfBounds)?;

        let mut pixels = Vec::with_capacity((rect.width * rect.height * 3) as usize);
        for row in rect.y..y_end {
            let start = ((row * self.width + rect.x) * 3) as usize;
            let len = (rect.width * 3) as usize;
            pixels.extend_from_slice(&self.pixels[start..start + len]);
        }
        Self::new(rect.width, rect.height, pixels)
    }

    pub fn changed_bounds(
        &self,
        other: &Self,
        threshold: u8,
    ) -> std::result::Result<Option<Rect>, ImageError> {
        if self.width != other.width || self.height != other.height {
            return Err(ImageError::DimensionMismatch);
        }
        let mut bounds: Option<Rect> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                let start = ((y * self.width + x) * 3) as usize;
                let changed = self.pixels[start..start + 3]
                    .iter()
                    .zip(&other.pixels[start..start + 3])
                    .any(|(&a, &b)| a.abs_diff(b) > threshold);
                if changed {
                    bounds = Some(bounds.map_or(
                        Rect {
                            x,
                            y,
                            width: 1,
                            height: 1,
                        },
                        |b| {
                            let left = b.x.min(x);
                            let top = b.y.min(y);
                            let x_end = (b.x + b.width).max(x + 1);
                            let y_end = (b.y + b.height).max(y + 1);
                            Rect {
                                x: left,
                                y: top,
                                width: x_end - left,
                                height: y_end - top,
                            }
                        },
                    ));
                }
            }
        }
        Ok(bounds)
    }

    pub fn downscale(&self, factor: u32) -> std::result::Result<Self, ImageError> {
        if factor == 0 {
            return Err(ImageError::BadFactor);
        }
        let width = self.width / factor;
        let height = self.height / factor;
        let area = factor * factor;
        let mut pixels = Vec::with_capacity((width * height * 3) as usize);
        for y in 0..height {
            for x in 0..width {
                let mut sums = [0u32; 3];
                for dy in 0..factor {
                    for dx in 0..factor {
                        let start =
                            (((y * factor + dy) * self.width + x * factor + dx) * 3) as usize;
                        for (sum, channel) in sums.iter_mut().zip(&self.pixels[start..start + 3]) {
                            *sum += u32::from(*channel);
                        }
                    }
                }
                pixels.extend(sums.map(|sum| {
                    u8::try_from(sum / area).expect("average channel value fits in u8")
                }));
            }
        }
        Self::new(width, height, pixels)
    }
}

#[cfg(test)]
// Source-local tests: RgbImage keeps its pixel buffer private.
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_crop() {
        let image = RgbImage::new(2, 2, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]).unwrap();
        let decoded = RgbImage::decode(&image.encode().unwrap()).unwrap();
        assert_eq!(decoded, image);

        let cropped = image
            .crop(Rect {
                x: 1,
                y: 1,
                width: 1,
                height: 1,
            })
            .unwrap();
        assert_eq!(cropped.pixels, vec![10, 11, 12]);

        let outside = image.crop(Rect {
            x: 2,
            y: 0,
            width: 1,
            height: 1,
        });
        assert!(matches!(outside, Err(ImageError::CropOutOfBounds)));

        assert!(RgbImage::new(1, 1, vec![0; 3]).is_ok());
        assert!(matches!(
            RgbImage::new(2, 2, vec![0; 3]),
            Err(ImageError::BadDimensions)
        ));

        let other = RgbImage::new(2, 2, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 99]).unwrap();
        let bounds = image.changed_bounds(&other, 0).unwrap().unwrap();
        assert_eq!(
            bounds,
            Rect {
                x: 1,
                y: 1,
                width: 1,
                height: 1,
            }
        );
        let same = image.changed_bounds(&image, 0).unwrap();
        assert_eq!(same, None);

        let small = image.downscale(2).unwrap();
        assert_eq!(small.width, 1);
        assert_eq!(small.height, 1);
        assert_eq!(small.pixels, vec![5, 6, 7]);
    }
}
