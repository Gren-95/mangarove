//! Titles hidden from browsing by hand: left out of a source's results and of searches through
//! all sources, but still offered when looking for a new source of a title (moving). Kept in the
//! data folder with their names, so every device shares them and Settings can list them.
use crate::locked::Locked;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf, sync::Mutex};

pub struct Hidden {
    file: PathBuf,
    titles: Mutex<BTreeMap<i64, String>>,
}

#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub id: i64,
    pub title: String,
}

/// The file as 0.47 wrote it, ids alone, or with names since.
#[derive(Deserialize)]
#[serde(untagged)]
enum Kept {
    Entry(Entry),
    Id(i64),
}

impl Hidden {
    pub fn new(file: PathBuf) -> Self {
        let kept: Vec<Kept> = crate::store::read(&file, &crate::store::PLAIN);
        let titles = kept
            .into_iter()
            .map(|kept| match kept {
                Kept::Entry(entry) => (entry.id, entry.title),
                Kept::Id(id) => (id, String::new()),
            })
            .collect();
        Self { file, titles: Mutex::new(titles) }
    }

    pub fn has(&self, id: i64) -> bool {
        self.titles.locked().contains_key(&id)
    }

    /// Every hidden title, by name.
    pub fn list(&self) -> Vec<Entry> {
        let mut list: Vec<Entry> = self.titles.locked().iter().map(|(&id, title)| Entry { id, title: title.clone() }).collect();
        list.sort_by_key(|entry| entry.title.to_lowercase());
        list
    }

    /// Hides a title, or shows it again, and writes the list down.
    pub fn set(&self, id: i64, title: &str, hidden: bool) -> Result<(), String> {
        let mut titles = self.titles.locked();
        if hidden {
            let title: String = title.chars().take(300).collect();
            titles.insert(id, title);
        } else {
            titles.remove(&id);
        }
        let list: Vec<Entry> = titles.iter().map(|(&id, title)| Entry { id, title: title.clone() }).collect();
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
        hidden.set(12, "Twelve", true).expect("written");
        hidden.set(40, "Forty", true).expect("written");
        hidden.set(12, "", false).expect("written");
        let again = Hidden::new(file.clone());
        assert!(again.has(40) && !again.has(12));
        assert_eq!(again.list().iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["Forty"]);
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn the_first_file_of_ids_alone_is_read() {
        let file = std::env::temp_dir().join(format!("mangarove-hidden-old-{}.json", std::process::id()));
        std::fs::write(&file, "[7, 9]").expect("written");
        let hidden = Hidden::new(file.clone());
        assert!(hidden.has(7) && hidden.has(9) && hidden.list().len() == 2);
        let _ = std::fs::remove_file(file);
    }
}
