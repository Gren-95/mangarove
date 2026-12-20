//! How the chapter list of a title is ordered and filtered. All of it lives in the address
//! (`?order=old&by=number&f=unread,-bookmarked`), and is remembered per title.
use crate::suwayomi::Chapter;
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum By {
    /// As the source lists them.
    #[default]
    Source,
    Number,
    /// When the source published them.
    Date,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Flag {
    Unread,
    Bookmarked,
    /// Downloaded to the server.
    Downloaded,
    /// Kept on this device: only the browser knows, so web/title.js applies it.
    Device,
}

/// A label of the tables below, in the reader's language when it is shown.
#[derive(Clone, Copy)]
pub struct Label(fn() -> String);

impl std::fmt::Display for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&(self.0)())
    }
}

pub const FLAGS: [(Flag, &str, Label); 4] = [
    (Flag::Unread, "unread", Label(|| tr!("library-chapters-unread"))),
    (Flag::Bookmarked, "bookmarked", Label(|| tr!("library-chapters-bookmarked"))),
    (Flag::Downloaded, "downloaded", Label(|| tr!("library-chapters-downloaded"))),
    (Flag::Device, "device", Label(|| tr!("library-chapters-device"))),
];

pub const BY: [(By, &str, Label); 3] = [
    (By::Source, "source", Label(|| tr!("library-chapters-by-source"))),
    (By::Number, "number", Label(|| tr!("library-chapters-by-number"))),
    (By::Date, "date", Label(|| tr!("library-chapters-by-date"))),
];

#[derive(Clone, PartialEq, Debug)]
pub struct ChapterView {
    pub newest_first: bool,
    pub by: By,
    /// Each flag at most once: true keeps only those, false leaves them out.
    pub filters: Vec<(Flag, bool)>,
}

impl ChapterView {
    pub fn new(newest_first: bool) -> Self {
        Self { newest_first, by: By::Source, filters: Vec::new() }
    }

    /// Unknown parts are ignored: the address can hold anything.
    pub fn parse(query: &str, default: &ChapterView) -> Self {
        let mut view = default.clone();
        for (name, value) in query.split('&').filter_map(|pair| pair.split_once('=')) {
            match name {
                "order" => view.newest_first = value != "old",
                "by" => view.by = BY.iter().find(|(_, key, _)| *key == value).map_or(By::Source, |(by, ..)| *by),
                "f" => view.filters = parse_filters(&value.replace("%2C", ",")),
                // From before there were several filters.
                "unread" if value == "1" => view.filters = vec![(Flag::Unread, true)],
                _ => {}
            }
        }
        view
    }

    /// The query, without the leading "?". Also how it is remembered.
    pub fn query(&self) -> String {
        let by = BY.iter().find(|(by, ..)| *by == self.by).map_or("source", |(_, key, _)| key);
        // Always with the filters, also when there are none, so an address says all of the view
        // and never picks up filters remembered for the title.
        let filters: Vec<String> =
            self.filters.iter().map(|(flag, keep)| format!("{}{}", if *keep { "" } else { "-" }, key(*flag))).collect();
        format!("order={}&by={by}&f={}", if self.newest_first { "new" } else { "old" }, filters.join(","))
    }

    pub fn with(&self, change: impl FnOnce(&mut Self)) -> String {
        let mut view = self.clone();
        change(&mut view);
        format!("?{}", view.query())
    }

    pub fn state(&self, flag: Flag) -> Option<bool> {
        self.filters.iter().find(|(f, _)| *f == flag).map(|(_, keep)| *keep)
    }

    /// Off, then only these, then leave these out, then off again.
    pub fn cycled(&self, flag: Flag) -> String {
        self.with(|view| {
            let next = match view.state(flag) {
                None => Some(true),
                Some(true) => Some(false),
                Some(false) => None,
            };
            view.filters.retain(|(f, _)| *f != flag);
            if let Some(keep) = next {
                view.filters.push((flag, keep));
                view.filters.sort_by_key(|(f, _)| FLAGS.iter().position(|(known, ..)| known == f));
            }
        })
    }

    /// Whether the server shows this chapter. The device filter is left to the browser.
    pub fn admits(&self, chapter: &Chapter) -> bool {
        self.filters.iter().all(|(flag, keep)| match flag {
            Flag::Unread => !chapter.is_read == *keep,
            Flag::Bookmarked => chapter.is_bookmarked == *keep,
            Flag::Downloaded => chapter.is_downloaded == *keep,
            Flag::Device => true,
        })
    }

    /// Indexes into `chapters` (which is in source order), in the chosen order.
    pub fn order(&self, chapters: &[Chapter]) -> Vec<usize> {
        let mut indexes: Vec<usize> = (0..chapters.len()).collect();
        // Ties, and chapters without a number or date, keep the source's order.
        let compare = |a: &usize, b: &usize| -> Ordering {
            let (x, y) = (&chapters[*a], &chapters[*b]);
            let primary = match self.by {
                By::Source => Ordering::Equal,
                By::Number => known(x.chapter_number >= 0.0, y.chapter_number >= 0.0)
                    .then(x.chapter_number.partial_cmp(&y.chapter_number).unwrap_or(Ordering::Equal)),
                By::Date => known(upload(x) > 0, upload(y) > 0).then(upload(x).cmp(&upload(y))),
            };
            primary.then(a.cmp(b))
        };
        indexes.sort_by(compare);
        if self.newest_first {
            indexes.reverse();
        }
        indexes
    }
}

/// Things without a number or date come first in oldest-first order, so last when reversed.
fn known(a: bool, b: bool) -> Ordering {
    b.cmp(&a).reverse()
}

pub fn upload(chapter: &Chapter) -> i64 {
    chapter.upload_date.parse().unwrap_or(0)
}

fn key(flag: Flag) -> &'static str {
    FLAGS.iter().find(|(f, ..)| *f == flag).map_or("", |(_, key, _)| key)
}

fn parse_filters(text: &str) -> Vec<(Flag, bool)> {
    let mut filters: Vec<(Flag, bool)> = Vec::new();
    for part in text.split(',') {
        let (name, keep) = match part.strip_prefix('-') {
            Some(name) => (name, false),
            None => (part, true),
        };
        if let Some((flag, ..)) = FLAGS.iter().find(|(_, key, _)| *key == name) {
            if !filters.iter().any(|(f, _)| f == flag) {
                filters.push((*flag, keep));
            }
        }
    }
    filters
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(id: i64, number: f64, uploaded: i64, is_read: bool) -> Chapter {
        Chapter {
            id,
            name: String::new(),
            chapter_number: number,
            source_order: id,
            is_read,
            is_downloaded: id % 2 == 0,
            is_bookmarked: false,
            last_page_read: 0,
            scanlator: None,
            upload_date: uploaded.to_string(),
            page_count: -1,
        }
    }

    #[test]
    fn the_address_holds_the_whole_view() {
        let default = ChapterView::new(true);
        let view = ChapterView::parse("order=old&by=number&f=unread,-downloaded,nonsense,unread", &default);
        assert_eq!(view.query(), "order=old&by=number&f=unread,-downloaded");
        assert_eq!(ChapterView::parse(&view.query(), &default), view);
        assert_eq!(ChapterView::parse("unread=1", &default).filters, [(Flag::Unread, true)]);
        assert_eq!(ChapterView::parse("by=x", &default), default);
    }

    #[test]
    fn filters_cycle_through_only_and_leave_out() {
        let view = ChapterView::new(true);
        let once = ChapterView::parse(view.cycled(Flag::Bookmarked).trim_start_matches('?'), &view);
        assert_eq!(once.state(Flag::Bookmarked), Some(true));
        let twice = ChapterView::parse(once.cycled(Flag::Bookmarked).trim_start_matches('?'), &view);
        assert_eq!(twice.state(Flag::Bookmarked), Some(false));
        let thrice = ChapterView::parse(twice.cycled(Flag::Bookmarked).trim_start_matches('?'), &view);
        assert_eq!(thrice.state(Flag::Bookmarked), None);
    }

    #[test]
    fn orders_by_number_and_date_with_unknown_ones_last_when_newest_first() {
        let list = [chapter(0, 2.0, 300, true), chapter(1, -1.0, 0, false), chapter(2, 1.0, 100, false), chapter(3, 3.0, 200, false)];
        let ids = |view: &ChapterView| view.order(&list).into_iter().map(|i| list[i].id).collect::<Vec<_>>();
        let mut view = ChapterView::new(false);
        assert_eq!(ids(&view), [0, 1, 2, 3]);
        view.by = By::Number;
        assert_eq!(ids(&view), [1, 2, 0, 3]);
        view.newest_first = true;
        assert_eq!(ids(&view), [3, 0, 2, 1]);
        view.by = By::Date;
        assert_eq!(ids(&view), [0, 3, 2, 1]);
    }

    #[test]
    fn filters_combine() {
        let list = [chapter(0, 1.0, 0, true), chapter(1, 2.0, 0, false), chapter(2, 3.0, 0, false)];
        let view = ChapterView::parse("f=unread,-downloaded", &ChapterView::new(true));
        assert_eq!(list.iter().filter(|c| view.admits(c)).map(|c| c.id).collect::<Vec<_>>(), [1]);
    }
}
