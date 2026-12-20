//! Moving a title to another source without losing what has been read.
use crate::suwayomi::{Chapter, Manga, Res, Suwayomi};

/// What to set on the chapters of the new source.
#[derive(Default, Debug, PartialEq)]
pub struct Plan {
    pub read: Vec<i64>,
    pub bookmarked: Vec<i64>,
    /// Chapter and page for chapters that were started.
    pub started: Vec<(i64, i64)>,
}

/// Chapters belong together when their numbers match, or their names when they have no number.
fn is_same(a: &Chapter, b: &Chapter) -> bool {
    if a.chapter_number >= 0.0 && b.chapter_number >= 0.0 {
        a.chapter_number == b.chapter_number
    } else {
        a.name.trim().eq_ignore_ascii_case(b.name.trim())
    }
}

/// Never undoes anything on the new side: a chapter read there stays read, a page further on stays.
pub fn plan(old: &[Chapter], new: &[Chapter]) -> Plan {
    let last_read = old.iter().filter(|c| c.is_read).map(|c| c.chapter_number).fold(-1.0, f64::max);
    let mut plan = Plan::default();
    for chapter in new {
        let twins: Vec<_> = old.iter().filter(|c| is_same(c, chapter)).collect();
        // A chapter the old source never had counts as read when later ones were read.
        let was_skipped = twins.is_empty() && chapter.chapter_number >= 0.0 && chapter.chapter_number < last_read;
        if chapter.is_read {
            // read already
        } else if twins.iter().any(|c| c.is_read) || was_skipped {
            plan.read.push(chapter.id);
        } else if let Some(page) = twins.iter().map(|c| c.last_page_read).max().filter(|page| *page > chapter.last_page_read) {
            plan.started.push((chapter.id, page));
        }
        if twins.iter().any(|c| c.is_bookmarked) && !chapter.is_bookmarked {
            plan.bookmarked.push(chapter.id);
        }
    }
    plan
}

/// The old title leaves the library last, so a failure on the way loses nothing.
pub async fn run(api: &Suwayomi, old: &Manga, new: &Manga) -> Res<()> {
    let plan = plan(&old.chapters.nodes, &new.chapters.nodes);
    if !plan.read.is_empty() {
        api.set_read(&plan.read, true).await?;
    }
    if !plan.bookmarked.is_empty() {
        api.set_bookmarked(&plan.bookmarked, true).await?;
    }
    for (chapter, page) in plan.started {
        api.save_progress(chapter, page, false).await?;
    }
    api.set_in_library(new.id, true).await?;
    // Links to trackers come along.
    for record in api.track_records(old.id).await? {
        api.bind_track_record(new.id, record.id).await?;
    }
    for category in old.categories.nodes.iter().filter(|c| c.id != crate::suwayomi::DEFAULT_CATEGORY) {
        api.assign_category(new.id, category.id, true).await?;
    }
    api.set_in_library(old.id, false).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(id: i64, number: f64, name: &str, is_read: bool, page: i64) -> Chapter {
        Chapter {
            id,
            name: name.into(),
            chapter_number: number,
            source_order: id,
            is_read,
            is_bookmarked: false,
            is_downloaded: false,
            last_page_read: page,
            scanlator: None,
            upload_date: String::new(),
            page_count: -1,
        }
    }

    #[test]
    fn carries_over_what_was_read_and_started() {
        let mut old =
            [chapter(1, 1.0, "", true, 0), chapter(2, 2.0, "", false, 0), chapter(3, 3.0, "", true, 0), chapter(4, 4.0, "", false, 7)];
        old[1].is_bookmarked = true;
        let new = [
            chapter(11, 1.0, "", false, 0),
            chapter(12, 2.0, "", false, 0),
            chapter(13, 2.5, "", false, 0),
            chapter(14, 4.0, "", false, 0),
            chapter(15, 5.0, "", false, 0),
        ];
        assert_eq!(plan(&old, &new), Plan { read: vec![11, 13], bookmarked: vec![12], started: vec![(14, 7)] });
    }

    #[test]
    fn merges_with_progress_that_is_already_there() {
        let old = [chapter(1, 1.0, "", true, 0), chapter(2, 2.0, "", false, 4), chapter(3, 3.0, "", false, 2)];
        let mut new =
            [chapter(11, 1.0, "", true, 0), chapter(12, 2.0, "", false, 9), chapter(13, 3.0, "", false, 1), chapter(14, 4.0, "", true, 0)];
        new[0].is_bookmarked = true;
        let mut bookmarked = old.clone();
        bookmarked[0].is_bookmarked = true;
        // Chapter 4 read on the new side stays read; nothing is ever marked unread.
        assert_eq!(plan(&bookmarked, &new), Plan { read: vec![], bookmarked: vec![], started: vec![(13, 2)] });
        new[0].is_read = false;
        assert_eq!(plan(&old, &new).read, [11]);
    }

    #[test]
    fn unnumbered_chapters_match_by_name() {
        let old = [chapter(1, -1.0, "Oneshot", true, 0)];
        assert_eq!(plan(&old, &[chapter(9, -1.0, "oneshot ", false, 0)]).read, [9]);
        assert_eq!(plan(&old, &[chapter(9, -1.0, "Extra", false, 0)]), Plan::default());
    }
}
