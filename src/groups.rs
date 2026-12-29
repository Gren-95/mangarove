//! Groups that translate a title, and the gaps between its chapters.
//!
//! A source can list the same chapter from several groups. Copies of one chapter sit next to each
//! other in the source's order; the same number further away is another chapter, such as when a
//! new season starts at 1 again. Which copy is read follows the group read last, then the order
//! chosen for the title. Groups can be hidden. All of this is kept in Suwayomi, per title.
use crate::suwayomi::{Card, Chapter, Meta, Update};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Where the choice of groups of a title is kept.
pub const META: &str = "mangarove_groups";
/// Wider gaps are taken for a change of numbering, not for missing chapters.
const WIDEST_GAP: f64 = 200.0;

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Groups {
    /// Preferred first. Groups left out come after, in the source's order.
    #[serde(default)]
    pub order: Vec<String>,
    #[serde(default)]
    pub hidden: Vec<String>,
    /// Chapters that are only notes, left out like hidden groups (`notes`). Never kept.
    #[serde(skip)]
    pub notes: Vec<i64>,
}

/// The group of a chapter, "" when the source names none.
pub fn group(chapter: &Chapter) -> &str {
    chapter.scanlator.as_deref().unwrap_or("").trim()
}

/// Every group of these chapters, each once, in the order they first appear.
pub fn all(chapters: &[Chapter]) -> Vec<&str> {
    let mut seen: Vec<&str> = Vec::new();
    for chapter in chapters {
        if !seen.contains(&group(chapter)) {
            seen.push(group(chapter));
        }
    }
    seen
}

/// Chapters without a number are never copies of each other.
fn is_numbered(chapter: &Chapter) -> bool {
    chapter.chapter_number >= 0.0
}

fn same_chapter(a: &Chapter, b: &Chapter) -> bool {
    is_numbered(a) && a.chapter_number == b.chapter_number
}

impl Groups {
    pub fn of(meta: &[Meta]) -> Self {
        meta.iter().find(|m| m.key == META).and_then(|m| serde_json::from_str(&m.value).ok()).unwrap_or_default()
    }

    /// The choice of a title, with the chapters that are only notes left out as the setting says.
    pub fn for_title(manga: &crate::suwayomi::Manga) -> Self {
        let rule = crate::notes::rule_for(&manga.meta);
        Self { notes: crate::notes::left_out_of(&manga.chapters.nodes, rule, &manga.status), ..Self::of(&manga.meta) }
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty() && self.hidden.is_empty()
    }

    pub fn is_shown(&self, chapter: &Chapter) -> bool {
        self.is_group_shown(chapter) && !self.is_note(chapter)
    }

    pub fn is_group_shown(&self, chapter: &Chapter) -> bool {
        !self.hidden.iter().any(|hidden| hidden == group(chapter))
    }

    pub fn is_note(&self, chapter: &Chapter) -> bool {
        self.notes.contains(&chapter.id)
    }

    fn rank(&self, name: &str) -> usize {
        self.order.iter().position(|known| known == name).unwrap_or(self.order.len())
    }

    /// The copies of the chapter at `index`: it and the shown chapters of its number next to it.
    pub fn copies(&self, list: &[Chapter], index: usize) -> Vec<usize> {
        let chapter = &list[index];
        if !is_numbered(chapter) {
            return vec![index];
        }
        // Hidden copies in between do not break the run.
        let belongs = |i: &usize| same_chapter(chapter, &list[*i]);
        let before = (0..index).rev().take_while(|i| belongs(i)).filter(|i| self.is_shown(&list[*i]));
        let after = (index + 1..list.len()).take_while(belongs).filter(|i| self.is_shown(&list[*i]));
        let mut all: Vec<usize> = before.chain(std::iter::once(index)).chain(after).collect();
        all.sort_unstable();
        all
    }

    /// Of the copies of the chapter at `index`, the one to read after a chapter of `after`.
    pub fn pick(&self, list: &[Chapter], index: usize, after: &str) -> usize {
        let copies = self.copies(list, index);
        let shown: Vec<usize> = copies.iter().copied().filter(|i| self.is_shown(&list[*i])).collect();
        shown.into_iter().min_by_key(|i| (group(&list[*i]) != after, self.rank(group(&list[*i])), *i != index, *i)).unwrap_or(index)
    }

    /// The chapter to read after the one at `index`.
    pub fn next(&self, list: &[Chapter], index: usize) -> Option<usize> {
        let current = list.get(index)?;
        let found = (index + 1..list.len()).find(|i| self.is_shown(&list[*i]) && !same_chapter(current, &list[*i]))?;
        Some(self.pick(list, found, group(current)))
    }

    /// The chapter to read before the one at `index`.
    pub fn previous(&self, list: &[Chapter], index: usize) -> Option<usize> {
        let current = list.get(index)?;
        let found = (0..index).rev().find(|i| self.is_shown(&list[*i]) && !same_chapter(current, &list[*i]))?;
        Some(self.pick(list, found, group(current)))
    }

    /// The chapters one passes reading back and on from the one at `index`, itself among them: of
    /// each chapter the copy `previous` and `next` lead to, in the source's order.
    pub fn way_through(&self, list: &[Chapter], index: usize) -> Vec<usize> {
        let before = std::iter::successors(self.previous(list, index), |i| self.previous(list, *i));
        let mut way: Vec<usize> = before.collect();
        way.reverse();
        way.extend(std::iter::successors(Some(index), |i| self.next(list, *i)));
        way
    }

    /// The copies a list of the title leaves out, by id: all but one of each chapter. That is the
    /// one to read next (`next`), else one with a place, a bookmark or a download, else the one of
    /// the group reading goes on with.
    pub fn spare(&self, list: &[Chapter], next: Option<i64>) -> Vec<i64> {
        let going_on = next.and_then(|id| list.iter().find(|c| c.id == id)).map_or("", group);
        let worth = |i: &usize| {
            let c = &list[*i];
            let has_place = !c.is_read && c.last_page_read > 0;
            (Some(c.id) != next, !has_place, !c.is_bookmarked, !c.is_downloaded, group(c) != going_on, self.rank(group(c)), *i)
        };
        let counted = self.chapters(list).into_iter().filter(|copies| copies.len() > 1);
        counted
            .flat_map(|copies| {
                let kept = copies.iter().copied().min_by_key(worth);
                copies.into_iter().filter(move |i| Some(*i) != kept)
            })
            .map(|i| list[i].id)
            .collect()
    }

    /// Chapters as they are counted: one entry for all copies of a chapter, hidden groups left
    /// out. Each entry holds the indexes of its copies.
    pub fn chapters(&self, list: &[Chapter]) -> Vec<Vec<usize>> {
        let mut counted: Vec<Vec<usize>> = Vec::new();
        for (i, chapter) in list.iter().enumerate() {
            if !self.is_shown(chapter) {
                continue;
            }
            match counted.last_mut() {
                Some(last)
                    if same_chapter(&list[last[0]], chapter) && (last[last.len() - 1] + 1..i).all(|j| same_chapter(chapter, &list[j])) =>
                {
                    last.push(i)
                }
                _ => counted.push(vec![i]),
            }
        }
        counted
    }

    /// Unread chapters, each counted once: a chapter is read when one of its copies is.
    pub fn unread(&self, list: &[Chapter]) -> usize {
        self.chapters(list).iter().filter(|copies| copies.iter().all(|i| !list[*i].is_read)).count()
    }

    /// The first chapter not read, as the copy to read after the last chapter that was read.
    pub fn first_unread(&self, list: &[Chapter]) -> Option<usize> {
        let counted = self.chapters(list);
        let position = counted.iter().position(|copies| copies.iter().all(|i| !list[*i].is_read))?;
        let last_group = counted[..position].iter().rev().flatten().find(|i| list[**i].is_read).map(|i| group(&list[*i])).unwrap_or("");
        Some(self.pick(list, counted[position][0], last_group))
    }
}

/// Chapters missing between two that are there, as the first and last missing number. `after`
/// is the index of the chapter before the gap.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Gap {
    pub after: usize,
    pub first: f64,
    pub last: f64,
}

impl Gap {
    pub fn text(&self) -> String {
        let count = (self.last - self.first) as i64 + 1;
        tr!("other-chapters-missing", count = count, first = self.first.to_string(), last = self.last.to_string())
    }
}

/// Whole numbers that no chapter has between two chapters that follow each other. Half chapters
/// such as 12.5 fill no gap and make none; a lower number starts a new season; chapters without
/// a number are passed over.
pub fn gaps(list: &[Chapter], groups: &Groups) -> Vec<Gap> {
    let mut found = Vec::new();
    let mut last: Option<(usize, f64)> = None;
    for (i, chapter) in list.iter().enumerate() {
        if !is_numbered(chapter) || !groups.is_shown(chapter) {
            continue;
        }
        let number = chapter.chapter_number;
        if let Some((before, previous)) = last {
            found.extend(between(previous, number).map(|(first, last)| Gap { after: before, first, last }));
        }
        last = Some((i, number));
    }
    found
}

/// The whole numbers missing between two chapter numbers that follow each other.
pub fn between(before: f64, after: f64) -> Option<(f64, f64)> {
    let (first, last) = (before.floor() + 1.0, after.ceil() - 1.0);
    (before >= 0.0 && after > before && first <= last && last - first < WIDEST_GAP).then_some((first, last))
}

/// Unread chapters of each title, each counted once. `unread` are the unread chapters of the
/// library as (title, number, place in the source's order, group). Copies are next to each other
/// in the source's order; chapters of hidden groups are not counted.
pub fn unread_counts(mut unread: Vec<(i64, f64, i64, String)>, groups: &HashMap<i64, Groups>) -> HashMap<i64, i64> {
    unread.sort_by_key(|(title, _, order, _)| (*title, *order));
    let mut counts: HashMap<i64, i64> = HashMap::new();
    let none = Groups::default();
    let mut run: Option<(i64, f64, i64, bool)> = None; // title, number, last order, counted
    for (title, number, order, name) in unread {
        let choice = groups.get(&title).unwrap_or(&none);
        let is_shown = !choice.hidden.iter().any(|hidden| hidden.as_str() == name.trim());
        let continues = run.is_some_and(|(t, n, o, _)| t == title && n == number && number >= 0.0 && order == o + 1);
        if !continues {
            run = None;
        }
        let (_, _, last, counted) = run.get_or_insert((title, number, order, false));
        *last = order;
        if is_shown && !*counted {
            *counted = true;
            *counts.entry(title).or_default() += 1;
        }
    }
    counts
}

/// New chapters as they are counted: one copy of each chapter, the first in the list, and
/// nothing from hidden groups. `cards` hold the choice of groups of each title.
pub fn once(updates: Vec<Update>, cards: &[Card]) -> Vec<Update> {
    let choices: HashMap<i64, Groups> = cards.iter().map(|c| (c.id, Groups::of(&c.meta))).filter(|(_, g)| !g.hidden.is_empty()).collect();
    let mut seen: std::collections::HashSet<(i64, u64)> = std::collections::HashSet::new();
    updates
        .into_iter()
        .filter(|update| {
            let name = update.scanlator.as_deref().unwrap_or("").trim();
            let is_hidden = choices.get(&update.manga.id).is_some_and(|g| g.hidden.iter().any(|h| h == name));
            let is_copy = update.chapter_number >= 0.0 && !seen.insert((update.manga.id, update.chapter_number.to_bits()));
            !is_hidden && !is_copy
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(id: i64, number: f64, group: &str, read: bool) -> Chapter {
        Chapter {
            id,
            name: format!("Chapter {number}"),
            chapter_number: number,
            source_order: id,
            is_read: read,
            is_downloaded: false,
            is_bookmarked: false,
            last_page_read: 0,
            scanlator: (!group.is_empty()).then(|| group.to_string()),
            upload_date: String::new(),
            page_count: -1,
        }
    }

    /// Two groups for chapters 1 to 3, one of them only for 4, a half chapter, a gap, an
    /// unnumbered extra, and a new season.
    fn list() -> Vec<Chapter> {
        vec![
            chapter(0, 1.0, "Tide", true),
            chapter(1, 1.0, "Owls", false),
            chapter(2, 2.0, "Owls", false),
            chapter(3, 2.0, "Tide", false),
            chapter(4, 3.0, "Tide", false),
            chapter(5, 3.0, "Owls", false),
            chapter(6, 3.5, "Owls", false),
            chapter(7, 4.0, "Owls", false),
            chapter(8, 8.0, "Owls", false),
            chapter(9, -1.0, "Owls", false),
            chapter(10, 1.0, "Owls", false),
            chapter(11, 2.0, "Owls", false),
        ]
    }

    fn path(groups: &Groups, from: usize) -> Vec<usize> {
        let list = list();
        std::iter::successors(Some(from), |i| groups.next(&list, *i)).collect()
    }

    #[test]
    fn reading_stays_with_the_group_and_moves_on_when_it_has_no_copy() {
        let none = Groups::default();
        assert_eq!(path(&none, 0), [0, 3, 4, 6, 7, 8, 9, 10, 11]);
        assert_eq!(path(&none, 1), [1, 2, 5, 6, 7, 8, 9, 10, 11]);
        // A new season at 1 again is the next chapter, not a copy of the first.
        let list = list();
        assert_eq!(none.previous(&list, 10), Some(9));
        assert_eq!(none.previous(&list, 4), Some(3));
        assert_eq!(none.previous(&list, 5), Some(2));
    }

    #[test]
    fn the_chosen_order_decides_when_the_group_read_last_has_no_copy() {
        let owls_first = Groups { order: vec!["Owls".into(), "Tide".into()], hidden: vec![], notes: vec![] };
        let list = list();
        // After the unnumbered extra (no group of its own here): the preferred group.
        assert_eq!(owls_first.pick(&list, 4, "Someone"), 5);
        let tide_first = Groups { order: vec!["Tide".into()], hidden: vec![], notes: vec![] };
        assert_eq!(tide_first.pick(&list, 1, ""), 0);
    }

    #[test]
    fn hidden_groups_are_left_out() {
        let groups = Groups { order: vec![], hidden: vec!["Tide".into()], notes: vec![] };
        assert_eq!(path(&groups, 1), [1, 2, 5, 6, 7, 8, 9, 10, 11]);
        let list = list();
        assert_eq!(groups.copies(&list, 2), [2]);
        assert_eq!(groups.unread(&list), 9);
    }

    #[test]
    fn each_chapter_counts_once_and_is_read_when_a_copy_is() {
        let list = list();
        let none = Groups::default();
        let counted = none.chapters(&list);
        assert_eq!(counted[..3], [vec![0, 1], vec![2, 3], vec![4, 5]]);
        assert_eq!(counted.len(), 9);
        // Chapter 1 is read by one group, so only the other eight are unread.
        assert_eq!(none.unread(&list), 8);
        // Reading goes on with the group read last.
        assert_eq!(none.first_unread(&list), Some(3));
    }

    #[test]
    fn gaps_are_whole_numbers_missing_between_chapters() {
        let found = gaps(&list(), &Groups::default());
        assert_eq!(found, [Gap { after: 7, first: 5.0, last: 7.0 }]);
        assert_eq!(found[0].text(), "Chapters 5 to 7 are missing");
        let half =
            vec![chapter(0, 12.0, "", false), chapter(1, 12.5, "", false), chapter(2, 14.0, "", false), chapter(3, 1000.0, "", false)];
        assert_eq!(gaps(&half, &Groups::default()), [Gap { after: 1, first: 13.0, last: 13.0 }]);
        assert_eq!(gaps(&half, &Groups::default())[0].text(), "Chapter 13 is missing");
    }

    #[test]
    fn unread_counts_take_copies_once_and_skip_hidden_groups() {
        let unread = vec![
            (1, 2.0, 2, "Owls".to_string()),
            (1, 2.0, 3, "Tide".to_string()),
            (1, 3.0, 4, "Tide".to_string()),
            (1, -1.0, 5, "".to_string()),
            (1, -1.0, 6, "".to_string()),
            // Season two: the same number, far away.
            (1, 2.0, 20, "Owls".to_string()),
            (2, 5.0, 1, "Gone".to_string()),
        ];
        let groups = HashMap::from([(2, Groups { order: vec![], hidden: vec!["Gone".into()], notes: vec![] })]);
        let counts = unread_counts(unread, &groups);
        assert_eq!((counts.get(&1), counts.get(&2)), (Some(&5), None));
    }

    #[test]
    fn new_chapters_count_once_and_leave_hidden_groups_out() {
        use crate::suwayomi::UpdateManga;
        let update = |id: i64, manga: i64, number: f64, group: &str| Update {
            id,
            name: String::new(),
            fetched_at: "0".into(),
            is_read: false,
            last_page_read: 0,
            manga: UpdateManga { id: manga, title: String::new(), in_library_at: "0".into() },
            chapter_number: number,
            scanlator: Some(group.into()),
        };
        let mut card: Card = serde_json::from_value(serde_json::json!({
            "id": 2, "title": "", "unreadCount": 0, "downloadCount": 0, "lastReadChapter": null, "inLibraryAt": "0",
            "categories": {"nodes": []}, "status": "", "source": null,
        }))
        .unwrap();
        card.meta = vec![Meta { key: META.into(), value: r#"{"hidden":["Gone"]}"#.into() }];
        let feed = vec![
            update(1, 1, 5.0, "A"),
            update(2, 1, 5.0, "B"),
            update(3, 1, -1.0, ""),
            update(4, 1, -1.0, ""),
            update(5, 2, 5.0, "Gone"),
            update(6, 2, 6.0, "Kept"),
        ];
        let kept: Vec<i64> = once(feed, &[card]).iter().map(|u| u.id).collect();
        assert_eq!(kept, [1, 3, 4, 6]);
    }

    #[test]
    fn a_chapter_of_several_groups_is_listed_once() {
        // As a source lists them that has every chapter from two groups, in no fixed order.
        let mut list = vec![
            chapter(0, 1.0, "Owls", false),
            chapter(1, 1.0, "Tide", false),
            chapter(2, 2.0, "Tide", false),
            chapter(3, 2.0, "Owls", false),
            chapter(4, 3.0, "Tide", false),
            chapter(5, 4.0, "Owls", false),
            chapter(6, 4.0, "Tide", false),
        ];
        let groups = Groups::default();
        assert_eq!(groups.way_through(&list, 0), [0, 3, 4, 6], "with the group, and on with the other where it has none");
        assert_eq!(groups.way_through(&list, 4), [1, 2, 4, 6]);
        assert_eq!(groups.way_through(&list, 6), [1, 2, 4, 6], "the same way from its end");
        let left_out = |list: &[Chapter], next: usize| -> Vec<i64> { groups.spare(list, Some(list[next].id)) };
        assert_eq!(left_out(&list, 0), [list[1].id, list[2].id, list[6].id]);
        list[2].is_bookmarked = true;
        assert_eq!(left_out(&list, 0), [list[1].id, list[3].id, list[6].id], "a bookmark stays in sight");
        assert_eq!(left_out(&list, 3)[1], list[2].id, "the one to read next always");
    }

    #[test]
    fn a_damaged_choice_counts_as_none() {
        let meta = |value: &str| vec![Meta { key: META.into(), value: value.into() }];
        assert_eq!(Groups::of(&meta("{nope")), Groups::default());
        assert_eq!(Groups::of(&meta(r#"{"hidden":["A"]}"#)).hidden, ["A"]);
    }
}
