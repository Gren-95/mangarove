//! Smaller versions of pages for slow connections, grey pages for e-ink screens, and pages
//! without their empty borders.
use axum::body::Bytes;
use image::codecs::jpeg::JpegEncoder;
use serde::Deserialize;

#[derive(Deserialize, Default, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    #[default]
    Original,
    Medium,
    Low,
    /// Grey and as wide as the screen, for e-ink.
    Grey,
}

/// Screen widths a grey page is made for, in pixels. Outside them the nearest is used.
pub const SCREEN_WIDTHS: std::ops::RangeInclusive<u32> = 240..=2400;
/// The width of a grey page when the device did not say how wide its screen is.
pub const SCREEN_WIDTH: u32 = 1080;

impl Quality {
    /// Widest allowed page and JPEG quality. `screen`: the width of the device's screen.
    fn limits(self, screen: Option<u32>) -> Option<(u32, u8)> {
        match self {
            Quality::Original => None,
            Quality::Medium => Some((1080, 75)),
            Quality::Low => Some((540, 60)),
            Quality::Grey => Some((screen.unwrap_or(SCREEN_WIDTH).clamp(*SCREEN_WIDTHS.start(), *SCREEN_WIDTHS.end()), 75)),
        }
    }
}

/// The page as it should be sent: smaller for the quality, and without its empty borders when
/// `trim` is set. `screen` is the width of the device's screen, for grey pages. None when the
/// original is as good.
pub fn prepare(original: &Bytes, quality: Quality, trim: bool, screen: Option<u32>) -> Option<Vec<u8>> {
    let limits = quality.limits(screen);
    if limits.is_none() && !trim {
        return None;
    }
    // Animated pages would lose their animation.
    if image::guess_format(original).ok()? == image::ImageFormat::Gif {
        return None;
    }
    let mut page = crate::decode::open(original).ok()?;
    let mut trimmed = false;
    if trim {
        if let Some((x, y, width, height)) = borders(&page) {
            page = image::imageops::crop_imm(&page, x, y, width, height).to_image();
            trimmed = true;
        }
    }
    // Trimmed at the original quality: a JPEG that looks the same.
    let (max_width, jpeg_quality) = match limits {
        Some(limits) => limits,
        None if trimmed => (u32::MAX, 90),
        None => return None,
    };
    let (width, height) = page.dimensions();
    let page = if width > max_width {
        let scaled = (u64::from(height) * u64::from(max_width)).div_ceil(u64::from(width)) as u32;
        crate::decode::resize(&page, max_width, scaled).ok()?
    } else {
        page
    };
    let mut out = Vec::new();
    if quality == Quality::Grey {
        // One channel instead of three: e-ink shows no colour, and the file is smaller. Always
        // sent, even when larger than a small original, so every page looks the same.
        JpegEncoder::new_with_quality(&mut out, jpeg_quality).encode_image(&image::imageops::grayscale(&page)).ok()?;
        return Some(out);
    }
    JpegEncoder::new_with_quality(&mut out, jpeg_quality).encode_image(&page).ok()?;
    (trimmed || out.len() < original.len()).then_some(out)
}

/// How far a colour may be from the border's and still count as empty, per channel.
const PLAIN: u8 = 28;
/// Share of pixels in an empty row or column that may differ: specks and JPEG noise.
const SPECKS: usize = 200;
/// Kept around the content, in pixels.
const MARGIN: u32 = 6;

/// The part of the page inside its empty borders: x, y, width and height. Borders are rows and
/// columns of one plain colour, the colour of the corner. Tall pages of long strips only lose
/// their sides: space above and below belongs to the story there. None when there is nothing
/// worth cutting, or nothing but border.
pub fn borders(page: &image::RgbImage) -> Option<(u32, u32, u32, u32)> {
    let (width, height) = page.dimensions();
    if width < 32 || height < 32 {
        return None;
    }
    let border = *page.get_pixel(0, 0);
    let is_plain = |p: &image::Rgb<u8>| p.0.iter().zip(border.0).all(|(a, b)| a.abs_diff(b) <= PLAIN);
    let column = |x: u32| (0..height).filter(|&y| !is_plain(page.get_pixel(x, y))).count() <= height as usize / SPECKS;
    let row = |y: u32| (0..width).filter(|&x| !is_plain(page.get_pixel(x, y))).count() <= width as usize / SPECKS;
    let left = (0..width).find(|&x| !column(x))?;
    let right = (left..width).rev().find(|&x| !column(x))?;
    let (top, bottom) = if height > 2 * width {
        (0, height - 1)
    } else {
        let top = (0..height).find(|&y| !row(y))?;
        (top, (top..height).rev().find(|&y| !row(y))?)
    };
    let x = left.saturating_sub(MARGIN);
    let y = top.saturating_sub(MARGIN);
    let (cut_width, cut_height) = ((right + MARGIN + 1).min(width) - x, (bottom + MARGIN + 1).min(height) - y);
    // Less than 3% off both ways is not worth a new picture.
    let worth = |cut: u32, whole: u32| (whole - cut) * 100 >= whole * 3;
    (worth(cut_width, width) || worth(cut_height, height)).then_some((x, y, cut_width, cut_height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, RgbImage};

    fn shrink(original: &Bytes, quality: Quality) -> Option<Vec<u8>> {
        prepare(original, quality, false, None)
    }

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

    /// A white page with a dark box drawn from `from` to `to`, and a speck of noise in the border.
    fn framed(width: u32, height: u32, from: (u32, u32), to: (u32, u32)) -> RgbImage {
        let mut page = RgbImage::from_pixel(width, height, image::Rgb([250, 250, 250]));
        for y in from.1..to.1 {
            for x in from.0..to.0 {
                page.put_pixel(x, y, image::Rgb([20, 20, 20]));
            }
        }
        page.put_pixel(3, height / 2, image::Rgb([0, 0, 0]));
        page
    }

    #[test]
    fn empty_borders_are_cut_with_a_small_margin() {
        assert_eq!(borders(&framed(800, 1200, (100, 50), (700, 1150))), Some((94, 44, 612, 1112)));
        // A long strip keeps the space above and below.
        assert_eq!(borders(&framed(700, 5000, (60, 1000), (640, 2000))), Some((54, 0, 592, 5000)));
    }

    #[test]
    fn pages_without_borders_or_with_nothing_else_are_left_alone() {
        assert_eq!(borders(&framed(800, 1200, (4, 4), (796, 1196))), None);
        assert_eq!(borders(&RgbImage::from_pixel(800, 1200, image::Rgb([0, 0, 0]))), None);
        assert_eq!(borders(&noisy_image(400, 600)), None);
    }

    fn noisy_image(width: u32, height: u32) -> RgbImage {
        RgbImage::from_fn(width, height, |x, y| image::Rgb([(x * 7 ^ y * 13) as u8, (x * y) as u8, (x + y * 3) as u8]))
    }

    #[test]
    fn a_trimmed_page_is_sent_even_at_the_original_quality() {
        let mut out = std::io::Cursor::new(Vec::new());
        DynamicImage::from(framed(800, 1200, (100, 50), (700, 1150))).write_to(&mut out, ImageFormat::Png).unwrap();
        let page: Bytes = out.into_inner().into();
        let trimmed = prepare(&page, Quality::Original, true, None).unwrap();
        let size = imagesize::blob_size(&trimmed).unwrap();
        assert_eq!((size.width, size.height), (612, 1112));
        assert!(prepare(&page, Quality::Original, false, None).is_none());
    }

    fn grey(bytes: &[u8]) -> image::DynamicImage {
        image::load_from_memory_with_format(bytes, ImageFormat::Jpeg).unwrap()
    }

    #[test]
    fn grey_pages_are_as_wide_as_the_screen_and_have_one_channel() {
        let page = noisy(1600, 2400, ImageFormat::Png);
        let small = prepare(&page, Quality::Grey, false, Some(758)).unwrap();
        let picture = grey(&small);
        assert_eq!((picture.width(), picture.height()), (758, 1137));
        assert_eq!(picture.color(), image::ColorType::L8);
        assert!(small.len() < page.len());
    }

    #[test]
    fn grey_pages_keep_their_width_on_a_wider_screen_and_odd_widths_are_kept_in_range() {
        let page = noisy(600, 900, ImageFormat::Png);
        let picture = grey(&prepare(&page, Quality::Grey, false, Some(1448)).unwrap());
        assert_eq!((picture.width(), picture.color()), (600, image::ColorType::L8));
        let wide = noisy(3000, 1000, ImageFormat::Png);
        assert_eq!(grey(&prepare(&wide, Quality::Grey, false, Some(10)).unwrap()).width(), *SCREEN_WIDTHS.start());
        assert_eq!(grey(&prepare(&wide, Quality::Grey, false, Some(99_999)).unwrap()).width(), *SCREEN_WIDTHS.end());
        assert_eq!(grey(&prepare(&wide, Quality::Grey, false, None).unwrap()).width(), SCREEN_WIDTH);
    }

    #[test]
    fn colours_turn_into_their_brightness() {
        let mut out = std::io::Cursor::new(Vec::new());
        DynamicImage::from(RgbImage::from_fn(400, 400, |x, _| if x < 200 { image::Rgb([255, 255, 255]) } else { image::Rgb([0, 0, 0]) }))
            .write_to(&mut out, ImageFormat::Png)
            .unwrap();
        let picture = grey(&prepare(&out.into_inner().into(), Quality::Grey, false, Some(400)).unwrap()).to_luma8();
        assert!(picture.get_pixel(50, 200).0[0] > 240);
        assert!(picture.get_pixel(350, 200).0[0] < 15);
    }

    #[test]
    fn grey_pages_can_also_lose_their_borders() {
        let mut out = std::io::Cursor::new(Vec::new());
        DynamicImage::from(framed(800, 1200, (100, 50), (700, 1150))).write_to(&mut out, ImageFormat::Png).unwrap();
        let picture = grey(&prepare(&out.into_inner().into(), Quality::Grey, true, Some(1000)).unwrap());
        assert_eq!((picture.width(), picture.height()), (612, 1112));
    }
}
