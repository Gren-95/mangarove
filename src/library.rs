//! Library sorting and small cover thumbnails.
use crate::suwayomi::{Card, Res, Suwayomi};
use serde::Deserialize;
use std::{cmp::Reverse, path::PathBuf};
use tokio::sync::Semaphore;

const COVER_WIDTH: u32 = 320;
const COVER_HEIGHT: u32 = 480;
const SMALL_COVER: &str = "image/jpeg";

#[derive(Deserialize, Default, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    #[default]
    Recent,
    Unread,
    Added,
    Title,
}

impl Sort {
    pub const ALL: [(Sort, &'static str); 4] =
        [(Sort::Recent, "recent"), (Sort::Unread, "unread"), (Sort::Added, "added"), (Sort::Title, "title")];

    fn key(self) -> &'static str {
        Self::ALL.iter().find(|(sort, _)| *sort == self).map_or("recent", |(_, key)| key)
    }

    /// Its name, as the button and the panel show it.
    pub fn choice(self) -> String {
        match self {
            Sort::Recent => tr!("library-sort-recent"),
            Sort::Unread => tr!("library-sort-unread"),
            Sort::Added => tr!("library-sort-added"),
            Sort::Title => tr!("library-sort-title"),
        }
    }

    pub fn apply(self, cards: &mut [Card]) {
        let number = |text: &str| text.parse::<i64>().unwrap_or(0);
        cards.sort_by_cached_key(|c| c.title.to_lowercase());
        match self {
            Sort::Recent => cards.sort_by_key(|c| Reverse(c.last_read_chapter.as_ref().map_or(0, |r| number(&r.last_read_at)))),
            Sort::Unread => cards.sort_by_key(|c| Reverse(c.unread_count)),
            Sort::Added => cards.sort_by_key(|c| Reverse(number(&c.in_library_at))),
            Sort::Title => {}
        }
    }
}

/// What the library page shows. All of it is in the address, so back, reload and bookmarks work.
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct View {
    #[serde(rename = "cat")]
    pub category: Option<i64>,
    pub sort: Sort,
    #[serde(rename = "q")]
    pub search: String,
    #[serde(deserialize_with = "flag")]
    pub unread: bool,
    /// Without titles that have unread chapters.
    #[serde(deserialize_with = "flag")]
    pub read: bool,
    #[serde(deserialize_with = "flag")]
    pub unstarted: bool,
    #[serde(deserialize_with = "flag")]
    pub downloaded: bool,
    pub status: String,
    pub source: String,
    /// Tags to keep or leave out: `action,-romance` (see tags.rs).
    pub tag: String,
    /// Only favourites; nothing while favourites are off.
    #[serde(rename = "fav", deserialize_with = "flag")]
    pub favourite: bool,
}

/// Present and "1" means on.
pub fn flag<'de, D: serde::Deserializer<'de>>(value: D) -> Result<bool, D::Error> {
    Ok(String::deserialize(value)? == "1")
}

impl View {
    pub fn address(&self) -> String {
        let mut address = format!("/?sort={}", self.sort.key());
        if let Some(id) = self.category {
            address += &format!("&cat={id}");
        }
        for (name, is_on) in [
            ("fav", self.favourite),
            ("unread", self.unread),
            ("read", self.read),
            ("unstarted", self.unstarted),
            ("downloaded", self.downloaded),
        ] {
            if is_on {
                address += &format!("&{name}=1");
            }
        }
        let tag = crate::tags::format(&crate::tags::parse(&self.tag));
        for (name, text) in [("status", &self.status), ("source", &self.source), ("tag", &tag), ("q", &self.search)] {
            if !text.trim().is_empty() {
                address += &format!("&{name}={}", encode(text.trim()));
            }
        }
        address
    }

    /// The address of this view with one thing changed.
    pub fn with(&self, change: impl FnOnce(&mut Self)) -> String {
        let mut view = self.clone();
        change(&mut view);
        view.address()
    }

    pub fn is_filtered(&self) -> bool {
        self.favourite_filter()
            || self.unread
            || self.read
            || self.unstarted
            || self.downloaded
            || !self.status.is_empty()
            || !self.source.is_empty()
            || !self.tag.is_empty()
    }

    pub fn clear_filters(&mut self) {
        *self = Self { category: self.category, sort: self.sort, search: std::mem::take(&mut self.search), ..Self::default() };
    }

    /// The favourites filter, when favourites are on.
    pub fn favourite_filter(&self) -> bool {
        self.favourite && crate::favourites::is_on()
    }

    /// The category and filters. The search is separate, because the browser repeats it while typing.
    pub fn admits(&self, card: &Card) -> bool {
        self.category.is_none_or(|id| card.is_in(id))
            && (!self.favourite_filter() || card.is_favourite())
            && (!self.unread || card.unread_count > 0)
            && (!self.read || card.unread_count == 0)
            && (!self.unstarted || card.last_read_chapter.is_none())
            && (!self.downloaded || card.download_count > 0)
            && (self.status.is_empty() || status(&card.status) == self.status)
            && (self.source.is_empty() || card.source_name() == self.source)
            && crate::tags::parse(&self.tag).iter().all(|(tag, keep)| crate::tags::has(card, tag) == *keep)
    }

    /// Off, then only titles with this tag, then without it, then off again.
    pub fn cycled_tag(&self, tag: &str) -> String {
        self.with_tag(
            tag,
            match self.tag_state(tag) {
                None => Some(true),
                Some(true) => Some(false),
                Some(false) => None,
            },
        )
    }

    /// The address with this tag kept, left out, or not asked for.
    pub fn with_tag(&self, tag: &str, state: Option<bool>) -> String {
        let mut tags = crate::tags::parse(&self.tag);
        tags.retain(|(t, _)| t != tag);
        tags.extend(state.map(|keep| (tag.to_string(), keep)));
        self.with(|v| v.tag = crate::tags::format(&tags))
    }

    pub fn tag_state(&self, tag: &str) -> Option<bool> {
        crate::tags::parse(&self.tag).into_iter().find(|(t, _)| t == tag).map(|(_, keep)| keep)
    }

    /// The search is in the title, or in the note of one's own.
    pub fn matches(&self, card: &Card) -> bool {
        crate::search::is_match(&card.title, &self.search, true)
            || card.note().is_some_and(|note| crate::search::is_match(note, &self.search, true))
    }
}

/// A title's publishing status in the reader's language: as shown, and as the status filter holds it.
pub fn status(raw: &str) -> String {
    crate::i18n::text_of(match raw {
        "ONGOING" => "status-ongoing",                             // not text
        "COMPLETED" | "PUBLISHING_FINISHED" => "status-completed", // not text
        "ON_HIATUS" => "status-hiatus",                            // not text
        "CANCELLED" => "status-cancelled",                         // not text
        "LICENSED" => "status-licensed",                           // not text
        _ => "status-unknown",
    })
}

/// Values for a filter menu, with how many titles have each. `others` is the view without that
/// filter, so every choice finds something.
pub fn choices<'a, T: AsRef<str> + PartialEq>(cards: &'a [Card], others: &View, value: impl Fn(&'a Card) -> T) -> Vec<(T, usize)> {
    let mut values: Vec<T> = cards.iter().filter(|card| others.admits(card)).map(value).filter(|v| !v.as_ref().is_empty()).collect();
    values.sort_unstable_by_key(|v| v.as_ref().to_lowercase());
    let mut counted: Vec<(T, usize)> = Vec::new();
    for value in values {
        match counted.last_mut() {
            Some((last, count)) if *last == value => *count += 1,
            _ => counted.push((value, 1)),
        }
    }
    counted
}

pub fn encode(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub struct Covers {
    dir: PathBuf,
    /// Covers of new titles come from the sources, so ask for a few at a time.
    fetching: Semaphore,
}

impl Covers {
    pub fn new(dir: PathBuf) -> Self {
        // Without it covers are fetched each time rather than kept.
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("cover folder {}: {e}", dir.display());
        }
        Self { dir, fetching: Semaphore::new(8) }
    }

    pub async fn get(&self, api: &Suwayomi, manga: i64) -> Res<(String, Vec<u8>)> {
        let file = self.dir.join(format!("{manga}.jpg"));
        if let Ok(bytes) = tokio::fs::read(&file).await {
            return Ok((SMALL_COVER.into(), bytes));
        }
        let (mime, original) = {
            let _slot = self.fetching.acquire().await.map_err(|e| e.to_string())?;
            api.bytes(&api.thumbnail_url(manga).await?).await?
        };
        let copy = original.clone();
        let Ok(small) = crate::decode::in_turn(move || shrink(&copy)).await? else {
            // A format we cannot read, such as AVIF. The browser probably can.
            return Ok((mime, original.to_vec()));
        };
        let partial = file.with_extension("part");
        tokio::fs::write(&partial, &small).await.map_err(|e| e.to_string())?;
        tokio::fs::rename(&partial, &file).await.map_err(|e| e.to_string())?;
        Ok((SMALL_COVER.into(), small))
    }

    /// Forgets the small cover of one title, so the next visit makes it again.
    pub async fn forget(&self, manga: i64) -> Res<()> {
        match tokio::fs::remove_file(self.dir.join(format!("{manga}.jpg"))).await {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }

    /// Forgets every small cover; they are made again as titles are seen. Returns how many.
    pub async fn forget_all(&self) -> Res<usize> {
        let mut gone = 0;
        let mut entries = tokio::fs::read_dir(&self.dir).await.map_err(|e| e.to_string())?;
        while let Some(entry) = entries.next_entry().await.map_err(|e| e.to_string())? {
            let path = entry.path();
            if path.extension().is_some_and(|x| x == "jpg" || x == "part") {
                tokio::fs::remove_file(&path).await.map_err(|e| e.to_string())?;
                gone += 1;
            }
        }
        Ok(gone)
    }

    /// How many small covers are kept, and the space they take.
    pub fn space(&self) -> (usize, u64) {
        let files = std::fs::read_dir(&self.dir).into_iter().flatten().flatten();
        let sizes = files.filter(|f| f.path().extension().is_some_and(|x| x == "jpg")).filter_map(|f| f.metadata().ok()).map(|m| m.len());
        sizes.fold((0, 0), |(count, total), size| (count + 1, total + size))
    }
}

fn shrink(original: &[u8]) -> Res<Vec<u8>> {
    let cover = crate::decode::open(original)?;
    let small = crate::decode::resize(&cover, COVER_WIDTH, COVER_HEIGHT)?;
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80).encode_image(&small).map_err(|e| e.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::Nodes;

    fn card(title: &str, unread: i64) -> Card {
        Card {
            id: 0,
            title: title.into(),
            author: None,
            unread_count: unread,
            download_count: 0,
            last_read_chapter: None,
            in_library_at: "0".into(),
            categories: Nodes { nodes: vec![] },
            status: "ONGOING".into(),
            source: None,
            genre: vec![],
            meta: vec![],
        }
    }

    #[test]
    fn equal_entries_stay_in_title_order() {
        let mut cards = [card("b", 1), card("A", 1), card("c", 5)];
        Sort::Unread.apply(&mut cards);
        assert_eq!(cards.iter().map(|c| c.title.as_str()).collect::<String>(), "cAb");
    }

    #[test]
    fn links_keep_the_whole_view() {
        let view = View { category: Some(3), sort: Sort::Title, search: " a&b é ".into(), unread: true, ..View::default() };
        assert_eq!(view.address(), "/?sort=title&cat=3&unread=1&q=a%26b%20%C3%A9");
        assert_eq!(view.with(View::clear_filters), "/?sort=title&cat=3&q=a%26b%20%C3%A9");
        assert_eq!(view.with(|v| v.category = None), "/?sort=title&unread=1&q=a%26b%20%C3%A9");
    }

    #[test]
    fn tags_are_kept_in_the_address_and_filter() {
        let mut action = card("a", 1);
        action.genre = vec!["Action".into(), "Romance".into()];
        let mut calm = card("b", 1);
        calm.genre = vec!["Slice of Life".into()];
        let cards = [action, calm, card("none", 1)];
        let shown = |tag: &str| {
            cards.iter().filter(|c| View { tag: tag.into(), ..View::default() }.admits(c)).map(|c| c.title.as_str()).collect::<Vec<_>>()
        };
        assert_eq!(shown("action"), ["a"]);
        assert_eq!(shown("-romance"), ["b", "none"]);
        assert_eq!(shown("action,-romance"), [""; 0]);
        let view = View { tag: "Sci-Fi".into(), ..View::default() };
        assert_eq!(view.address(), "/?sort=recent&tag=sci%20fi");
        assert_eq!(view.cycled_tag("sci fi"), "/?sort=recent&tag=%2Dsci%20fi");
    }

    #[test]
    fn filters_combine() {
        let mut saved = card("saved", 2);
        saved.download_count = 1;
        let cards = [card("finished", 0), card("waiting", 3), saved];
        let shown = |view: View| cards.iter().filter(|c| view.admits(c)).map(|c| c.title.as_str()).collect::<Vec<_>>();
        assert_eq!(shown(View { unread: true, ..View::default() }), ["waiting", "saved"]);
        assert_eq!(shown(View { unread: true, downloaded: true, ..View::default() }), ["saved"]);
        assert_eq!(shown(View { read: true, ..View::default() }), ["finished"]);
        assert_eq!(shown(View { status: "Completed".into(), ..View::default() }), [""; 0]);
    }

    #[test]
    fn menus_only_offer_what_the_other_filters_leave() {
        let mut done = card("done", 0);
        done.status = "COMPLETED".into();
        let cards = [card("a", 1), card("b", 2), done];
        let statuses = |view: View| choices(&cards, &view, |c| status(&c.status));
        assert_eq!(statuses(View::default()), [("Completed".to_string(), 1), ("Ongoing".to_string(), 2)]);
        assert_eq!(statuses(View { unread: true, ..View::default() }), [("Ongoing".to_string(), 2)]);
    }

    #[tokio::test]
    async fn kept_covers_are_counted_and_forgotten() {
        let dir = std::env::temp_dir().join(format!("mangarove-covers-{}", std::process::id()));
        let covers = Covers::new(dir.clone());
        for (name, size) in [("1.jpg", 100), ("2.jpg", 50), ("notes.txt", 10)] {
            std::fs::write(dir.join(name), vec![0u8; size]).unwrap();
        }
        assert_eq!(covers.space(), (2, 150));
        covers.forget(1).await.unwrap();
        covers.forget(1).await.unwrap(); // gone already is fine
        assert_eq!(covers.space(), (1, 50));
        assert_eq!(covers.forget_all().await.unwrap(), 1);
        assert_eq!(covers.space(), (0, 0));
        assert!(dir.join("notes.txt").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn covers_come_out_small_and_unreadable_ones_fail() {
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(900, 1200).write_to(&mut png, image::ImageFormat::Png).unwrap();
        let size = imagesize::blob_size(&shrink(png.get_ref()).unwrap()).unwrap();
        assert_eq!((size.width, size.height), (320, 480));
        assert!(shrink(b"not an image").is_err());
    }
}
