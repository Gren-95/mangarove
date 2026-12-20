//! What AniList knows about a title: its score, reviews by readers and forum threads, and once a
//! title is linked also its other names, details and related titles.
//!
//! It sends the names of titles to another company, so it is off until switched on, and even then
//! a title is only looked up when someone asks on its page. AniList needs no account. Answers are
//! kept for a while, and everything else works when AniList does not answer.
//!
//! Names and details of linked titles change seldom: they are kept for weeks and fetched again in
//! the background, one title every few seconds, which stays far below AniList's rate limit. Only
//! the AniList number goes out for that, never a name.
use crate::app::App;
use crate::locked::Locked;
use crate::search::key;
use crate::suwayomi::{Card, Meta, Res};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Where the AniList title of a manga is kept, in Suwayomi: its id, or 0 for "not on AniList".
pub const META: &str = "mangarove_anilist";
/// Answers older than this are fetched again.
const FRESH: i64 = 12 * 3600;
/// Names and details older than this are fetched again in the background.
const INFO_FRESH: i64 = 21 * 86400;
/// Anything not fetched again for this long is forgotten, such as titles no longer linked.
const KEEP: i64 = 90 * 86400;
/// Between two fetches in the background. AniList allows 90 requests a minute, at times only 30.
const GAP: Duration = Duration::from_secs(4);
/// Related and similar titles shown at most.
const RELATED: usize = 12;
const SIMILAR: usize = 6;
const TAGS: usize = 15;
const REVIEWS: usize = 3;
const THREADS: usize = 5;
const CANDIDATES: usize = 6;

/// The AniList title linked to a manga: Some(0) when it is not on AniList, None when not looked up.
pub fn linked(meta: &[Meta]) -> Option<i64> {
    meta.iter().find(|m| m.key == META).and_then(|m| m.value.parse().ok())
}

/// The AniList title a manga is linked to, when there is one.
pub fn linked_id(meta: &[Meta]) -> Option<i64> {
    linked(meta).filter(|id| *id > 0)
}

#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
pub struct Candidate {
    pub id: i64,
    pub names: Vec<String>,
    pub year: Option<i64>,
    pub format: Option<String>,
    pub chapters: Option<i64>,
}

impl Candidate {
    pub fn name(&self) -> &str {
        self.names.first().map_or("", String::as_str)
    }

    fn from(media: &Value) -> Self {
        let title = &media["title"];
        let mut names: Vec<String> =
            [&title["english"], &title["romaji"], &title["native"]].iter().filter_map(|v| v.as_str()).map(str::to_string).collect();
        names.extend(media["synonyms"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).map(str::to_string));
        let mut seen = HashSet::new();
        names.retain(|n| !n.trim().is_empty() && seen.insert(key(n)));
        Self {
            id: media["id"].as_i64().unwrap_or(0),
            names,
            year: media["startDate"]["year"].as_i64(),
            format: media["format"].as_str().map(str::to_string),
            chapters: media["chapters"].as_i64(),
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Review {
    pub summary: String,
    /// The reviewer's score, out of 100.
    pub score: i64,
    /// Readers who found it helpful, of those who rated it.
    pub helpful: i64,
    pub rated: i64,
    pub url: String,
    pub user: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Thread {
    pub title: String,
    pub replies: i64,
    pub url: String,
    /// When it was last answered, in seconds.
    pub at: i64,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Default)]
pub struct Details {
    pub id: i64,
    pub url: String,
    /// Out of 100.
    pub score: Option<i64>,
    pub popularity: Option<i64>,
    pub reviews: Vec<Review>,
    pub threads: Vec<Thread>,
}

impl Details {
    fn from(data: &Value) -> Self {
        let media = &data["Media"]; // not text
        let text = |v: &Value| v.as_str().unwrap_or("").trim().to_string();
        let reviews = media["reviews"]["nodes"].as_array().into_iter().flatten().take(REVIEWS).map(|r| Review {
            summary: text(&r["summary"]),
            score: r["score"].as_i64().unwrap_or(0),
            helpful: r["rating"].as_i64().unwrap_or(0),
            rated: r["ratingAmount"].as_i64().unwrap_or(0),
            url: on_anilist(text(&r["siteUrl"])),
            user: text(&r["user"]["name"]),
        });
        let threads = data["Page"]["threads"].as_array().into_iter().flatten().take(THREADS).map(|t| Thread {
            title: text(&t["title"]),
            replies: t["replyCount"].as_i64().unwrap_or(0),
            url: on_anilist(text(&t["siteUrl"])),
            at: t["repliedAt"].as_i64().or(t["createdAt"].as_i64()).unwrap_or(0),
        });
        Self {
            id: media["id"].as_i64().unwrap_or(0),
            url: on_anilist(text(&media["siteUrl"])),
            score: media["averageScore"].as_i64(),
            popularity: media["popularity"].as_i64(),
            // Only links to AniList itself.
            reviews: reviews.filter(|r| r.url.starts_with("https://anilist.co/")).collect(),
            threads: threads.filter(|t| t.url.starts_with("https://anilist.co/")).collect(),
        }
    }
}

/// Another title of the same story, or one readers recommend, with how it relates.
#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
pub struct Related {
    /// How it is related, as the end of a key (see `relation_text`); empty for a similar title.
    pub relation: String,
    pub title: Candidate,
}

/// What AniList knows about a linked title, beside what its source says.
#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Info {
    pub id: i64,
    pub url: String,
    /// English, romanised and native names first, then the others.
    pub names: Vec<String>,
    pub description: String,
    /// Genres, then tags that are no spoilers.
    pub tags: Vec<String>,
    pub year: Option<i64>,
    /// As the end of a key, such as "finished" (see `status_text`).
    pub status: Option<String>,
    /// Manga, manhwa, manhua, novel or one-shot, as the end of a key (see `kind_text`).
    pub kind: Option<String>,
    pub story: Vec<String>,
    pub art: Vec<String>,
    /// Other parts of the same story, and other works around it.
    pub related: Vec<Related>,
    pub similar: Vec<Related>,
}

/// AniList descriptions carry a few HTML tags, entities and marked spoilers: plain text is kept,
/// and spoilers are left out.
pub fn plain_description(text: &str) -> String {
    let mut text = text.replace("\r", "");
    while let Some(start) = text.find("~!") {
        let end = text[start..].find("!~").map_or(text.len(), |e| start + e + 2);
        text.replace_range(start..end, "");
    }
    let mut plain = String::new();
    let mut tag: Option<String> = None;
    for c in text.chars() {
        match (&mut tag, c) {
            (None, '<') => tag = Some(String::new()),
            (Some(name), '>') => {
                let name = name.trim().trim_start_matches('/').to_lowercase();
                if name.starts_with("br") || name == "p" {
                    plain.push('\n');
                }
                tag = None;
            }
            (Some(name), c) => name.push(c),
            (None, c) => plain.push(c),
        }
    }
    let plain = plain
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ");
    // At most one empty line between paragraphs.
    let mut lines: Vec<&str> = Vec::new();
    for line in plain.lines().map(str::trim) {
        if !(line.is_empty() && lines.last().is_none_or(|l| l.is_empty())) {
            lines.push(line);
        }
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

/// AniList's publishing status as the end of a key (`anilist-status-…`), so a cached title shows in
/// any language.
fn status_code(status: &str) -> Option<String> {
    Some(
        match status {
            "FINISHED" => "finished",                 // not text
            "RELEASING" => "releasing",               // not text
            "NOT_YET_RELEASED" => "not-yet-released", // not text
            "CANCELLED" => "cancelled",               // not text
            "HIATUS" => "hiatus",                     // not text
            _ => return None,
        }
        .to_string(),
    )
}

/// What a comic is called where it comes from; novels and one shots by their format (`anilist-kind-…`).
fn kind_code(format: &str, country: &str) -> Option<String> {
    Some(
        match (format, country) {
            ("NOVEL", _) => "novel",       // not text
            ("ONE_SHOT", _) => "one-shot", // not text
            (_, "KR") => "manhwa",
            (_, "CN" | "TW" | "HK") => "manhua",
            ("MANGA", _) => "manga",
            _ => return None,
        }
        .to_string(),
    )
}

fn relation_code(relation: &str) -> String {
    let known = [
        "SEQUEL",
        "PREQUEL",
        "PARENT",
        "SIDE_STORY",
        "SPIN_OFF",
        "ALTERNATIVE",
        "CHARACTER",
        "SUMMARY",
        "COMPILATION",
        "CONTAINS",
        "SOURCE",
        "ADAPTATION",
    ]; // not text
    if known.contains(&relation) {
        relation.to_lowercase().replace('_', "-")
    } else {
        "other".into()
    }
}

/// A title's status in words, inside a sentence or standing alone.
pub fn status_text(code: &str, alone: bool) -> Option<String> {
    crate::i18n::text_if(&format!("anilist-status-{code}{}", if alone { "-alone" } else { "" }))
}

/// What a title is, such as Manhwa.
pub fn kind_text(code: &str) -> Option<String> {
    crate::i18n::text_if(&format!("anilist-kind-{code}"))
}

/// How a title is related, such as Sequel; empty for a similar title.
pub fn relation_text(code: &str) -> String {
    if code.is_empty() {
        String::new()
    } else {
        crate::i18n::text_if(&format!("anilist-relation-{code}")).unwrap_or_default()
    }
}

/// Whether a role of the staff wrote the story, drew it, or both. Translators, letterers and
/// assistants are left out.
fn role(role: &str) -> (bool, bool) {
    let role = role.split(" (").next().unwrap_or("").trim().to_lowercase();
    let story = matches!(role.as_str(), "story" | "story & art" | "original story" | "original creator");
    let art = matches!(role.as_str(), "art" | "story & art");
    (story, art)
}

impl Info {
    fn from(media: &Value) -> Self {
        let text = |v: &Value| v.as_str().unwrap_or("").trim().to_string();
        let (mut story, mut art) = (Vec::new(), Vec::new());
        for edge in media["staff"]["edges"].as_array().into_iter().flatten() {
            let name = text(&edge["node"]["name"]["full"]);
            let (wrote, drew) = role(edge["role"].as_str().unwrap_or(""));
            if name.is_empty() {
                continue;
            }
            if wrote && !story.contains(&name) {
                story.push(name.clone());
            }
            if drew && !art.contains(&name) {
                art.push(name);
            }
        }
        let is_manga = |node: &Value| node["type"].as_str() == Some("MANGA") && node["id"].as_i64().is_some_and(|id| id > 0);
        let related = media["relations"]["edges"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|edge| is_manga(&edge["node"]))
            .map(|edge| Related {
                relation: relation_code(edge["relationType"].as_str().unwrap_or("")),
                title: Candidate::from(&edge["node"]),
            })
            .filter(|r| !r.title.names.is_empty())
            .take(RELATED)
            .collect();
        let similar = media["recommendations"]["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|node| node["rating"].as_i64().unwrap_or(0) > 0 && is_manga(&node["mediaRecommendation"]))
            .map(|node| Related { relation: String::new(), title: Candidate::from(&node["mediaRecommendation"]) })
            .filter(|r| !r.title.names.is_empty())
            .take(SIMILAR)
            .collect();
        let mut tags: Vec<String> =
            media["genres"].as_array().into_iter().flatten().filter_map(|g| g.as_str()).map(str::to_string).collect();
        tags.extend(
            media["tags"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|t| {
                    !t["isMediaSpoiler"].as_bool().unwrap_or(false)
                        && !t["isGeneralSpoiler"].as_bool().unwrap_or(false)
                        && t["rank"].as_i64().unwrap_or(0) >= 50
                })
                .filter_map(|t| t["name"].as_str())
                .map(str::to_string),
        );
        let mut seen = HashSet::new();
        tags.retain(|t| seen.insert(key(t)));
        tags.truncate(TAGS);
        let site = text(&media["siteUrl"]);
        Self {
            id: media["id"].as_i64().unwrap_or(0),
            // Only a link to AniList itself.
            url: if site.starts_with("https://anilist.co/") { site } else { String::new() },
            names: Candidate::from(media).names,
            description: plain_description(media["description"].as_str().unwrap_or("")),
            tags,
            year: media["startDate"]["year"].as_i64(),
            status: media["status"].as_str().and_then(status_code),
            kind: kind_code(media["format"].as_str().unwrap_or(""), media["countryOfOrigin"].as_str().unwrap_or("")),
            story,
            art,
            related,
            similar,
        }
    }

    /// Whether `name` is one of its names.
    pub fn is_called(&self, name: &str) -> bool {
        let wanted = key(name);
        !wanted.is_empty() && self.names.iter().any(|n| key(n) == wanted)
    }
}

/// Names compared without case, spaces and punctuation.
fn plain(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The candidate that is clearly the title: the only one with exactly its name.
pub fn clear_match(title: &str, candidates: &[Candidate]) -> Option<i64> {
    let wanted = plain(title);
    let exact: Vec<&Candidate> = candidates.iter().filter(|c| !wanted.is_empty() && c.names.iter().any(|n| plain(n) == wanted)).collect();
    match exact.as_slice() {
        [only] => Some(only.id),
        _ => None,
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    version: u64,
    /// AniList id: when it was fetched, and what.
    details: HashMap<i64, (i64, Details)>,
    /// AniList id: when its names and details were fetched, and what.
    info: HashMap<i64, (i64, Info)>,
}

pub struct AniList {
    http: reqwest::Client,
    api: String,
    file: PathBuf,
    saved: Mutex<Saved>,
    /// Linked titles someone looked at whose names are missing or old: fetched first.
    wanted: Mutex<HashSet<i64>>,
    wake: tokio::sync::Notify,
    /// AniList asked to wait until then.
    paused: Mutex<i64>,
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

const INFO_QUERY: &str = "query($id:Int){Media(id:$id,type:MANGA){id siteUrl title{romaji english native} synonyms description(asHtml:false) \
    genres tags{name rank isMediaSpoiler isGeneralSpoiler} startDate{year} status format countryOfOrigin \
    staff(perPage:10,sort:[RELEVANCE]){edges{role node{name{full}}}} \
    relations{edges{relationType(version:2) node{id type title{romaji english native} synonyms startDate{year} format chapters}}} \
    recommendations(perPage:8,sort:[RATING_DESC]){nodes{rating mediaRecommendation{id type title{romaji english native} synonyms startDate{year} format chapters}}}}}";

impl AniList {
    pub fn new(file: PathBuf, api: String) -> Self {
        let http = crate::http_client(reqwest::Client::builder().timeout(Duration::from_secs(15)));
        let saved = crate::store::read(&file, &crate::store::PLAIN);
        Self {
            http,
            api,
            file,
            saved: Mutex::new(saved),
            wanted: Mutex::default(),
            wake: tokio::sync::Notify::new(),
            paused: Mutex::new(0),
        }
    }

    async fn query(&self, query: &str, variables: Value) -> Res<Value> {
        if now() < *self.paused.locked() {
            return Err("AniList asks to wait a moment".into());
        }
        let reply = self
            .http
            .post(&self.api)
            .header(reqwest::header::ACCEPT, "application/json")
            .json(&json!({ "query": query, "variables": variables }))
            .send()
            .await
            .map_err(|e| format!("AniList did not answer: {}", e.without_url()))?;
        if reply.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            // Nothing more until AniList says, a minute when it does not.
            let wait =
                reply.headers().get(reqwest::header::RETRY_AFTER).and_then(|v| v.to_str().ok()?.trim().parse::<i64>().ok()).unwrap_or(60);
            *self.paused.locked() = now() + wait.clamp(1, 3600);
            return Err("AniList asks to wait a moment".into());
        }
        if reply.status().is_server_error() {
            return Err(format!("AniList did not answer: status {}", reply.status().as_u16()));
        }
        let answer: Value = reply.json().await.map_err(|_| "AniList did not answer as expected".to_string())?;
        if let Some(error) = answer["errors"][0]["message"].as_str() {
            return Err(format!("AniList: {error}"));
        }
        Ok(answer["data"].clone())
    }

    /// Writes what is kept, without what was not fetched again for a long time.
    fn save(&self, saved: &mut Saved) {
        let since = now() - KEEP;
        saved.details.retain(|_, (at, _)| *at > since);
        saved.info.retain(|_, (at, _)| *at > since);
        if let Err(cause) = crate::store::write(&self.file, &*saved) {
            eprintln!("anilist: {cause}");
        }
    }

    pub async fn search(&self, name: &str) -> Res<Vec<Candidate>> {
        let query = "query($s:String,$n:Int){Page(perPage:$n){media(search:$s,type:MANGA){id title{romaji english native} synonyms startDate{year} format chapters}}}";
        let data = self.query(query, json!({ "s": name, "n": CANDIDATES })).await?;
        Ok(data["Page"]["media"].as_array().into_iter().flatten().map(Candidate::from).filter(|c| c.id > 0).collect())
    }

    /// The details of a title, from what is kept when it is fresh. When AniList does not answer,
    /// an older copy is better than none.
    pub async fn details(&self, id: i64) -> Res<Details> {
        let kept = self.saved.locked().details.get(&id).cloned();
        if let Some((at, details)) = &kept {
            if now() - at < FRESH {
                return Ok(details.clone());
            }
        }
        let query = "query($id:Int,$r:Int,$t:Int){Media(id:$id,type:MANGA){id siteUrl averageScore popularity \
                     reviews(sort:[RATING_DESC],perPage:$r){nodes{summary score rating ratingAmount siteUrl user{name}}}} \
                     Page(perPage:$t){threads(mediaCategoryId:$id,sort:[REPLIED_AT_DESC]){title replyCount siteUrl repliedAt createdAt}}}";
        match self.query(query, json!({ "id": id, "r": REVIEWS, "t": THREADS })).await {
            Ok(data) => {
                let details = Details::from(&data);
                let mut saved = self.saved.locked();
                saved.details.insert(id, (now(), details.clone()));
                self.save(&mut saved);
                Ok(details)
            }
            Err(cause) => kept.map(|(_, details)| details).ok_or(cause),
        }
    }

    /// Fetches the names and details of a linked title now, and keeps them.
    pub async fn fetch_info(&self, id: i64) -> Res<Info> {
        let data = self.query(INFO_QUERY, json!({ "id": id })).await?;
        let info = Info::from(&data["Media"]); // not text
        if info.id != id {
            return Err("AniList did not answer as expected".into());
        }
        self.wanted.locked().remove(&id);
        let mut saved = self.saved.locked();
        saved.info.insert(id, (now(), info.clone()));
        self.save(&mut saved);
        Ok(info)
    }

    /// The names and details kept for a title, however old; nothing is fetched.
    pub fn kept_info(&self, id: i64) -> Option<Info> {
        self.saved.locked().info.get(&id).map(|(_, info)| info.clone())
    }

    fn is_fresh(&self, id: i64) -> bool {
        self.saved.locked().info.get(&id).is_some_and(|(at, _)| now() - at < INFO_FRESH)
    }

    /// Asks the background to fetch the names and details of a linked title soon, when they are
    /// missing or old.
    pub fn want(&self, id: i64) {
        if id > 0 && !self.is_fresh(id) {
            self.wanted.locked().insert(id);
            self.wake.notify_one();
        }
    }

    /// Keeps the names and details of linked titles fresh, in the background: a minute after the
    /// start, every few hours, and when someone opens a title whose names are missing.
    pub async fn watch(app: Arc<App>) {
        let mut wait = Duration::from_secs(60);
        loop {
            tokio::select! { _ = app.anilist.wake.notified() => {}, _ = tokio::time::sleep(wait) => {} }
            wait = Duration::from_secs(6 * 3600);
            app.anilist.catch_up(&app).await;
        }
    }

    async fn catch_up(&self, app: &App) {
        if !app.automation.config().await.anilist {
            self.wanted.locked().clear();
            return;
        }
        // Titles in private categories only when someone opens them, as the discussion does.
        let private = app.privacy(&crate::settings::Settings::default()).await;
        let cards = app.cards().await.unwrap_or_default();
        let mut queue: Vec<i64> = cards.iter().filter(|c| !private.hides(c.id)).filter_map(|c| linked_id(&c.meta)).collect();
        queue.sort_unstable();
        queue.dedup();
        queue.retain(|id| !self.is_fresh(*id));
        loop {
            if !app.automation.config().await.anilist {
                self.wanted.locked().clear();
                return;
            }
            let first = self.wanted.locked().iter().next().copied();
            let Some(id) = first.or_else(|| queue.pop()) else { return };
            self.wanted.locked().remove(&id);
            if self.is_fresh(id) {
                continue;
            }
            match self.fetch_info(id).await {
                Ok(_) => {}
                // AniList answered, but not for this one, such as a title it removed.
                Err(cause) if cause.starts_with("AniList: ") => eprintln!("anilist {id}: {cause}"),
                // Down, or asks to wait: later.
                Err(cause) => {
                    eprintln!("anilist: {cause}");
                    return;
                }
            }
            tokio::time::sleep(GAP).await;
        }
    }

    /// The names kept for the AniList title linked to a manga; empty when there are none.
    pub fn names_of(&self, meta: &[Meta]) -> Vec<String> {
        linked_id(meta).and_then(|id| self.kept_info(id)).map(|info| info.names).unwrap_or_default()
    }

    /// For each title of `cards` linked to AniList: its AniList id and the names kept for it.
    pub fn linked_names(&self, cards: &[Card]) -> HashMap<i64, (i64, Vec<String>)> {
        let saved = self.saved.locked();
        cards
            .iter()
            .filter_map(|c| {
                linked_id(&c.meta).map(|id| (c.id, (id, saved.info.get(&id).map(|(_, info)| info.names.clone()).unwrap_or_default())))
            })
            .collect()
    }

    /// Every name of the title called `search`, from what is kept about the titles of `cards` and
    /// the titles related to them; empty when none is called so. Nothing is fetched.
    pub fn other_names(&self, cards: &[Card], search: &str) -> Vec<String> {
        let wanted = key(search);
        if wanted.is_empty() {
            return Vec::new();
        }
        let saved = self.saved.locked();
        let linked: Vec<(&Card, &Info)> = cards.iter().filter_map(|c| Some((c, &saved.info.get(&linked_id(&c.meta)?)?.1))).collect();
        if let Some((card, info)) = linked.iter().find(|(card, info)| key(&card.title) == wanted || info.is_called(search)) {
            let mut names = info.names.clone();
            names.push(card.title.clone());
            return names;
        }
        let around = linked.iter().flat_map(|(_, info)| info.related.iter().chain(&info.similar));
        around.map(|r| &r.title.names).find(|names| names.iter().any(|n| key(n) == wanted)).cloned().unwrap_or_default()
    }
}

/// Only links to AniList itself, whatever an answer says.
fn on_anilist(url: String) -> String {
    if url.starts_with("https://anilist.co/") {
        url
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: i64, names: &[&str]) -> Candidate {
        Candidate { id, names: names.iter().map(|n| n.to_string()).collect(), ..Candidate::default() }
    }

    #[test]
    fn one_exact_name_is_a_clear_match() {
        let found = [candidate(1, &["Berserk", "Beruseruku"]), candidate(2, &["Berserk of Gluttony"])];
        assert_eq!(clear_match("berserk!", &found), Some(1));
        assert_eq!(clear_match("Beruseruku", &found), Some(1));
        // Two with the name, or none: the person chooses.
        assert_eq!(clear_match("Berserk", &[candidate(1, &["Berserk"]), candidate(3, &["BERSERK"])]), None);
        assert_eq!(clear_match("Gluttony", &found), None);
        assert_eq!(clear_match("", &found), None);
    }

    #[test]
    fn reads_details_and_keeps_only_links_to_anilist() {
        let data = json!({
            "Media": { "id": 7, "siteUrl": "https://anilist.co/manga/7", "averageScore": 88, "popularity": 1200,
                "reviews": { "nodes": [
                    { "summary": "Great", "score": 90, "rating": 10, "ratingAmount": 12, "siteUrl": "https://anilist.co/review/1", "user": { "name": "a" } },
                    { "summary": "Odd", "score": 10, "rating": 1, "ratingAmount": 1, "siteUrl": "javascript:alert(1)", "user": { "name": "b" } }
                ] } },
            "Page": { "threads": [ { "title": "Chapter 12 Discussion", "replyCount": 4, "siteUrl": "https://anilist.co/forum/thread/9", "repliedAt": null, "createdAt": 100 } ] }
        });
        let details = Details::from(&data);
        assert_eq!((details.id, details.score, details.reviews.len()), (7, Some(88), 1));
        assert_eq!(details.reviews[0].helpful, 10);
        assert_eq!(
            details.threads[0],
            Thread { title: "Chapter 12 Discussion".into(), replies: 4, url: "https://anilist.co/forum/thread/9".into(), at: 100 }
        );
    }

    #[test]
    fn candidates_carry_every_name() {
        let media = json!({ "id": 5, "title": { "romaji": "Shingeki no Kyojin", "english": "Attack on Titan", "native": "進撃の巨人" }, "synonyms": ["AoT"], "startDate": { "year": 2009 }, "format": "MANGA", "chapters": 141 });
        let found = Candidate::from(&media);
        assert_eq!((found.name(), found.names.len(), found.year, found.chapters), ("Attack on Titan", 4, Some(2009), Some(141)));
        assert_eq!(linked(&[Meta { key: META.into(), value: "0".into() }]), Some(0));
        assert_eq!(linked(&[]), None);
    }

    fn media() -> Value {
        json!({
            "id": 30, "siteUrl": "https://anilist.co/manga/30", "title": { "romaji": "Hikari no Pan", "english": "Bread of Light", "native": "光のパン" },
            "synonyms": ["Bread of Light", "BoL"], "description": "A baker.<br><br>\n~!She was a ghost.!~ <i>Kind</i> &amp; warm.<br>",
            "genres": ["Drama"], "tags": [
                { "name": "Baking", "rank": 90, "isMediaSpoiler": false, "isGeneralSpoiler": false },
                { "name": "Ghost reveal", "rank": 95, "isMediaSpoiler": true, "isGeneralSpoiler": false },
                { "name": "Barely there", "rank": 20, "isMediaSpoiler": false, "isGeneralSpoiler": false }
            ],
            "startDate": { "year": 2018 }, "status": "RELEASING", "format": "MANGA", "countryOfOrigin": "KR",
            "staff": { "edges": [
                { "role": "Story", "node": { "name": { "full": "Ana Writer" } } },
                { "role": "Art", "node": { "name": { "full": "Bo Drawer" } } },
                { "role": "Translator (English)", "node": { "name": { "full": "Cy Words" } } }
            ] },
            "relations": { "edges": [
                { "relationType": "SEQUEL", "node": { "id": 31, "type": "MANGA", "title": { "romaji": "Hikari no Pan 2" }, "startDate": { "year": 2021 } } },
                { "relationType": "ADAPTATION", "node": { "id": 99, "type": "ANIME", "title": { "romaji": "Hikari no Pan (anime)" } } }
            ] },
            "recommendations": { "nodes": [
                { "rating": 5, "mediaRecommendation": { "id": 40, "type": "MANGA", "title": { "english": "Flour Power" } } },
                { "rating": -2, "mediaRecommendation": { "id": 41, "type": "MANGA", "title": { "english": "Disliked" } } },
                { "rating": 3, "mediaRecommendation": null }
            ] }
        })
    }

    #[test]
    fn reads_names_details_and_related_titles() {
        let info = Info::from(&media());
        assert_eq!(info.names, ["Bread of Light", "Hikari no Pan", "光のパン", "BoL"]);
        assert_eq!(info.description, "A baker.\n\nKind & warm.");
        assert_eq!(info.tags, ["Drama", "Baking"]);
        assert_eq!((info.year, info.status.as_deref(), info.kind.as_deref()), (Some(2018), Some("releasing"), Some("manhwa")));
        assert_eq!(
            (status_text("releasing", false).as_deref(), status_text("releasing", true).as_deref(), kind_text("manhwa").as_deref()),
            (Some("still coming out"), Some("Still coming out"), Some("Manhwa"))
        );
        assert_eq!((info.story.as_slice(), info.art.as_slice()), (&["Ana Writer".to_string()][..], &["Bo Drawer".to_string()][..]));
        assert_eq!(info.related.len(), 1);
        assert_eq!(
            (info.related[0].relation.as_str(), info.related[0].title.name(), info.related[0].title.year),
            ("sequel", "Hikari no Pan 2", Some(2021))
        );
        assert_eq!(relation_text("sequel"), "Sequel");
        assert_eq!(info.similar.iter().map(|r| r.title.name()).collect::<Vec<_>>(), ["Flour Power"]);
        assert!(info.is_called("bread of light!") && !info.is_called("Bread"));
        // Only links to AniList itself.
        assert_eq!(Info::from(&json!({ "id": 1, "siteUrl": "javascript:alert(1)" })).url, "");
    }

    #[test]
    fn staff_roles_say_who_wrote_and_who_drew() {
        assert_eq!(role("Story & Art"), (true, true));
        assert_eq!(role("Original Creator"), (true, false));
        assert_eq!(role("Art (Volumes 1-3)"), (false, true));
        assert_eq!(role("Touch-up Art & Lettering"), (false, false));
    }

    #[test]
    fn kept_names_serve_other_names_without_asking() {
        let file = std::env::temp_dir().join(format!("anilist-test-{}.json", std::process::id()));
        let anilist = AniList::new(file.clone(), "http://127.0.0.1:9".into());
        anilist.saved.locked().info.insert(30, (now(), Info::from(&media())));
        let card = |id: i64, title: &str, linked: Option<&str>| Card {
            id,
            title: title.into(),
            meta: linked.map(|v| Meta { key: META.into(), value: v.into() }).into_iter().collect(),
            ..serde_json::from_value(
                json!({ "id": 0, "title": "", "unreadCount": 0, "downloadCount": 0, "lastReadChapter": null, "inLibraryAt": "0",
                "categories": { "nodes": [] }, "status": "ONGOING", "source": null }),
            )
            .unwrap()
        };
        let cards = [card(1, "Light Bread", Some("30")), card(2, "Unlinked", None)];
        let names = anilist.other_names(&cards, "hikari no pan");
        assert!(names.contains(&"Light Bread".to_string()) && names.contains(&"BoL".to_string()));
        assert_eq!(anilist.other_names(&cards, "Light Bread").len(), 5);
        // A related title, by any of its names.
        assert_eq!(anilist.other_names(&cards, "Flour Power"), ["Flour Power"]);
        assert!(anilist.other_names(&cards, "Unlinked").is_empty());
        assert!(anilist.other_names(&cards[1..], "hikari no pan").is_empty());
        assert_eq!(anilist.linked_names(&cards)[&1].0, 30);
        assert!(anilist.is_fresh(30) && !anilist.is_fresh(31));
        let _ = std::fs::remove_file(file);
    }
}
