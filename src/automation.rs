//! Work the server does by itself: downloading ahead, cleaning up, and telling about new chapters.
use crate::library::View;
use crate::suwayomi::{next_index, Card, Chapter, Res, Update};
use crate::App;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::Mutex;

pub const AHEAD_CHOICES: [usize; 5] = [0, 2, 3, 5, 10];
const LOOK_EVERY: Duration = Duration::from_secs(120);
/// Telegram allows 4096 characters.
const MAX_MESSAGE: usize = 3500;

#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Config {
    /// Unread chapters to keep downloaded after the one being read.
    pub ahead: usize,
    /// Delete chapters that were downloaded ahead once they are read.
    pub clean: bool,
    pub notify: bool,
    /// Categories to tell about; empty means the whole library.
    pub categories: Vec<i64>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    config: Config,
    /// Chapters up to this time (seconds) have been told about.
    told: i64,
    /// Chapters downloaded by this server on its own. Only these are ever deleted again.
    downloaded: HashSet<i64>,
}

struct Telegram {
    http: reqwest::Client,
    token: String,
    chat: String,
}

pub struct Automation {
    file: PathBuf,
    saved: Mutex<Saved>,
    telegram: Option<Telegram>,
    /// Address of this site, for the link in messages.
    public_url: String,
}

impl Automation {
    pub fn new(file: PathBuf, token: String, chat: String, public_url: String) -> Self {
        let saved = match std::fs::read(&file) {
            // Starting with empty settings would forget which downloads are ours, so stop instead.
            Ok(text) => serde_json::from_slice(&text).expect("automation.json is damaged"),
            Err(_) => Saved::default(),
        };
        let telegram = (!token.is_empty() && !chat.is_empty()).then(|| Telegram { http: reqwest::Client::new(), token, chat });
        Self { file, saved: Mutex::new(saved), telegram, public_url }
    }

    pub fn has_telegram(&self) -> bool {
        self.telegram.is_some()
    }

    pub async fn config(&self) -> Config {
        self.saved.lock().await.config.clone()
    }

    pub async fn configure(&self, config: Config) -> Res<()> {
        let mut saved = self.saved.lock().await;
        if config.notify && !saved.config.notify {
            saved.told = now(); // only what arrives from here on
        }
        saved.config = config;
        self.write(&saved)
    }

    fn write(&self, saved: &Saved) -> Res<()> {
        let partial = self.file.with_extension("part");
        std::fs::write(&partial, serde_json::to_vec(saved).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        std::fs::rename(&partial, &self.file).map_err(|e| e.to_string())
    }

    /// Called while a chapter is being read.
    pub async fn reading(&self, app: &App, chapter: i64, is_finished: bool) -> Res<()> {
        let mut saved = self.saved.lock().await;
        let (ahead, clean) = (saved.config.ahead, saved.config.clean && is_finished);
        if ahead == 0 && !clean {
            return Ok(());
        }
        let manga = app.api.manga(app.api.manga_id_of(chapter).await?).await?;
        if !manga.in_library {
            return Ok(());
        }
        let wanted = to_download(&manga.chapters.nodes, chapter, ahead);
        if !wanted.is_empty() {
            app.api.download(&wanted).await?;
            saved.downloaded.extend(&wanted);
            self.write(&saved)?;
        }
        let finished = if clean { to_delete(&manga.chapters.nodes, chapter, &saved.downloaded) } else { Vec::new() };
        if !finished.is_empty() {
            app.api.delete_downloads(&finished).await?;
            saved.downloaded.retain(|id| !finished.contains(id));
            self.write(&saved)?;
        }
        Ok(())
    }

    pub async fn watch(app: Arc<App>) {
        loop {
            tokio::time::sleep(LOOK_EVERY).await;
            if let Err(cause) = app.automation.look(&app).await {
                eprintln!("new chapters: {cause}");
            }
        }
    }

    async fn look(&self, app: &App) -> Res<()> {
        let mut saved = self.saved.lock().await;
        // One message per check, so wait until a running check is done.
        if !saved.config.notify || self.telegram.is_none() || app.api.check().await?.is_running {
            return Ok(());
        }
        let updates = app.api.updates(0).await?.0;
        let Some(newest) = updates.iter().map(time_of).max().filter(|newest| *newest > saved.told) else { return Ok(()) };
        let cards = app.api.library().await?;
        if let Some(text) = message(&updates, &cards, &saved.config.categories, saved.told, &self.public_url) {
            self.send(&text).await?;
        }
        saved.told = newest;
        self.write(&saved)
    }

    pub async fn send(&self, text: &str) -> Res<()> {
        let telegram = self.telegram.as_ref().ok_or("Telegram is not set up")?;
        let body = serde_json::json!({ "chat_id": telegram.chat, "text": text, "disable_web_page_preview": true });
        let reply = telegram
            .http
            .post(format!("https://api.telegram.org/bot{}/sendMessage", telegram.token))
            .timeout(Duration::from_secs(20))
            .json(&body)
            .send()
            .await;
        // The address holds the token, so it must never end up in a log.
        reply.and_then(|r| r.error_for_status()).map(drop).map_err(|e| format!("Telegram: {}", e.without_url()))
    }
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

fn time_of(update: &Update) -> i64 {
    update.fetched_at.parse().unwrap_or(0)
}

fn to_download(chapters: &[Chapter], current: i64, ahead: usize) -> Vec<i64> {
    let Some(index) = chapters.iter().position(|c| c.id == current) else { return Vec::new() };
    std::iter::successors(next_index(chapters, index), |i| next_index(chapters, *i))
        .map(|i| &chapters[i])
        .filter(|c| !c.is_read)
        .take(ahead)
        .filter(|c| !c.is_downloaded)
        .map(|c| c.id)
        .collect()
}

/// Finished chapters from our own downloads. The current one stays, to allow a look back.
fn to_delete(chapters: &[Chapter], current: i64, ours: &HashSet<i64>) -> Vec<i64> {
    let is_done = |c: &&Chapter| c.is_read && c.is_downloaded && !c.is_bookmarked && c.id != current && ours.contains(&c.id);
    chapters.iter().filter(is_done).map(|c| c.id).collect()
}

fn message(updates: &[Update], cards: &[Card], categories: &[i64], told: i64, public_url: &str) -> Option<String> {
    let is_wanted = |manga: i64| {
        cards.iter().any(|card| {
            card.id == manga && (categories.is_empty() || categories.iter().any(|c| View { category: Some(*c), ..View::default() }.admits(card)))
        })
    };
    let mut titles: Vec<(i64, &str, Vec<&str>)> = Vec::new();
    for update in updates.iter().filter(|u| time_of(u) > told && !u.is_read && is_wanted(u.manga.id)) {
        match titles.iter_mut().find(|(id, ..)| *id == update.manga.id) {
            Some((.., names)) => names.push(&update.name),
            None => titles.push((update.manga.id, &update.manga.title, vec![&update.name])),
        }
    }
    if titles.is_empty() {
        return None;
    }
    let mut text = String::from("New chapters\n");
    for (i, (_, title, names)) in titles.iter().enumerate() {
        // The feed is newest first.
        let chapters = match names.as_slice() {
            [last, .., first] if names.len() > 3 => format!("{} chapters, {first} to {last}", names.len()),
            names => names.iter().rev().copied().collect::<Vec<_>>().join(", "),
        };
        let line: String = format!("\n{title}: {chapters}").chars().take(300).collect();
        if text.chars().count() + line.chars().count() > MAX_MESSAGE {
            text += &format!("\nand {} more titles", titles.len() - i);
            break;
        }
        text += &line;
    }
    if !public_url.is_empty() {
        text += &format!("\n\n{}/updates", public_url.trim_end_matches('/'));
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::{Id, Nodes, UpdateManga};

    fn chapter(id: i64, is_read: bool, is_downloaded: bool) -> Chapter {
        Chapter {
            id,
            name: String::new(),
            chapter_number: id as f64,
            source_order: id,
            is_read,
            is_downloaded,
            is_bookmarked: false,
            last_page_read: 0,
            scanlator: None,
        }
    }

    fn card(id: i64, category: i64) -> Card {
        Card {
            id,
            title: String::new(),
            unread_count: 1,
            download_count: 0,
            thumbnail_url: None,
            last_read_chapter: None,
            in_library_at: "0".into(),
            categories: Nodes { nodes: vec![Id { id: category }] },
            status: String::new(),
            source: None,
        }
    }

    fn update(manga: i64, name: &str, at: i64, is_read: bool) -> Update {
        let title = format!("Title {manga}");
        Update { id: at, name: name.into(), fetched_at: at.to_string(), is_read, last_page_read: 0, manga: UpdateManga { id: manga, title, in_library_at: "0".into() } }
    }

    #[test]
    fn keeps_the_next_unread_chapters_downloaded() {
        let list = [chapter(1, true, false), chapter(2, true, false), chapter(3, false, true), chapter(4, false, false), chapter(5, false, false)];
        assert_eq!(to_download(&list, 1, 2), [4]);
        assert_eq!(to_download(&list, 1, 3), [4, 5]);
        assert!(to_download(&list, 5, 3).is_empty());
        assert!(to_download(&list, 99, 3).is_empty());
    }

    #[test]
    fn deletes_only_its_own_finished_downloads() {
        let mut list = [chapter(1, true, true), chapter(2, true, true), chapter(3, true, true), chapter(4, true, true), chapter(5, false, true)];
        list[2].is_bookmarked = true;
        // 1 was downloaded by hand, 3 is bookmarked, 4 is being read, 5 is unread.
        assert_eq!(to_delete(&list, 4, &HashSet::from([2, 3, 4, 5])), [2]);
    }

    #[test]
    fn tells_only_what_is_new_unread_and_wanted() {
        let updates = [update(1, "Ch. 3", 30, false), update(1, "Ch. 2", 29, false), update(2, "Ch. 9", 28, false), update(1, "Ch. 1", 27, true), update(1, "Ch. 0", 10, false)];
        let cards = [card(1, 5), card(2, 6)];
        assert_eq!(message(&updates, &cards, &[5], 20, "https://x/").unwrap(), "New chapters\n\nTitle 1: Ch. 2, Ch. 3\n\nhttps://x/updates");
        assert!(message(&updates, &cards, &[], 20, "").unwrap().contains("Title 2: Ch. 9"));
        assert_eq!(message(&updates, &cards, &[5], 30, ""), None);
    }

    #[test]
    fn long_lists_fit_in_one_message() {
        let updates: Vec<_> = (0..200).map(|i| update(i, &"x".repeat(400), 50, false)).collect();
        let cards: Vec<_> = (0..200).map(|i| card(i, 5)).collect();
        let text = message(&updates, &cards, &[], 0, "https://x").unwrap();
        assert!(text.chars().count() < 4096 && text.contains("more titles"));
    }
}
