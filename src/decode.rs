//! Reading images from sources. A tall page takes up to 100 MB while it is open, so all of this
//! shares one small number of turns.
use crate::suwayomi::Res;
use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use image::{ImageReader, Limits, RgbImage};
use std::io::Cursor;
use tokio::sync::{Semaphore, SemaphorePermit};

static TURNS: Semaphore = Semaphore::const_new(2);
const MAX_BYTES: u64 = 160 * 1024 * 1024;

/// Keep the result until the image is dropped.
pub async fn turn() -> Res<SemaphorePermit<'static>> {
    TURNS.acquire().await.map_err(|e| e.to_string())
}

pub fn open(bytes: &[u8]) -> Res<RgbImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|e| e.to_string())?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_BYTES);
    reader.limits(limits);
    Ok(reader.decode().map_err(|e| e.to_string())?.into_rgb8())
}

/// Fills the new size, cutting off what does not fit the shape. (The resizing in `image` needs
/// four times the memory of the picture, which is too much for tall pages.)
pub fn resize(picture: &RgbImage, width: u32, height: u32) -> Res<RgbImage> {
    let mut small = RgbImage::new(width, height);
    let options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear)).fit_into_destination(Some((0.5, 0.5)));
    Resizer::new().resize(picture, &mut small, &options).map_err(|e| e.to_string())?;
    Ok(small)
}
