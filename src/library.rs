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
        (Sort::Unread, "unread", "Unread"),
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
#[derive(Default)]
pub struct View {
    pub category: Option<i64>,
    pub sort: Sort,
    pub search: String,
}

impl View {
    pub fn link(&self, category: Option<i64>, sort: Sort) -> String {
        let mut address = format!("/?sort={}", sort.key());
        if let Some(id) = category {
            address += &format!("&cat={id}");
        }
        if !self.search.trim().is_empty() {
            address += &format!("&q={}", encode(self.search.trim()));
        }
        address
    }

    /// Every word must appear somewhere in the title. Keep in step with web/app.js.
    pub fn matches(&self, title: &str) -> bool {
        let title = title.to_lowercase();
        self.search.to_lowercase().split_whitespace().all(|word| title.contains(word))
    }
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

pub struct Covers {
    dir: PathBuf,
    /// Resizing is CPU work; two at a time keeps the rest of the server responsive.
    slots: Semaphore,
}

impl Covers {
    pub fn new(dir: PathBuf) -> Self {
        std::fs::create_dir_all(&dir).expect("cover directory");
        Self { dir, slots: Semaphore::new(2) }
    }

    pub async fn get(&self, api: &Suwayomi, manga: i64) -> Res<Vec<u8>> {
        let file = self.dir.join(format!("{manga}.jpg"));
        if let Ok(bytes) = tokio::fs::read(&file).await {
            return Ok(bytes);
        }
        let _slot = self.slots.acquire().await.map_err(|e| e.to_string())?;
        let (_, original) = api.bytes(&api.thumbnail_url(manga).await?).await?;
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
        let view = View { category: Some(3), sort: Sort::Title, search: " a&b é ".into() };
        assert_eq!(view.link(view.category, view.sort), "/?sort=title&cat=3&q=a%26b%20%C3%A9");
        assert_eq!(view.link(None, Sort::Added), "/?sort=added&q=a%26b%20%C3%A9");
    }

    #[test]
    fn search_needs_every_word_in_any_order() {
        let view = View { category: None, sort: Sort::Recent, search: "Titan  attack".into() };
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
