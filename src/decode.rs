//! Reading images from sources. A tall page takes up to 100 MB while it is open, so all of this
//! shares one small number of turns.
use crate::suwayomi::Res;
use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use image::{ImageReader, Limits, RgbImage};
use std::io::Cursor;
use tokio::sync::Semaphore;

static TURNS: Semaphore = Semaphore::const_new(2);
const MAX_BYTES: u64 = 160 * 1024 * 1024;

/// Does work on an image off the async threads, in its turn.
pub async fn in_turn<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Res<T> {
    let turn = TURNS.acquire().await.map_err(|e| e.to_string())?;
    tokio::task::spawn_blocking(move || {
        // Held by the work, not by the request: when a reader leaves, the request is dropped but the
        // work goes on, and giving its turn away let pictures pile up until memory ran out.
        let _turn = turn;
        work()
    })
    .await
    .map_err(|e| e.to_string())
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::time::Duration;

    /// Leaving a chapter drops its requests, but a picture being read cannot be stopped.
    #[tokio::test]
    async fn a_request_that_hangs_up_keeps_its_turn_until_the_work_is_done() {
        static NOW: AtomicUsize = AtomicUsize::new(0);
        static MOST: AtomicUsize = AtomicUsize::new(0);
        for _ in 0..12 {
            let work = in_turn(|| {
                MOST.fetch_max(NOW.fetch_add(1, SeqCst) + 1, SeqCst);
                std::thread::sleep(Duration::from_millis(100));
                NOW.fetch_sub(1, SeqCst);
            });
            let _ = tokio::time::timeout(Duration::from_millis(10), work).await;
        }
        assert!((1..=2).contains(&MOST.load(SeqCst)), "{} at once", MOST.load(SeqCst));
    }
}
