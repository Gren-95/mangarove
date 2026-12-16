//! Library sorting and small cover thumbnails.
use crate::suwayomi::{Card, Res, Suwayomi};
use serde::Deserialize;
use std::{cmp::Reverse, path::PathBuf};
use tokio::sync::Semaphore;

const COVER_WIDTH: u32 = 320;
const COVER_HEIGHT: u32 = 480;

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
    pub const ALL: [(Sort, &'static str, &'static str); 4] = [
        (Sort::Recent, "recent", "Last read"),
        (Sort::Unread, "unread", "Most unread"),
        (Sort::Added, "added", "Added"),
        (Sort::Title, "title", "Title"),
    ];

    fn key(self) -> &'static str {
        Self::ALL.iter().find(|(sort, ..)| *sort == self).map_or("recent", |(_, key, _)| key)
    }

    pub fn apply(self, cards: &mut [Card]) {
        let number = |text: &str| text.parse::<i64>().unwrap_or(0);
        cards.sort_by_cached_key(|c| c.title.to_lowercase());
        match self {
            Sort::Recent => cards
                .sort_by_key(|c| Reverse(c.last_read_chapter.as_ref().map_or(0, |r| number(&r.last_read_at)))),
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
    #[serde(deserialize_with = "flag")]
    pub unstarted: bool,
    #[serde(deserialize_with = "flag")]
    pub downloaded: bool,
    pub status: String,
    pub source: String,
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
        for (name, is_on) in [("unread", self.unread), ("unstarted", self.unstarted), ("downloaded", self.downloaded)] {
            if is_on {
                address += &format!("&{name}=1");
            }
        }
        for (name, text) in [("status", &self.status), ("source", &self.source), ("q", &self.search)] {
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
        self.unread || self.unstarted || self.downloaded || !self.status.is_empty() || !self.source.is_empty()
    }

    pub fn clear_filters(&mut self) {
        *self = Self { category: self.category, sort: self.sort, search: std::mem::take(&mut self.search), ..Self::default() };
    }

    /// The category and filters. The search is separate, because the browser repeats it while typing.
    pub fn admits(&self, card: &Card) -> bool {
        self.category.is_none_or(|id| card.is_in(id))
            && (!self.unread || card.unread_count > 0)
            && (!self.unstarted || card.last_read_chapter.is_none())
            && (!self.downloaded || card.download_count > 0)
            && (self.status.is_empty() || status(&card.status) == self.status)
            && (self.source.is_empty() || card.source_name() == self.source)
    }

    /// Every word must appear somewhere in the title. Keep in step with web/app.js.
    pub fn matches(&self, title: &str) -> bool {
        let title = title.to_lowercase();
        self.search.to_lowercase().split_whitespace().all(|word| title.contains(word))
    }
}

pub fn status(raw: &str) -> &'static str {
    match raw {
        "ONGOING" => "Ongoing",
        "COMPLETED" | "PUBLISHING_FINISHED" => "Completed",
        "ON_HIATUS" => "On hiatus",
        "CANCELLED" => "Cancelled",
        "LICENSED" => "Licensed",
        _ => "Unknown status",
    }
}

/// Values for a filter menu. `others` is the view without that filter, so every choice finds something.
pub fn choices<'a>(cards: &'a [Card], others: &View, value: impl Fn(&'a Card) -> &'a str) -> Vec<&'a str> {
    let mut values: Vec<_> = cards.iter().filter(|card| others.admits(card)).map(value).filter(|v| !v.is_empty()).collect();
    values.sort_unstable_by_key(|v| v.to_lowercase());
    values.dedup();
    values
}

pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

pub struct Covers {
    dir: PathBuf,
    /// Covers of new titles come from the sources, so ask for a few at a time.
    fetching: Semaphore,
    /// Resizing is CPU work; two at a time keeps the rest of the server responsive.
    resizing: Semaphore,
}

impl Covers {
    pub fn new(dir: PathBuf) -> Self {
        std::fs::create_dir_all(&dir).expect("cover directory");
        Self { dir, fetching: Semaphore::new(8), resizing: Semaphore::new(2) }
    }

    pub async fn get(&self, api: &Suwayomi, manga: i64) -> Res<Vec<u8>> {
        let file = self.dir.join(format!("{manga}.jpg"));
        if let Ok(bytes) = tokio::fs::read(&file).await {
            return Ok(bytes);
        }
        let original = {
            let _slot = self.fetching.acquire().await.map_err(|e| e.to_string())?;
            api.bytes(&api.thumbnail_url(manga).await?).await?.1
        };
        let _slot = self.resizing.acquire().await.map_err(|e| e.to_string())?;
        let small = tokio::task::spawn_blocking(move || shrink(&original))
            .await
            .map_err(|e| e.to_string())??;
        let partial = file.with_extension("part");
        tokio::fs::write(&partial, &small).await.map_err(|e| e.to_string())?;
        tokio::fs::rename(&partial, &file).await.map_err(|e| e.to_string())?;
        Ok(small)
    }
}

fn shrink(original: &[u8]) -> Res<Vec<u8>> {
    let cover = image::load_from_memory(original).map_err(|e| e.to_string())?;
    let small = cover.resize_to_fill(COVER_WIDTH, COVER_HEIGHT, image::imageops::FilterType::Triangle).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80)
        .encode_image(&small)
        .map_err(|e| e.to_string())?;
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
            unread_count: unread,
            download_count: 0,
            thumbnail_url: None,
            last_read_chapter: None,
            in_library_at: "0".into(),
            categories: Nodes { nodes: vec![] },
            status: "ONGOING".into(),
            source: None,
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
    fn filters_combine() {
        let mut saved = card("saved", 2);
        saved.download_count = 1;
        let cards = [card("finished", 0), card("waiting", 3), saved];
        let shown = |view: View| cards.iter().filter(|c| view.admits(c)).map(|c| c.title.as_str()).collect::<Vec<_>>();
        assert_eq!(shown(View { unread: true, ..View::default() }), ["waiting", "saved"]);
        assert_eq!(shown(View { unread: true, downloaded: true, ..View::default() }), ["saved"]);
        assert_eq!(shown(View { status: "Completed".into(), ..View::default() }), [""; 0]);
    }

    #[test]
    fn menus_only_offer_what_the_other_filters_leave() {
        let mut done = card("done", 0);
        done.status = "COMPLETED".into();
        let cards = [card("a", 1), card("b", 2), done];
        let statuses = |view: View| choices(&cards, &view, |c| status(&c.status));
        assert_eq!(statuses(View::default()), ["Completed", "Ongoing"]);
        assert_eq!(statuses(View { unread: true, ..View::default() }), ["Ongoing"]);
    }

    #[test]
    fn search_needs_every_word_in_any_order() {
        let view = View { search: "Titan  attack".into(), ..View::default() };
        assert!(view.matches("Attack on Titan"));
        assert!(!view.matches("Attack"));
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
