//! Page images: sizes for a stable layout, and preloading of the next chapters.
use crate::groups::Groups;
use crate::locked::Locked;
use crate::quality::{self, Quality};
use crate::suwayomi::{Chapter, Res, Suwayomi};
use axum::body::Bytes;
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};
use tokio::task::JoinHandle;

/// Chapters after the open one that are pulled from the source in the background.
pub const PRELOAD_CHAPTERS: usize = 5;
const MAX_REMEMBERED: usize = 2000;

fn mean_shape(sizes: impl Iterator<Item = (usize, usize)>) -> Option<f64> {
    let (sum, count) = sizes.filter(|(w, h)| *w > 0 && *h > 0).fold((0.0, 0), |(sum, n), (w, h)| (sum + h as f64 / w as f64, n + 1));
    (count > 0).then(|| sum / f64::from(count))
}

#[derive(Default)]
struct Known {
    counts: HashMap<i64, usize>,
    sizes: HashMap<(i64, usize), (usize, usize)>,
}

pub struct Pages {
    api: Suwayomi,
    known: Arc<Mutex<Known>>,
    warming: Mutex<Option<JoinHandle<()>>>,
}

impl Pages {
    pub fn new(api: Suwayomi) -> Self {
        Self { api, known: Arc::default(), warming: Mutex::default() }
    }

    pub async fn count(&self, chapter: i64) -> Res<usize> {
        count(&self.api, &self.known, chapter).await
    }

    pub fn sizes(&self, chapter: i64, count: usize) -> Vec<Option<(usize, usize)>> {
        let known = self.known.locked();
        (0..count).map(|page| known.sizes.get(&(chapter, page)).copied()).collect()
    }

    /// How tall the pages of these chapters are for their width, on average; none when none is known.
    /// The reader leaves that much room for a page whose size it does not know.
    pub fn shape(&self, chapters: &HashSet<i64>) -> Option<f64> {
        mean_shape(self.known.locked().sizes.iter().filter(|((chapter, _), _)| chapters.contains(chapter)).map(|(_, size)| *size))
    }

    pub async fn fetch(&self, chapter: i64, manga: i64, order: i64, page: usize) -> Res<(String, Bytes)> {
        fetch(&self.api, &self.known, chapter, manga, order, page).await
    }

    pub async fn shrink(&self, page: Bytes, quality: Quality, trim: bool, screen: Option<u32>) -> Option<Vec<u8>> {
        if quality == Quality::Original && !trim {
            return None;
        }
        crate::decode::in_turn(move || quality::prepare(&page, quality, trim, screen)).await.ok()?
    }

    /// Pulls the next chapters into Suwayomi's cache, one page at a time. Opening another
    /// chapter replaces the running job.
    /// Asks for a chapter's page list in the background, so opening it does not wait for the
    /// source. Nothing happens when it is known already.
    pub fn warm_count(&self, chapter: i64) {
        if self.known.locked().counts.contains_key(&chapter) {
            return;
        }
        let (api, known) = (self.api.clone(), self.known.clone());
        tokio::spawn(async move {
            if let Err(cause) = count(&api, &known, chapter).await {
                eprintln!("page list of chapter {chapter}: {cause}");
            }
        });
    }

    pub fn warm_from(&self, manga: i64, list: &[Chapter], index: usize, groups: &Groups) {
        let upcoming = upcoming(list, index, groups);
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
                    if known.locked().sizes.contains_key(&(id, page)) {
                        continue;
                    }
                    if let Err(cause) = fetch(&api, &known, id, manga, order, page).await {
                        eprintln!("preload chapter {id} page {page}: {cause}");
                        break;
                    }
                    tokio::time::sleep(crate::app::WARM_PAUSE).await;
                }
            }
        });
        if let Some(previous) = self.warming.locked().replace(job) {
            previous.abort();
        }
    }
}

fn upcoming(list: &[Chapter], index: usize, groups: &Groups) -> Vec<(i64, i64)> {
    std::iter::successors(groups.next(list, index), |i| groups.next(list, *i))
        .take(PRELOAD_CHAPTERS)
        .map(|i| (list[i].id, list[i].source_order))
        .collect()
}

async fn count(api: &Suwayomi, known: &Mutex<Known>, chapter: i64) -> Res<usize> {
    if let Some(count) = known.locked().counts.get(&chapter) {
        return Ok(*count);
    }
    let count = api.page_count(chapter).await?;
    let mut known = known.locked();
    if known.counts.len() >= MAX_REMEMBERED {
        *known = Known::default();
    }
    known.counts.insert(chapter, count);
    Ok(count)
}

async fn fetch(api: &Suwayomi, known: &Mutex<Known>, chapter: i64, manga: i64, order: i64, page: usize) -> Res<(String, Bytes)> {
    let (mime, bytes) = api.page(manga, order, page).await?;
    if let Ok(size) = imagesize::blob_size(&bytes) {
        known.locked().sizes.insert((chapter, page), (size.width, size.height));
    }
    Ok((mime, bytes))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_room_for_a_page_is_the_average_shape_of_those_known() {
        assert_eq!(super::mean_shape([(100, 1000), (200, 400), (0, 5)].into_iter()), Some(6.0));
        assert_eq!(super::mean_shape(std::iter::empty()), None);
    }
}
