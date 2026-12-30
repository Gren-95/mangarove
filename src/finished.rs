//! Titles that are complete and read to the end, and the category they belong in: the one marked for
//! them, else one that is called so. Mangarove only suggests the move.
use crate::suwayomi::{Card, Category, Id, Meta};

/// Marks the category for finished titles, in its metadata.
pub const SHELF_META: &str = "mangarove_finished";
/// Marks a title that is to stay where it is, in its metadata.
pub const STAY_META: &str = "mangarove_stays";

/// Names that say it without a mark, besides the one in the reader's language.
const NAMES: [&str; 2] = ["finished", "completed"]; // not text

fn has(meta: &[Meta], key: &str) -> bool {
    meta.iter().any(|m| m.key == key && m.value == "1")
}

pub fn is_marked(category: &Category) -> bool {
    has(&category.meta, SHELF_META)
}

/// The category for finished titles, if there is one.
pub fn shelf<'a>(categories: &'a [Category], own_name: &str) -> Option<&'a Category> {
    let is_named = |c: &&Category| {
        let name = c.name.trim().to_lowercase();
        c.id != crate::suwayomi::DEFAULT_CATEGORY && (name == own_name.to_lowercase() || NAMES.contains(&name.as_str()))
    };
    categories.iter().find(|c| is_marked(c)).or_else(|| categories.iter().find(is_named))
}

/// Whether a title could move there, as far as its status and place go: complete, not there yet, not
/// told to stay. Never one of a private category, which would come into sight by it.
pub fn could_move(status: &str, own: &[Id], meta: &[Meta], categories: &[Category]) -> bool {
    let shelf = shelf(categories, &tr!("finished-shelf")).map(|c| c.id);
    let is_private = |id: i64| categories.iter().any(|c| c.id == id && crate::privacy::is_private(c));
    matches!(status, "COMPLETED" | "PUBLISHING_FINISHED")
        && !has(meta, STAY_META)
        && !own.iter().any(|c| Some(c.id) == shelf || is_private(c.id))
}

/// Titles of the library to suggest, by name.
pub fn suggested<'a>(cards: &'a [Card], categories: &[Category]) -> Vec<&'a Card> {
    let mut found: Vec<&Card> = cards
        .iter()
        .filter(|c| c.unread_count == 0 && c.last_read_chapter.is_some() && could_move(&c.status, &c.categories.nodes, &c.meta, categories))
        .collect();
    found.sort_by_cached_key(|c| c.title.to_lowercase());
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn category(id: i64, name: &str, marks: &[&str]) -> Category {
        let meta: Vec<_> = marks.iter().map(|key| serde_json::json!({ "key": key, "value": "1" })).collect();
        serde_json::from_value(serde_json::json!({ "id": id, "name": name, "meta": meta })).unwrap()
    }

    #[test]
    fn the_marked_category_wins_over_a_name() {
        let named = [category(0, "Default", &[]), category(1, "Reading", &[]), category(2, " Completed", &[])];
        assert_eq!(shelf(&named, "Fertig").map(|c| c.id), Some(2));
        let marked = [category(1, "Archive", &[SHELF_META]), category(2, "Finished", &[])];
        assert_eq!(shelf(&marked, "Finished").map(|c| c.id), Some(1));
        assert_eq!(shelf(&[category(3, "Fertig", &[])], "Fertig").map(|c| c.id), Some(3));
        assert!(shelf(&named[..2], "Finished").is_none());
    }

    #[test]
    fn only_complete_titles_that_are_not_there_private_or_told_to_stay() {
        let all = [category(1, "Reading", &[]), category(2, "Finished", &[]), category(3, "Secret", &[crate::privacy::PRIVATE_META])];
        let at = |id: i64| [Id { id }];
        let stay = [Meta { key: STAY_META.into(), value: "1".into() }];
        assert!(could_move("COMPLETED", &at(1), &[], &all) && could_move("PUBLISHING_FINISHED", &[], &[], &all));
        assert!(!could_move("ONGOING", &at(1), &[], &all) && !could_move("CANCELLED", &at(1), &[], &all));
        assert!(!could_move("COMPLETED", &at(2), &[], &all) && !could_move("COMPLETED", &at(3), &[], &all));
        assert!(!could_move("COMPLETED", &at(1), &stay, &all));
    }
}
