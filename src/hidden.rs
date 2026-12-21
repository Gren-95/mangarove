//! Titles hidden from browsing by hand: left out of a source's results and of searches through
//! all sources, but still offered when looking for a new source of a title (moving). Kept in the
//! data folder, so every device shares them.
use crate::locked::Locked;
use std::{collections::HashSet, path::PathBuf, sync::Mutex};

pub struct Hidden {
    file: PathBuf,
    ids: Mutex<HashSet<i64>>,
}

impl Hidden {
    pub fn new(file: PathBuf) -> Self {
        let ids: Vec<i64> = crate::store::read(&file, &crate::store::PLAIN);
        Self { file, ids: Mutex::new(ids.into_iter().collect()) }
    }

    pub fn has(&self, id: i64) -> bool {
        self.ids.locked().contains(&id)
    }

    /// Hides a title, or shows it again, and writes the list down.
    pub fn set(&self, id: i64, hidden: bool) -> Result<(), String> {
        let mut ids = self.ids.locked();
        if hidden {
            ids.insert(id);
        } else {
            ids.remove(&id);
        }
        let mut list: Vec<i64> = ids.iter().copied().collect();
        list.sort_unstable();
        crate::store::write(&self.file, &list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_titles_are_kept_in_their_file() {
        let file = std::env::temp_dir().join(format!("mangarove-hidden-{}.json", std::process::id()));
        let hidden = Hidden::new(file.clone());
        hidden.set(12, true).expect("written");
        hidden.set(40, true).expect("written");
        hidden.set(12, false).expect("written");
        let again = Hidden::new(file.clone());
        assert!(again.has(40) && !again.has(12));
        let _ = std::fs::remove_file(file);
    }
}
