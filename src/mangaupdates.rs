//! What MangaUpdates knows about a title: the newest chapter out anywhere, so a source that is
//! behind shows; which groups translate it; and its latest releases.
//!
//! It sends the names of titles to another company, so it is off until switched on, and even then
//! a title is only looked up when someone asks on its page. The public API needs no account.
//! A linked title is kept for weeks and fetched again in the background, one every few seconds,
//! with only its MangaUpdates number going out. Everything else works when MangaUpdates is down.
use crate::app::App;
use crate::locked::Locked;
use crate::suwayomi::{Meta, Res};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Where the MangaUpdates series of a manga is kept, in Suwayomi: its id, or 0 for "not there".
pub const META: &str = "mangarove_mangaupdates";
/// What is kept is fetched again after this, in the background or when the page is opened.
const FRESH: i64 = 2 * 86400;
/// Anything not fetched again for this long is forgotten, such as titles no longer linked.
const KEEP: i64 = 60 * 86400;
/// Between two fetches in the background.
const GAP: Duration = Duration::from_secs(5);
const CANDIDATES: usize = 6;
const GROUPS: usize = 8;
const RELEASES: usize = 5;
/// Kinds MangaUpdates lists that are not comics, so never the title being read.
const NOT_COMICS: [&str; 2] = ["Novel", "Artbook"]; // not text

/// The series linked to a manga: Some(0) when it is not on MangaUpdates, None when not looked up.
pub fn linked(meta: &[Meta]) -> Option<i64> {
    meta.iter().find(|m| m.key == META).and_then(|m| m.value.parse().ok())
}

pub fn linked_id(meta: &[Meta]) -> Option<i64> {
    linked(meta).filter(|id| *id > 0)
}

#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
pub struct Candidate {
    pub id: i64,
    pub name: String,
    /// The name the search matched, when it is another one of its names.
    pub matched: Option<String>,
    pub year: Option<String>,
    pub kind: Option<String>,
}

impl Candidate {
    fn from(result: &Value) -> Self {
        let record = &result["record"];
        let name = text(&record["title"]);
        let hit = text(&result["hit_title"]);
        Self {
            id: record["series_id"].as_i64().unwrap_or(0),
            matched: (!hit.is_empty() && plain(&hit) != plain(&name)).then_some(hit),
            name,
            year: Some(text(&record["year"])).filter(|y| !y.is_empty()),
            kind: Some(text(&record["type"])).filter(|k| !k.is_empty()),
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub name: String,
    pub url: String,
    pub active: bool,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
pub struct Release {
    pub chapter: String,
    pub groups: String,
    pub date: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Info {
    pub id: i64,
    pub url: String,
    pub name: String,
    /// The newest chapter MangaUpdates knows of.
    pub latest: Option<f64>,
    pub completed: bool,
    pub groups: Vec<Group>,
    pub releases: Vec<Release>,
}

fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// Only links to MangaUpdates itself.
fn own_link(url: String) -> String {
    if url.starts_with("https://www.mangaupdates.com/") {
        url
    } else {
        String::new()
    }
}

impl Info {
    fn from(series: &Value, groups: &Value) -> Self {
        let mut list: Vec<Group> = groups["group_list"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|g| Group { name: text(&g["name"]), url: own_link(text(&g["url"])), active: g["active"].as_bool().unwrap_or(false) })
            .filter(|g| !g.name.is_empty())
            .collect();
        list.sort_by_key(|g| !g.active); // the ones still at it first
        list.truncate(GROUPS);
        let releases = groups["release_list"]
            .as_array()
            .into_iter()
            .flatten()
            .take(RELEASES)
            .map(|r| Release {
                chapter: text(&r["chapter"]),
                groups: r["groups"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|g| text(&g["name"]))
                    .filter(|n| !n.is_empty())
                    .collect::<Vec<_>>()
                    .join(", "),
                date: text(&r["release_date"]),
            })
            .filter(|r| !r.chapter.is_empty())
            .collect();
        Self {
            id: series["series_id"].as_i64().unwrap_or(0),
            url: own_link(text(&series["url"])),
            name: text(&series["title"]),
            latest: series["latest_chapter"].as_f64().filter(|n| *n > 0.0),
            completed: series["completed"].as_bool().unwrap_or(false),
            groups: list,
            releases,
        }
    }

    /// How far behind a source is whose newest chapter is `newest`; None when it is not.
    pub fn behind(&self, newest: f64) -> Option<f64> {
        self.latest.map(|latest| latest.floor() - newest.floor()).filter(|gap| *gap >= 1.0)
    }
}

/// Names compared without case, spaces and punctuation.
fn plain(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The candidate that is clearly the title: the only one with exactly its name, as its title or
/// the other name the search matched.
pub fn clear_match(title: &str, candidates: &[Candidate]) -> Option<i64> {
    let wanted = plain(title);
    let exact: Vec<&Candidate> = candidates
        .iter()
        .filter(|c| !wanted.is_empty() && (plain(&c.name) == wanted || c.matched.as_deref().is_some_and(|m| plain(m) == wanted)))
        .collect();
    match exact.as_slice() {
        [only] => Some(only.id),
        _ => None,
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    version: u64,
    /// Series id: when it was fetched, and what.
    info: HashMap<i64, (i64, Info)>,
}

pub struct MangaUpdates {
    http: reqwest::Client,
    api: String,
    file: PathBuf,
    saved: Mutex<Saved>,
    wanted: Mutex<HashSet<i64>>,
    wake: tokio::sync::Notify,
    /// MangaUpdates asked to wait until then.
    paused: Mutex<i64>,
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

impl MangaUpdates {
    pub fn new(file: PathBuf, api: String) -> Self {
        let http = crate::http_client(reqwest::Client::builder().timeout(Duration::from_secs(15)));
        let saved = crate::store::read(&file, &crate::store::PLAIN);
        Self {
            http,
            api: api.trim_end_matches('/').to_string(),
            file,
            saved: Mutex::new(saved),
            wanted: Mutex::default(),
            wake: tokio::sync::Notify::new(),
            paused: Mutex::new(0),
        }
    }

    async fn ask(&self, path: &str, body: Option<Value>) -> Res<Value> {
        if now() < *self.paused.locked() {
            return Err("MangaUpdates asks to wait a moment".into());
        }
        let url = format!("{}{path}", self.api);
        let request = match body {
            Some(body) => self.http.post(url).json(&body),
            None => self.http.get(url),
        };
        let reply = request
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .await
            .map_err(|e| format!("MangaUpdates did not answer: {}", e.without_url()))?;
        let status = reply.status();
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let wait =
                reply.headers().get(reqwest::header::RETRY_AFTER).and_then(|v| v.to_str().ok()?.trim().parse::<i64>().ok()).unwrap_or(60);
            *self.paused.locked() = now() + wait.clamp(1, 3600);
            return Err("MangaUpdates asks to wait a moment".into());
        }
        if status == reqwest::StatusCode::NOT_FOUND {
            return Err("MangaUpdates: no such series".into());
        }
        if !status.is_success() {
            return Err(format!("MangaUpdates did not answer: status {}", status.as_u16()));
        }
        reply.json().await.map_err(|_| "MangaUpdates did not answer as expected".to_string())
    }

    fn save(&self, saved: &mut Saved) {
        let since = now() - KEEP;
        saved.info.retain(|_, (at, _)| *at > since);
        if let Err(cause) = crate::store::write(&self.file, &*saved) {
            eprintln!("mangaupdates: {cause}");
        }
    }

    /// Series called like `name`, comics only.
    pub async fn search(&self, name: &str) -> Res<Vec<Candidate>> {
        let answer = self.ask("/series/search", Some(json!({ "search": name, "perpage": CANDIDATES * 2 }))).await?;
        Ok(answer["results"]
            .as_array()
            .into_iter()
            .flatten()
            .map(Candidate::from)
            .filter(|c| c.id > 0 && !c.kind.as_deref().is_some_and(|k| NOT_COMICS.contains(&k)))
            .take(CANDIDATES)
            .collect())
    }

    /// Fetches a series and its groups now, and keeps them.
    pub async fn fetch(&self, id: i64) -> Res<Info> {
        let series = self.ask(&format!("/series/{id}"), None).await?;
        let groups = self.ask(&format!("/series/{id}/groups"), None).await?;
        let info = Info::from(&series, &groups);
        if info.id != id {
            return Err("MangaUpdates did not answer as expected".into());
        }
        self.wanted.locked().remove(&id);
        let mut saved = self.saved.locked();
        saved.info.insert(id, (now(), info.clone()));
        self.save(&mut saved);
        Ok(info)
    }

    /// What is kept for a series, however old; nothing is fetched.
    pub fn kept(&self, id: i64) -> Option<Info> {
        self.saved.locked().info.get(&id).map(|(_, info)| info.clone())
    }

    /// What is kept, or fetched now when nothing is. An older copy is better than none.
    pub async fn info(&self, id: i64) -> Res<Info> {
        match self.kept(id) {
            Some(info) => {
                self.want(id);
                Ok(info)
            }
            None => self.fetch(id).await,
        }
    }

    fn is_fresh(&self, id: i64) -> bool {
        self.saved.locked().info.get(&id).is_some_and(|(at, _)| now() - at < FRESH)
    }

    /// Asks the background to fetch a linked series soon, when what is kept is missing or old.
    pub fn want(&self, id: i64) {
        if id > 0 && !self.is_fresh(id) {
            self.wanted.locked().insert(id);
            self.wake.notify_one();
        }
    }

    /// Keeps linked series fresh, in the background: a few minutes after the start, every few
    /// hours, and when someone opens a title whose copy is old.
    pub async fn watch(app: Arc<App>) {
        let mut wait = Duration::from_secs(180);
        loop {
            tokio::select! { _ = app.mangaupdates.wake.notified() => {}, _ = tokio::time::sleep(wait) => {} }
            wait = Duration::from_secs(6 * 3600);
            app.mangaupdates.catch_up(&app).await;
        }
    }

    async fn catch_up(&self, app: &App) {
        let is_on = || async { app.automation.config().await.mangaupdates };
        if !is_on().await {
            self.wanted.locked().clear();
            return;
        }
        // Titles in private categories only when someone opens them.
        let private = app.privacy(&crate::settings::Settings::default()).await;
        let cards = app.cards().await.unwrap_or_default();
        let mut queue: Vec<i64> = cards.iter().filter(|c| !private.hides(c.id)).filter_map(|c| linked_id(&c.meta)).collect();
        queue.sort_unstable();
        queue.dedup();
        queue.retain(|id| !self.is_fresh(*id));
        loop {
            if !is_on().await {
                self.wanted.locked().clear();
                return;
            }
            let first = self.wanted.locked().iter().next().copied();
            let Some(id) = first.or_else(|| queue.pop()) else { return };
            self.wanted.locked().remove(&id);
            if self.is_fresh(id) {
                continue;
            }
            match self.fetch(id).await {
                Ok(_) => {}
                Err(cause) if cause.starts_with("MangaUpdates: ") => eprintln!("mangaupdates {id}: {cause}"),
                Err(cause) => {
                    eprintln!("mangaupdates: {cause}");
                    return;
                }
            }
            tokio::time::sleep(GAP).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(id: i64, name: &str, hit: &str, kind: &str) -> Value {
        json!({ "record": { "series_id": id, "title": name, "year": "2018", "type": kind }, "hit_title": hit })
    }

    #[test]
    fn a_clear_match_is_the_only_one_with_exactly_the_name() {
        let one = [
            Candidate::from(&found(1, "Solo Leveling", "Solo Leveling", "Manhwa")),
            Candidate::from(&found(2, "Solo Leveling: Ragnarok", "Solo Leveling : Ragnarok", "Manhwa")),
        ];
        assert_eq!(clear_match("solo leveling", &one), Some(1));
        // Matched on another of its names.
        let other = [Candidate::from(&found(3, "Ore dake Level Up na Ken", "Only I Level Up", "Manhwa"))];
        assert_eq!(other[0].matched.as_deref(), Some("Only I Level Up"));
        assert_eq!(clear_match("Only I Level Up", &other), Some(3));
        let two = [Candidate::from(&found(4, "Same", "Same", "Manga")), Candidate::from(&found(5, "Same", "Same", "Manhwa"))];
        assert_eq!(clear_match("Same", &two), None);
        assert_eq!(clear_match("", &one), None);
    }

    #[test]
    fn details_keep_only_what_is_shown() {
        let series = json!({ "series_id": 9, "title": "A", "url": "https://www.mangaupdates.com/series/x/a", "latest_chapter": 201, "completed": true });
        let groups = json!({
            "group_list": [
                { "name": "Old", "url": "https://www.mangaupdates.com/group/o", "active": false },
                { "name": "New", "url": "https://elsewhere.example/", "active": true }
            ],
            "release_list": [{ "chapter": "200", "groups": [{ "name": "New" }, { "name": "Old" }], "release_date": "2023-05-31" }]
        });
        let info = Info::from(&series, &groups);
        assert_eq!((info.latest, info.completed, info.url.as_str()), (Some(201.0), true, "https://www.mangaupdates.com/series/x/a"));
        assert_eq!(
            info.groups.iter().map(|g| (g.name.as_str(), g.url.as_str())).collect::<Vec<_>>(),
            [("New", ""), ("Old", "https://www.mangaupdates.com/group/o")]
        );
        assert_eq!(info.releases, [Release { chapter: "200".into(), groups: "New, Old".into(), date: "2023-05-31".into() }]);
        assert_eq!(info.behind(180.0), Some(21.0));
        assert_eq!(info.behind(201.5), None);
    }
}
