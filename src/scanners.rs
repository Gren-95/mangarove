//! Komga and Kavita, when they read Suwayomi's downloads too: asked to scan as soon as chapters
//! are downloaded or deleted, instead of at their next scheduled scan.
//!
//! Set on the server only, with an address and an API key each (`KOMGA_URL`, `KOMGA_API_KEY`,
//! `KAVITA_URL`, `KAVITA_API_KEY`), and optionally which libraries (`KOMGA_LIBRARIES`,
//! `KAVITA_LIBRARIES`: names or ids, comma separated; all when empty). The key never shows on a
//! page or in the log. A change in the number of downloaded chapters starts it; one scan follows
//! once the number holds still, so a batch of downloads asks only once.
//!
//! With "Mark chapters read there too" on, chapters read in Mangarove are marked read there as
//! well. They wait in a file (`read-sync.json`) until each server has them, so nothing is lost
//! while one is away. A chapter is found by its file: the title's folder and the chapter's file
//! name, as Suwayomi writes them. Chapters without a file are left out; downloaded ones that a
//! server does not show yet wait for its next scan, a week at most.
use crate::app::App;
use crate::locked::Locked;
use crate::suwayomi::Res;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long a downloaded chapter waits to show up in a server before it is let go.
const KEEP: i64 = 7 * 24 * 3600;
/// So that reading several chapters in a row sends them together.
const GATHER: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Komga,
    Kavita,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Komga => "Komga",
            Kind::Kavita => "Kavita",
        }
    }
}

pub struct Server {
    pub kind: Kind,
    url: String,
    key: String,
    /// Library names or ids to scan; all when empty.
    pub only: Vec<String>,
    /// When a scan was last asked for, and how it went.
    last: Mutex<Option<(i64, Result<(), String>)>>,
    /// When chapters were last marked read there, and how many, or why not.
    marked: Mutex<Option<(i64, Result<usize, String>)>>,
}

/// A chapter read in Mangarove, until every server has it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Waiting {
    chapter: i64,
    since: i64,
    /// The servers that still need it, by name.
    left: Vec<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Queue {
    #[serde(default)]
    waiting: Vec<Waiting>,
}

/// What Suwayomi knows of a chapter waiting to be sent.
#[derive(Debug)]
struct Wanted {
    id: i64,
    /// The title's folder and the chapter's file name, before Suwayomi makes them safe.
    title: String,
    file: String,
    is_read: bool,
    is_downloaded: bool,
}

pub struct Scanners {
    pub servers: Vec<Server>,
    http: reqwest::Client,
    /// Between two looks at the number of downloaded chapters.
    every: Duration,
    file: PathBuf,
    queue: Mutex<Vec<Waiting>>,
    wake: tokio::sync::Notify,
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// "Manga, 3" as a list of names or ids.
fn list(text: &str) -> Vec<String> {
    text.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}

/// A name with only its letters and digits, in lower case: how a file name and the name it was
/// made from are compared, whatever characters Suwayomi had to replace.
fn plain(text: &str) -> String {
    text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The file name Suwayomi gives a chapter, before it is made safe: the group first when there is one.
fn file_name(name: &str, group: Option<&str>) -> String {
    match group.map(str::trim).filter(|g| !g.is_empty()) {
        Some(group) => format!("{group}_{name}"),
        None => name.to_string(),
    }
}

/// Whether a path in Komga or Kavita is the file of this chapter: `.../<title>/<file>.cbz`.
fn is_file_of(path: &str, title: &str, file: &str) -> bool {
    let mut parts = path.rsplit(['/', '\\']);
    let name = parts.next().unwrap_or("");
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let folder = parts.next().unwrap_or("");
    let wanted = plain(file);
    !wanted.is_empty() && plain(stem) == wanted && plain(folder) == plain(title)
}

/// Whether a library is one of those asked for: by id or by name, case left aside.
fn chosen(only: &[String], id: &str, name: &str) -> bool {
    only.is_empty() || only.iter().any(|wanted| wanted == id || wanted.eq_ignore_ascii_case(name))
}

impl Scanners {
    pub fn new(setting: impl Fn(&str) -> String, every: Duration, file: PathBuf) -> Self {
        let mut servers = Vec::new();
        for (kind, prefix) in [(Kind::Komga, "KOMGA"), (Kind::Kavita, "KAVITA")] {
            let url = setting(&format!("{prefix}_URL")).trim().trim_end_matches('/').to_string();
            let key = setting(&format!("{prefix}_API_KEY")).trim().to_string();
            if url.starts_with("http") && !key.is_empty() {
                servers.push(Server {
                    kind,
                    url,
                    key,
                    only: list(&setting(&format!("{prefix}_LIBRARIES"))),
                    last: Mutex::new(None),
                    marked: Mutex::new(None),
                });
            } else if !url.is_empty() || !key.is_empty() {
                eprintln!("{}: both {prefix}_URL (http or https) and {prefix}_API_KEY are needed", kind.name());
            }
        }
        let http = crate::http_client(reqwest::Client::builder().timeout(Duration::from_secs(20)));
        let queue: Queue = crate::store::read(&file, &crate::store::PLAIN);
        Self { servers, http, every, file, queue: Mutex::new(queue.waiting), wake: tokio::sync::Notify::new() }
    }

    /// How the last scan went for a server: when, and its error if it failed.
    pub fn last(&self, server: &Server) -> Option<(i64, Result<(), String>)> {
        server.last.locked().clone()
    }

    /// Asks every server to scan; the results are kept for Settings.
    pub async fn scan(&self) {
        for server in &self.servers {
            let result = match server.kind {
                Kind::Komga => self.komga(server).await,
                Kind::Kavita => self.kavita(server).await,
            };
            if let Err(cause) = &result {
                eprintln!("{}: {cause}", server.kind.name());
            }
            *server.last.locked() = Some((now(), result));
        }
    }

    /// What a reply means, without the key or the address in it.
    async fn check(name: &str, reply: Result<reqwest::Response, reqwest::Error>) -> Res<reqwest::Response> {
        let reply = reply.map_err(|e| tr!("message-scanner-no-answer", server = name, why = e.without_url().to_string()))?;
        match reply.status().as_u16() {
            200..=299 => Ok(reply),
            401 | 403 => Err(tr!("message-scanner-key-refused", server = name)),
            code => Err(tr!("message-scanner-status", server = name, status = code.to_string())),
        }
    }

    async fn komga(&self, server: &Server) -> Res<()> {
        let get = self.http.get(format!("{}/api/v1/libraries", server.url)).header("X-API-Key", &server.key).send().await;
        let libraries: Value =
            Self::check("Komga", get).await?.json().await.map_err(|_| tr!("message-scanner-unexpected", server = "Komga"))?;
        let ids: Vec<String> = libraries
            .as_array()
            .into_iter()
            .flatten()
            .filter(|l| chosen(&server.only, l["id"].as_str().unwrap_or(""), l["name"].as_str().unwrap_or("")))
            .filter_map(|l| l["id"].as_str().map(str::to_string))
            .collect();
        if ids.is_empty() {
            return Err(tr!("message-scanner-no-library", server = "Komga"));
        }
        for id in ids {
            let scan = self.http.post(format!("{}/api/v1/libraries/{id}/scan", server.url)).header("X-API-Key", &server.key).send().await;
            Self::check("Komga", scan).await?;
        }
        Ok(())
    }

    async fn kavita_token(&self, server: &Server) -> Res<String> {
        let address = reqwest::Url::parse_with_params(
            &format!("{}/api/Plugin/authenticate", server.url),
            &[("apiKey", server.key.as_str()), ("pluginName", "Mangarove")],
        )
        .map_err(|_| "KAVITA_URL is not an address".to_string())?;
        let login = self.http.post(address).send().await;
        let user: Value =
            Self::check("Kavita", login).await?.json().await.map_err(|_| tr!("message-scanner-unexpected", server = "Kavita"))?;
        Ok(user["token"]
            .as_str()
            .filter(|t| !t.is_empty())
            .ok_or_else(|| tr!("message-scanner-unexpected", server = "Kavita"))?
            .to_string())
    }

    async fn kavita(&self, server: &Server) -> Res<()> {
        let token = self.kavita_token(server).await?;
        if server.only.is_empty() {
            let scan = self.http.post(format!("{}/api/Library/scan-all", server.url)).bearer_auth(&token).send().await;
            return Self::check("Kavita", scan).await.map(drop);
        }
        let get = self.http.get(format!("{}/api/Library/libraries", server.url)).bearer_auth(&token).send().await;
        let libraries: Value =
            Self::check("Kavita", get).await?.json().await.map_err(|_| tr!("message-scanner-unexpected", server = "Kavita"))?;
        let ids: Vec<i64> = libraries
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| Some((l["id"].as_i64()?, l["name"].as_str().unwrap_or(""))))
            .filter(|(id, name)| chosen(&server.only, &id.to_string(), name))
            .map(|(id, _)| id)
            .collect();
        if ids.is_empty() {
            return Err(tr!("message-scanner-no-library", server = "Kavita"));
        }
        for id in ids {
            let scan = self.http.post(format!("{}/api/Library/scan?libraryId={id}", server.url)).bearer_auth(&token).send().await;
            Self::check("Kavita", scan).await?;
        }
        Ok(())
    }

    /// How chapters were last marked read on a server: when, and how many or why not.
    pub fn marked(&self, server: &Server) -> Option<(i64, Result<usize, String>)> {
        server.marked.locked().clone()
    }

    /// Chapters read in Mangarove that a server does not have yet.
    pub fn waiting(&self, server: &Server) -> usize {
        self.queue.locked().iter().filter(|w| w.left.iter().any(|name| name == server.kind.name())).count()
    }

    fn save(&self, waiting: &[Waiting]) {
        if let Err(cause) = crate::store::write(&self.file, &json!({ "waiting": waiting })) {
            eprintln!("read-sync.json: {cause}");
        }
    }

    /// Chapters just read in Mangarove, to be marked read on every server.
    pub fn read(&self, chapters: &[i64]) {
        if self.servers.is_empty() || chapters.is_empty() {
            return;
        }
        let names: Vec<String> = self.servers.iter().map(|s| s.kind.name().to_string()).collect();
        let mut queue = self.queue.locked();
        for &chapter in chapters {
            match queue.iter_mut().find(|w| w.chapter == chapter) {
                Some(found) => found.left = names.clone(),
                None => queue.push(Waiting { chapter, since: now(), left: names.clone() }),
            }
        }
        self.save(&queue);
        drop(queue);
        self.wake.notify_one();
    }

    /// Sends what waits, soon after something is read and again now and then for what could not go.
    pub async fn send(app: Arc<App>) {
        let scanners = &app.scanners;
        if scanners.servers.is_empty() {
            return;
        }
        loop {
            let _ = tokio::time::timeout(scanners.every, scanners.wake.notified()).await;
            tokio::time::sleep(GATHER).await;
            if scanners.queue.locked().is_empty() {
                continue;
            }
            scanners.send_waiting(&app).await;
        }
    }

    async fn send_waiting(&self, app: &App) {
        let ids: Vec<i64> = self.queue.locked().iter().map(|w| w.chapter).collect();
        let Ok(found) = app.api.chapter_files(&ids).await else { return };
        let wanted: Vec<Wanted> = found
            .iter()
            .filter_map(|n| {
                Some(Wanted {
                    id: n["id"].as_i64()?,
                    title: n["manga"]["title"].as_str()?.to_string(),
                    file: file_name(n["name"].as_str()?, n["scanlator"].as_str()),
                    is_read: n["isRead"].as_bool().unwrap_or(false),
                    is_downloaded: n["isDownloaded"].as_bool().unwrap_or(false),
                })
            })
            .collect();
        // Gone, unread again or without a file: nothing to send.
        let sendable: Vec<&Wanted> = wanted.iter().filter(|w| w.is_read && w.is_downloaded).collect();
        let mut done: Vec<(Kind, i64)> = Vec::new();
        for server in &self.servers {
            let name = server.kind.name();
            let mine: Vec<&Wanted> = {
                let queue = self.queue.locked();
                sendable.iter().copied().filter(|w| queue.iter().any(|q| q.chapter == w.id && q.left.iter().any(|l| l == name))).collect()
            };
            if mine.is_empty() {
                continue;
            }
            let result = match server.kind {
                Kind::Komga => self.komga_read(server, &mine).await,
                Kind::Kavita => self.kavita_read(server, &mine).await,
            };
            match &result {
                Ok(marked) => done.extend(marked.iter().map(|id| (server.kind, *id))),
                Err(cause) => eprintln!("{name}: {cause}"),
            }
            *server.marked.locked() = Some((now(), result.map(|marked| marked.len())));
        }
        let mut queue = self.queue.locked();
        let before = queue.clone();
        let old = now() - KEEP;
        queue.retain_mut(|w| {
            let Some(known) = wanted.iter().find(|k| k.id == w.chapter) else { return !ids.contains(&w.chapter) };
            if !known.is_read || !known.is_downloaded || w.since < old {
                return false;
            }
            w.left.retain(|name| !done.iter().any(|(kind, id)| *id == w.chapter && kind.name() == name));
            !w.left.is_empty()
        });
        if *queue != before {
            self.save(&queue);
        }
    }

    /// The titles of these chapters, each once.
    fn titles<'a>(chapters: &[&'a Wanted]) -> Vec<&'a str> {
        let mut titles: Vec<&str> = chapters.iter().map(|w| w.title.as_str()).collect();
        titles.sort_unstable();
        titles.dedup();
        titles
    }

    /// Marks chapters read in Komga: each title's series found by name, its books by file.
    /// Gives the chapters marked, or already read there.
    async fn komga_read(&self, server: &Server, chapters: &[&Wanted]) -> Res<Vec<i64>> {
        let json = |e: reqwest::Error| tr!("message-scanner-unexpected-because", server = "Komga", why = e.without_url().to_string());
        let mut marked = Vec::new();
        for title in Self::titles(chapters) {
            let search =
                reqwest::Url::parse_with_params(&format!("{}/api/v1/series", server.url), &[("search", title), ("unpaged", "true")])
                    .map_err(|_| "KOMGA_URL is not an address".to_string())?;
            let get = self.http.get(search).header("X-API-Key", &server.key).send().await;
            let series: Value = Self::check("Komga", get).await?.json().await.map_err(json)?;
            for id in series["content"].as_array().into_iter().flatten().filter_map(|s| s["id"].as_str()) {
                let get = self
                    .http
                    .get(format!("{}/api/v1/series/{id}/books?unpaged=true", server.url))
                    .header("X-API-Key", &server.key)
                    .send()
                    .await;
                let books: Value = Self::check("Komga", get).await?.json().await.map_err(json)?;
                for book in books["content"].as_array().into_iter().flatten() {
                    let (Some(book_id), Some(path)) = (book["id"].as_str(), book["url"].as_str()) else { continue };
                    let Some(chapter) = chapters.iter().find(|w| w.title == title && is_file_of(path, &w.title, &w.file)) else { continue };
                    if book["readProgress"]["completed"].as_bool() != Some(true) {
                        let patch = self
                            .http
                            .patch(format!("{}/api/v1/books/{book_id}/read-progress", server.url))
                            .header("X-API-Key", &server.key)
                            .json(&json!({ "completed": true }))
                            .send()
                            .await;
                        Self::check("Komga", patch).await?;
                    }
                    marked.push(chapter.id);
                }
            }
        }
        Ok(marked)
    }

    /// Marks chapters read in Kavita: each title's series found by a search, its chapters by file.
    async fn kavita_read(&self, server: &Server, chapters: &[&Wanted]) -> Res<Vec<i64>> {
        let json = |e: reqwest::Error| tr!("message-scanner-unexpected-because", server = "Kavita", why = e.without_url().to_string());
        let token = self.kavita_token(server).await?;
        let mut marked = Vec::new();
        for title in Self::titles(chapters) {
            let search = reqwest::Url::parse_with_params(
                &format!("{}/api/Search/search", server.url),
                &[("queryString", title), ("includeChapterAndFiles", "false")],
            )
            .map_err(|_| "KAVITA_URL is not an address".to_string())?;
            let get = self.http.get(search).bearer_auth(&token).send().await;
            let found: Value = Self::check("Kavita", get).await?.json().await.map_err(json)?;
            for series in found["series"].as_array().into_iter().flatten().filter_map(|s| s["seriesId"].as_i64()) {
                let get = self.http.get(format!("{}/api/Series/volumes?seriesId={series}", server.url)).bearer_auth(&token).send().await;
                let volumes: Value = Self::check("Kavita", get).await?.json().await.map_err(json)?;
                let mut ids = Vec::new();
                for chapter in volumes.as_array().into_iter().flatten().flat_map(|v| v["chapters"].as_array().into_iter().flatten()) {
                    let Some(id) = chapter["id"].as_i64() else { continue };
                    let paths = chapter["files"].as_array().into_iter().flatten().filter_map(|f| f["filePath"].as_str());
                    let mut matched = None;
                    for path in paths {
                        matched = matched.or_else(|| chapters.iter().find(|w| w.title == title && is_file_of(path, &w.title, &w.file)));
                    }
                    if let Some(wanted) = matched {
                        ids.push(id);
                        marked.push(wanted.id);
                    }
                }
                if !ids.is_empty() {
                    let post = self
                        .http
                        .post(format!("{}/api/Reader/mark-multiple-read", server.url))
                        .bearer_auth(&token)
                        .json(&json!({ "seriesId": series, "volumeIds": [], "chapterIds": ids }))
                        .send()
                        .await;
                    Self::check("Kavita", post).await?;
                }
            }
        }
        Ok(marked)
    }

    /// Looks at the number of downloaded chapters now and then; after it changed and then held
    /// still for one look, asks for one scan.
    pub async fn watch(app: Arc<App>) {
        let scanners = &app.scanners;
        if scanners.servers.is_empty() {
            return;
        }
        let mut last: Option<i64> = None;
        let mut changed = false;
        loop {
            tokio::time::sleep(scanners.every).await;
            let Ok(count) = app.api.downloaded_count().await else { continue };
            match last {
                Some(before) if before != count => changed = true,
                Some(_) if changed => {
                    changed = false;
                    scanners.scan().await;
                }
                _ => {}
            }
            last = Some(count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_an_address_and_a_key_are_needed() {
        let given = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| pairs.iter().find(|(n, _)| *n == name).map_or(String::new(), |(_, v)| v.to_string())
        };
        let set = Scanners::new(
            given(&[("KOMGA_URL", "http://komga:25600/"), ("KOMGA_API_KEY", "k"), ("KAVITA_URL", "http://kavita:5000")]),
            Duration::from_secs(1),
            std::env::temp_dir().join("mangarove-no-read-sync.json"),
        );
        assert_eq!(set.servers.iter().map(|s| (s.kind, s.url.as_str())).collect::<Vec<_>>(), [(Kind::Komga, "http://komga:25600")]);
        let none = Scanners::new(
            given(&[("KOMGA_URL", "komga:25600"), ("KOMGA_API_KEY", "k")]),
            Duration::from_secs(1),
            std::env::temp_dir().join("mangarove-no-read-sync.json"),
        );
        assert!(none.servers.is_empty());
    }

    #[test]
    fn libraries_are_chosen_by_name_or_id() {
        let only = list(" Manga, 3 ,");
        assert_eq!(only, ["Manga", "3"]);
        assert!(chosen(&only, "9", "manga") && chosen(&only, "3", "Comics") && !chosen(&only, "4", "Comics"));
        assert!(chosen(&[], "4", "Anything"));
    }

    #[test]
    fn a_chapter_is_found_by_its_folder_and_file() {
        let file = file_name("Ch. 12: The Return?", Some("Team Tide"));
        assert_eq!(file, "Team Tide_Ch. 12: The Return?");
        assert!(is_file_of("/data/mangas/Source (EN)/Night: Tide/Team Tide_Ch. 12_ The Return_.cbz", "Night: Tide", &file));
        assert!(is_file_of("D:\\manga\\Night_ Tide\\Team Tide_Ch. 12_ The Return_.cbz", "Night: Tide", &file));
        assert!(!is_file_of("/data/mangas/Source (EN)/Other/Team Tide_Ch. 12_ The Return_.cbz", "Night: Tide", &file));
        assert!(!is_file_of("/data/mangas/Source (EN)/Night_ Tide/Team Tide_Ch. 13.cbz", "Night: Tide", &file));
        assert_eq!(file_name("Chapter 3", Some(" ")), "Chapter 3");
        assert!(!is_file_of("/a/b/__.cbz", "b", "??"));
    }
}
