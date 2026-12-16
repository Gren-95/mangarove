//! Page images: sizes for a stable layout, and preloading of the next chapters.
use crate::quality::{self, Quality};
use crate::suwayomi::{next_index, Chapter, Res, Suwayomi};
use axum::body::Bytes;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::{sync::Semaphore, task::JoinHandle};

/// Chapters after the open one that are pulled from the source in the background.
pub const PRELOAD_CHAPTERS: usize = 5;
const MAX_REMEMBERED: usize = 2000;

#[derive(Default)]
struct Known {
    counts: HashMap<i64, usize>,
    sizes: HashMap<(i64, usize), (usize, usize)>,
}

pub struct Pages {
    api: Suwayomi,
    known: Arc<Mutex<Known>>,
    warming: Mutex<Option<JoinHandle<()>>>,
    /// A tall page takes up to 100 MB while it is shrunk, so only a few at a time.
    shrinking: Semaphore,
}

impl Pages {
    pub fn new(api: Suwayomi) -> Self {
        Self { api, known: Arc::default(), warming: Mutex::default(), shrinking: Semaphore::new(2) }
    }

    pub async fn count(&self, chapter: i64) -> Res<usize> {
        count(&self.api, &self.known, chapter).await
    }

    pub fn sizes(&self, chapter: i64, count: usize) -> Vec<Option<(usize, usize)>> {
        let known = self.known.lock().unwrap();
        (0..count).map(|page| known.sizes.get(&(chapter, page)).copied()).collect()
    }

    pub async fn fetch(&self, chapter: i64, manga: i64, order: i64, page: usize) -> Res<(String, Bytes)> {
        fetch(&self.api, &self.known, chapter, manga, order, page).await
    }

    pub async fn shrink(&self, page: Bytes, quality: Quality) -> Option<Vec<u8>> {
        if quality == Quality::Original {
            return None;
        }
        let _slot = self.shrinking.acquire().await.ok()?;
        tokio::task::spawn_blocking(move || quality::shrink(&page, quality)).await.ok()?
    }

    /// Pulls the next chapters into Suwayomi's cache, one page at a time. Opening another
    /// chapter replaces the running job.
    pub fn warm_from(&self, manga: i64, list: &[Chapter], index: usize) {
        let upcoming = upcoming(list, index);
        let (api, known) = (self.api.clone(), self.known.clone());
        let job = tokio::spawn(async move {
            for (id, order) in upcoming {
                let pages = match count(&api, &known, id).await {
                    Ok(pages) => pages,
                    Err(cause) => {
                        eprintln!("preload chapter {id}: {cause}");
                        continue;
                    }
                };
                for page in 0..pages {
                    if known.lock().unwrap().sizes.contains_key(&(id, page)) {
                        continue;
                    }
                    if let Err(cause) = fetch(&api, &known, id, manga, order, page).await {
                        eprintln!("preload chapter {id} page {page}: {cause}");
                        break;
                    }
                    tokio::time::sleep(crate::WARM_PAUSE).await;
                }
            }
        });
        if let Some(previous) = self.warming.lock().unwrap().replace(job) {
            previous.abort();
        }
    }
}

fn upcoming(list: &[Chapter], index: usize) -> Vec<(i64, i64)> {
    std::iter::successors(next_index(list, index), |i| next_index(list, *i))
        .take(PRELOAD_CHAPTERS)
        .map(|i| (list[i].id, list[i].source_order))
        .collect()
}

async fn count(api: &Suwayomi, known: &Mutex<Known>, chapter: i64) -> Res<usize> {
    if let Some(count) = known.lock().unwrap().counts.get(&chapter) {
        return Ok(*count);
    }
    let count = api.page_count(chapter).await?;
    let mut known = known.lock().unwrap();
    if known.counts.len() >= MAX_REMEMBERED {
        *known = Known::default();
    }
    known.counts.insert(chapter, count);
    Ok(count)
}

async fn fetch(
    api: &Suwayomi,
    known: &Mutex<Known>,
    chapter: i64,
    manga: i64,
    order: i64,
    page: usize,
) -> Res<(String, Bytes)> {
    let (mime, bytes) = api.page(manga, order, page).await?;
    if let Ok(size) = imagesize::blob_size(&bytes) {
        known.lock().unwrap().sizes.insert((chapter, page), (size.width, size.height));
    }
    Ok((mime, bytes))
}
