//! Searches of a source saved under a name, with their filters. Kept in Suwayomi's global
//! metadata, so every device has them and they are backed up with Suwayomi. Filters are kept by
//! name (see `filters::Named`), so an update of the source that moves them around changes nothing.
use crate::filters::Named;
use crate::suwayomi::Suwayomi;
use serde::{Deserialize, Serialize};

pub const META: &str = "mangarove_searches";
/// The most searches kept.
pub const MOST: usize = 100;
pub const LONGEST_NAME: usize = 80;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Saved {
    pub id: u64,
    pub name: String,
    pub source: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub filters: Vec<Named>,
}

/// Changes to the list wait for each other, so two at once do not lose one.
static CHANGING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Every saved search. A value Mangarove cannot read counts as none, and is not written over
/// until a search is saved.
pub async fn list(api: &Suwayomi) -> Result<Vec<Saved>, String> {
    Ok(api.global_meta(META).await?.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default())
}

/// Changes the list and keeps it.
pub async fn edit<T>(api: &Suwayomi, change: impl FnOnce(&mut Vec<Saved>) -> Result<T, String>) -> Result<T, String> {
    let _turn = CHANGING.lock().await;
    let mut all = list(api).await?;
    let result = change(&mut all)?;
    api.set_global_meta(META, &serde_json::to_string(&all).map_err(|e| e.to_string())?).await?;
    Ok(result)
}

/// Adds a search, or replaces the one of the same source with the same name.
pub fn add(all: &mut Vec<Saved>, mut search: Saved) -> Result<u64, String> {
    search.name = search.name.trim().chars().take(LONGEST_NAME).collect();
    if search.name.is_empty() {
        return Err("A saved search needs a name".into());
    }
    if let Some(same) = all.iter_mut().find(|s| s.source == search.source && s.name == search.name) {
        search.id = same.id;
        *same = search;
        return Ok(same.id);
    }
    if all.len() >= MOST {
        return Err(format!("At most {MOST} searches can be saved"));
    }
    search.id = all.iter().map(|s| s.id).max().unwrap_or(0) + 1;
    let id = search.id;
    all.push(search);
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(name: &str, source: &str) -> Saved {
        Saved { id: 0, name: name.into(), source: source.into(), q: String::new(), filters: vec![] }
    }

    #[test]
    fn names_are_unique_per_source() {
        let mut all = vec![];
        assert_eq!(add(&mut all, search(" Romance ", "1")), Ok(1));
        assert_eq!(add(&mut all, search("Romance", "2")), Ok(2));
        assert_eq!(add(&mut all, Saved { q: "new".into(), ..search("Romance", "1") }), Ok(1));
        assert_eq!((all.len(), all[0].q.as_str(), all[0].name.as_str()), (2, "new", "Romance"));
        assert!(add(&mut all, search("  ", "1")).is_err());
    }
}
