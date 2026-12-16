//! Smaller versions of pages for slow connections.
use axum::body::Bytes;
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, GenericImageView};
use serde::Deserialize;

#[derive(Deserialize, Default, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    #[default]
    Original,
    Medium,
    Low,
}

impl Quality {
    /// Widest allowed page and JPEG quality.
    fn limits(self) -> Option<(u32, u8)> {
        match self {
            Quality::Original => None,
            Quality::Medium => Some((1080, 75)),
            Quality::Low => Some((540, 60)),
        }
    }
}

/// A smaller JPEG of the page, or None when the original should be sent.
pub fn shrink(original: &Bytes, quality: Quality) -> Option<Vec<u8>> {
    let (max_width, jpeg_quality) = quality.limits()?;
    // Animated pages would lose their animation.
    if image::guess_format(original).ok()? == image::ImageFormat::Gif {
        return None;
    }
    let page = image::load_from_memory(original).ok()?;
    let (width, height) = page.dimensions();
    let page = if width > max_width {
        let scaled = (u64::from(height) * u64::from(max_width)).div_ceil(u64::from(width)) as u32;
        page.resize_exact(max_width, scaled, FilterType::Triangle)
    } else {
        page
    };
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, jpeg_quality).encode_image(&page.to_rgb8()).ok()?;
    (out.len() < original.len()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, RgbImage};

    fn noisy(width: u32, height: u32, format: ImageFormat) -> Bytes {
        let pixels = RgbImage::from_fn(width, height, |x, y| image::Rgb([(x * 7 ^ y * 13) as u8, (x * y) as u8, (x + y * 3) as u8]));
        let mut out = std::io::Cursor::new(Vec::new());
        DynamicImage::from(pixels).write_to(&mut out, format).unwrap();
        out.into_inner().into()
    }

    #[test]
    fn low_is_narrower_and_keeps_the_shape() {
        let small = shrink(&noisy(1200, 2400, ImageFormat::Png), Quality::Low).unwrap();
        let size = imagesize::blob_size(&small).unwrap();
        assert_eq!((size.width, size.height), (540, 1080));
    }

    #[test]
    fn narrow_pages_are_compressed_but_not_resized() {
        let small = shrink(&noisy(720, 3000, ImageFormat::Png), Quality::Medium).unwrap();
        assert_eq!(imagesize::blob_size(&small).unwrap().width, 720);
    }

    #[test]
    fn the_original_is_sent_when_shrinking_is_off_useless_or_impossible() {
        assert!(shrink(&noisy(1200, 100, ImageFormat::Png), Quality::Original).is_none());
        let mut flat = std::io::Cursor::new(Vec::new());
        DynamicImage::new_rgb8(500, 500).write_to(&mut flat, ImageFormat::Png).unwrap();
        assert!(shrink(&flat.into_inner().into(), Quality::Medium).is_none());
        assert!(shrink(&Bytes::from_static(b"junk"), Quality::Low).is_none());
    }
}
