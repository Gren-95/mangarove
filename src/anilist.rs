//! Discussion of a title from AniList: its score, reviews by readers and forum threads.
//!
//! It sends the names of titles to another company, so it is off until switched on, and even then
//! a title is only looked up when someone asks on its page. AniList needs no account. Answers are
//! kept for a while, and everything else works when AniList does not answer.
use crate::suwayomi::{Meta, Res};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// Where the AniList title of a manga is kept, in Suwayomi: its id, or 0 for "not on AniList".
pub const META: &str = "mangarove_anilist";
/// Answers older than this are fetched again.
const FRESH: i64 = 12 * 3600;
const REVIEWS: usize = 3;
const THREADS: usize = 5;
const CANDIDATES: usize = 6;

/// The AniList title linked to a manga: Some(0) when it is not on AniList, None when not looked up.
pub fn linked(meta: &[Meta]) -> Option<i64> {
    meta.iter().find(|m| m.key == META).and_then(|m| m.value.parse().ok())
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
        let mut names: Vec<String> = [&title["english"], &title["romaji"], &title["native"]].iter().filter_map(|v| v.as_str()).map(str::to_string).collect();
        names.extend(media["synonyms"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).map(str::to_string));
        names.dedup();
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
        let media = &data["Media"];
        let text = |v: &Value| v.as_str().unwrap_or("").trim().to_string();
        let reviews = media["reviews"]["nodes"].as_array().into_iter().flatten().take(REVIEWS).map(|r| Review {
            summary: text(&r["summary"]),
            score: r["score"].as_i64().unwrap_or(0),
            helpful: r["rating"].as_i64().unwrap_or(0),
            rated: r["ratingAmount"].as_i64().unwrap_or(0),
            url: text(&r["siteUrl"]),
            user: text(&r["user"]["name"]),
        });
        let threads = data["Page"]["threads"].as_array().into_iter().flatten().take(THREADS).map(|t| Thread {
            title: text(&t["title"]),
            replies: t["replyCount"].as_i64().unwrap_or(0),
            url: text(&t["siteUrl"]),
            at: t["repliedAt"].as_i64().or(t["createdAt"].as_i64()).unwrap_or(0),
        });
        Self {
            id: media["id"].as_i64().unwrap_or(0),
            url: text(&media["siteUrl"]),
            score: media["averageScore"].as_i64(),
            popularity: media["popularity"].as_i64(),
            // Only links to AniList itself.
            reviews: reviews.filter(|r| r.url.starts_with("https://anilist.co/")).collect(),
            threads: threads.filter(|t| t.url.starts_with("https://anilist.co/")).collect(),
        }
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
}

pub struct AniList {
    http: reqwest::Client,
    api: String,
    file: PathBuf,
    saved: Mutex<Saved>,
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

impl AniList {
    pub fn new(file: PathBuf, api: String) -> Self {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().expect("http client");
        let saved = crate::store::read(&file, &crate::store::PLAIN);
        Self { http, api, file, saved: Mutex::new(saved) }
    }

    async fn query(&self, query: &str, variables: Value) -> Res<Value> {
        let reply = self
            .http
            .post(&self.api)
            .header(reqwest::header::ACCEPT, "application/json")
            .json(&json!({ "query": query, "variables": variables }))
            .send()
            .await
            .map_err(|e| format!("AniList did not answer: {}", e.without_url()))?;
        if reply.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err("AniList asks to wait a moment".into());
        }
        let answer: Value = reply.json().await.map_err(|_| "AniList did not answer as expected".to_string())?;
        if let Some(error) = answer["errors"][0]["message"].as_str() {
            return Err(format!("AniList: {error}"));
        }
        Ok(answer["data"].clone())
    }

    pub async fn search(&self, name: &str) -> Res<Vec<Candidate>> {
        let query = "query($s:String,$n:Int){Page(perPage:$n){media(search:$s,type:MANGA){id title{romaji english native} synonyms startDate{year} format chapters}}}";
        let data = self.query(query, json!({ "s": name, "n": CANDIDATES })).await?;
        Ok(data["Page"]["media"].as_array().into_iter().flatten().map(Candidate::from).filter(|c| c.id > 0).collect())
    }

    /// The details of a title, from what is kept when it is fresh. When AniList does not answer,
    /// an older copy is better than none.
    pub async fn details(&self, id: i64) -> Res<Details> {
        let kept = self.saved.lock().unwrap().details.get(&id).cloned();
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
                let mut saved = self.saved.lock().unwrap();
                saved.details.insert(id, (now(), details.clone()));
                if let Err(cause) = crate::store::write(&self.file, &*saved) {
                    eprintln!("anilist: {cause}");
                }
                Ok(details)
            }
            Err(cause) => kept.map(|(_, details)| details).ok_or(cause),
        }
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
        assert_eq!(details.threads[0], Thread { title: "Chapter 12 Discussion".into(), replies: 4, url: "https://anilist.co/forum/thread/9".into(), at: 100 });
    }

    #[test]
    fn candidates_carry_every_name() {
        let media = json!({ "id": 5, "title": { "romaji": "Shingeki no Kyojin", "english": "Attack on Titan", "native": "進撃の巨人" }, "synonyms": ["AoT"], "startDate": { "year": 2009 }, "format": "MANGA", "chapters": 141 });
        let found = Candidate::from(&media);
        assert_eq!((found.name(), found.names.len(), found.year, found.chapters), ("Attack on Titan", 4, Some(2009), Some(141)));
        assert_eq!(linked(&[Meta { key: META.into(), value: "0".into() }]), Some(0));
        assert_eq!(linked(&[]), None);
    }
}
