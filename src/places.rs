//! The title and number of chapters Mangarove has shown, so a link to a chapter that a refreshed
//! chapter list replaced (Suwayomi then forgets the old one) still finds the chapter with that
//! number. Kept in the data folder, at most `MOST` chapters, the oldest going first.
use crate::locked::Locked;
use std::{collections::HashMap, path::PathBuf, sync::Mutex};

const MOST: usize = 20_000;

pub struct Places {
    file: PathBuf,
    /// chapter id -> (title id, chapter number, when it was last seen)
    map: Mutex<HashMap<i64, (i64, f64, u64)>>,
    unsaved: std::sync::atomic::AtomicBool,
}

impl Places {
    pub fn new(file: PathBuf) -> Self {
        let map = crate::store::read(&file, &crate::store::PLAIN);
        Self { file, map: Mutex::new(map), unsaved: Default::default() }
    }

    /// Remembers chapters: (chapter, title, number). Numbers below 0 are unknown and skipped.
    pub fn note(&self, chapters: impl IntoIterator<Item = (i64, i64, f64)>) {
        let now = jiff::Timestamp::now().as_second() as u64;
        let mut map = self.map.locked();
        for (chapter, manga, number) in chapters.into_iter().filter(|c| c.2 >= 0.0) {
            if map.insert(chapter, (manga, number, now)).is_none() {
                self.unsaved.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
        if map.len() > MOST {
            let mut ages: Vec<(u64, i64)> = map.iter().map(|(id, (_, _, at))| (*at, *id)).collect();
            ages.sort_unstable();
            for (_, id) in ages.into_iter().take(map.len() - MOST) {
                map.remove(&id);
            }
        }
    }

    pub fn of(&self, chapter: i64) -> Option<(i64, f64)> {
        self.map.locked().get(&chapter).map(|(manga, number, _)| (*manga, *number))
    }

    /// Writes what is new; called now and then, not on every chapter.
    pub fn save(&self) {
        if !self.unsaved.swap(false, std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let text = serde_json::to_vec(&*self.map.locked()).unwrap_or_default();
        if let Err(cause) = crate::store::write_bytes(&self.file, &text) {
            eprintln!("{cause}");
            self.unsaved.store(true, std::sync::atomic::Ordering::Relaxed); // try again next time
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_chapters_and_keeps_them() {
        let file = std::env::temp_dir().join(format!("places-{}.json", std::process::id()));
        let places = Places::new(file.clone());
        places.note([(1, 10, 3.0), (2, 10, -1.0)]);
        assert_eq!(places.of(1), Some((10, 3.0)));
        assert_eq!(places.of(2), None);
        places.save();
        assert_eq!(Places::new(file.clone()).of(1), Some((10, 3.0)));
        let _ = std::fs::remove_file(file);
    }
}
