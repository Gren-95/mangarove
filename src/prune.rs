//! Freeing space on the server by deleting downloaded chapters.
use crate::suwayomi::Stored;

/// Downloaded chapters of one title.
pub struct Title {
    pub id: i64,
    pub title: String,
    pub total: usize,
    /// Read and not bookmarked: what "Delete read" removes.
    pub read: usize,
}

/// Titles with downloads, most downloaded first.
pub fn summary(stored: &[Stored]) -> Vec<Title> {
    let mut titles: Vec<Title> = Vec::new();
    for chapter in stored {
        let index = match titles.iter().position(|t| t.id == chapter.manga.id) {
            Some(index) => index,
            None => {
                titles.push(Title { id: chapter.manga.id, title: chapter.manga.title.clone(), total: 0, read: 0 });
                titles.len() - 1
            }
        };
        titles[index].total += 1;
        titles[index].read += usize::from(is_spare(chapter));
    }
    titles.sort_by(|a, b| b.total.cmp(&a.total).then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase())));
    titles
}

/// Bookmarked chapters are kept, as the automatic clean up does.
fn is_spare(chapter: &Stored) -> bool {
    chapter.is_read && !chapter.is_bookmarked
}

/// Chapters to delete: of one title or all, read ones only unless `all`.
pub fn chosen(stored: &[Stored], manga: Option<i64>, all: bool) -> Vec<i64> {
    stored
        .iter()
        .filter(|c| manga.is_none_or(|id| c.manga.id == id) && (all || is_spare(c)))
        .map(|c| c.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::Titled;

    fn stored(id: i64, manga: i64, is_read: bool, is_bookmarked: bool) -> Stored {
        Stored { id, is_read, is_bookmarked, manga: Titled { id: manga, title: format!("T{manga}") } }
    }

    #[test]
    fn read_ones_go_and_bookmarks_stay() {
        let list = [stored(1, 1, true, false), stored(2, 1, true, true), stored(3, 1, false, false), stored(4, 2, true, false)];
        assert_eq!(chosen(&list, None, false), [1, 4]);
        assert_eq!(chosen(&list, Some(1), false), [1]);
        assert_eq!(chosen(&list, Some(1), true), [1, 2, 3]);
        let titles = summary(&list);
        assert_eq!((titles[0].id, titles[0].total, titles[0].read), (1, 3, 1));
        assert_eq!((titles[1].id, titles[1].total, titles[1].read), (2, 1, 1));
    }
}
