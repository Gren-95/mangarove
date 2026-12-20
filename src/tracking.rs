//! Reading lists on trackers kept up to date. Suwayomi does the work: it signs in, keeps the links
//! and sends progress, but only when asked after chapters are marked read through its GraphQL API.
//! So after reading, Mangarove asks it once per title (`trackProgress`); Suwayomi reads the
//! tracker first and only moves it forward, so rereading an old chapter changes nothing there.
//! Titles whose progress did not get through are asked again now and then.
use crate::locked::Locked;
use crate::suwayomi::{Chapter, Res, Suwayomi, TrackRecord, Tracker};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long the list of trackers is used before it is read again.
const FRESH: Duration = Duration::from_secs(60);

pub struct Tracking {
    trackers: Mutex<Option<(Instant, Vec<Tracker>)>>,
    /// Titles whose last read chapter did not reach every tracker.
    unsent: Mutex<HashSet<i64>>,
    /// Between two tries for those.
    every: Duration,
}

/// The last chapter read: the highest number of a read chapter, 0 when none.
pub fn last_read(numbers: impl IntoIterator<Item = f64>) -> f64 {
    numbers.into_iter().filter(|n| *n > 0.0).fold(0.0, f64::max)
}

/// Links whose tracker has less than what was read here.
pub fn behind(records: &[TrackRecord], last: f64) -> Vec<&TrackRecord> {
    records.iter().filter(|r| r.last_chapter_read < last).collect()
}

/// The chapters that taking over a tracker's progress marks read: unread ones numbered up to it.
pub fn to_take_over(chapters: &[Chapter], upto: f64) -> Vec<&Chapter> {
    chapters.iter().filter(|c| !c.is_read && c.chapter_number > 0.0 && c.chapter_number <= upto).collect()
}

impl Tracking {
    pub fn new(every: Duration) -> Self {
        Self { trackers: Mutex::new(None), unsent: Mutex::new(HashSet::new()), every }
    }

    /// The trackers Suwayomi has, read again after a minute.
    pub async fn trackers(&self, api: &Suwayomi) -> Res<Vec<Tracker>> {
        if let Some((at, list)) = &*self.trackers.locked() {
            if at.elapsed() < FRESH {
                return Ok(list.clone());
            }
        }
        let list = api.trackers().await?;
        *self.trackers.locked() = Some((Instant::now(), list.clone()));
        Ok(list)
    }

    /// After signing in or out.
    pub fn forget(&self) {
        *self.trackers.locked() = None;
    }

    /// Asks Suwayomi to send a title's progress, and notes whether every tracker has it after.
    pub async fn send(&self, api: &Suwayomi, manga: i64) -> Res<Vec<TrackRecord>> {
        let records = api.track_progress(manga).await;
        let records = match records {
            Ok(records) => records,
            Err(cause) => {
                self.unsent.locked().insert(manga);
                return Err(cause);
            }
        };
        if records.is_empty() {
            self.unsent.locked().remove(&manga);
            return Ok(records);
        }
        let last = last_read(api.read_numbers(manga).await?);
        let mut unsent = self.unsent.locked();
        if behind(&records, last).is_empty() {
            unsent.remove(&manga);
        } else {
            unsent.insert(manga);
        }
        Ok(records)
    }

    /// After chapters were marked read: their titles' progress goes to the trackers, in the
    /// background so reading never waits for a tracker.
    pub fn after_read(self: &Arc<Self>, api: &Suwayomi, chapters: &[i64]) {
        if chapters.is_empty() {
            return;
        }
        let (tracking, api, chapters) = (self.clone(), api.clone(), chapters.to_vec());
        tokio::spawn(async move {
            // Without a tracker signed in, Suwayomi has nothing to send.
            let Ok(trackers) = tracking.trackers(&api).await else { return };
            if !trackers.iter().any(|t| t.is_logged_in) {
                return;
            }
            let Ok(titles) = api.titles_of(&chapters).await else { return };
            for manga in titles {
                if let Err(cause) = tracking.send(&api, manga).await {
                    eprintln!("trackers: {cause}");
                }
            }
        });
    }

    /// Tries again for titles whose progress did not get through.
    pub async fn watch(tracking: Arc<Self>, api: Suwayomi) {
        loop {
            tokio::time::sleep(tracking.every).await;
            let waiting: Vec<i64> = tracking.unsent.locked().iter().copied().collect();
            for manga in waiting {
                let _ = tracking.send(&api, manga).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(last: f64) -> TrackRecord {
        TrackRecord {
            id: 1,
            tracker_id: 1,
            title: String::new(),
            last_chapter_read: last,
            total_chapters: 0,
            status: 1,
            display_score: String::new(),
            remote_url: String::new(),
            start_date: 0,
            finish_date: 0,
            private: false,
        }
    }

    fn chapter(id: i64, number: f64, is_read: bool) -> Chapter {
        Chapter {
            id,
            name: String::new(),
            chapter_number: number,
            source_order: id,
            is_read,
            is_downloaded: false,
            is_bookmarked: false,
            last_page_read: 0,
            scanlator: None,
            upload_date: String::new(),
            page_count: -1,
        }
    }

    #[test]
    fn the_last_read_chapter_leaves_out_unnumbered_ones() {
        assert_eq!(last_read([3.0, 12.5, -1.0, 7.0]), 12.5);
        assert_eq!(last_read([-1.0]), 0.0);
    }

    #[test]
    fn a_tracker_is_behind_only_with_less() {
        let records = [record(10.0), record(12.0), record(14.0)];
        assert_eq!(behind(&records, 12.0).len(), 1);
        assert!(behind(&records, 0.0).is_empty());
    }

    #[test]
    fn taking_over_marks_unread_numbered_chapters_up_to_it() {
        let chapters =
            [chapter(1, 1.0, true), chapter(2, 2.0, false), chapter(3, 2.5, false), chapter(4, 3.0, false), chapter(5, -1.0, false)];
        assert_eq!(to_take_over(&chapters, 2.5).iter().map(|c| c.id).collect::<Vec<_>>(), [2, 3]);
    }
}
