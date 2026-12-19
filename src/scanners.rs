//! Komga and Kavita, when they read Suwayomi's downloads too: asked to scan as soon as chapters
//! are downloaded or deleted, instead of at their next scheduled scan.
//!
//! Set on the server only, with an address and an API key each (`KOMGA_URL`, `KOMGA_API_KEY`,
//! `KAVITA_URL`, `KAVITA_API_KEY`), and optionally which libraries (`KOMGA_LIBRARIES`,
//! `KAVITA_LIBRARIES`: names or ids, comma separated; all when empty). The key never shows on a
//! page or in the log. A change in the number of downloaded chapters starts it; one scan follows
//! once the number holds still, so a batch of downloads asks only once.
use crate::app::App;
use crate::suwayomi::Res;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::time::Duration;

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
}

pub struct Scanners {
    pub servers: Vec<Server>,
    http: reqwest::Client,
    /// Between two looks at the number of downloaded chapters.
    every: Duration,
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// "Manga, 3" as a list of names or ids.
fn list(text: &str) -> Vec<String> {
    text.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}

/// Whether a library is one of those asked for: by id or by name, case left aside.
fn chosen(only: &[String], id: &str, name: &str) -> bool {
    only.is_empty() || only.iter().any(|wanted| wanted == id || wanted.eq_ignore_ascii_case(name))
}

impl Scanners {
    pub fn new(setting: impl Fn(&str) -> String, every: Duration) -> Self {
        let mut servers = Vec::new();
        for (kind, prefix) in [(Kind::Komga, "KOMGA"), (Kind::Kavita, "KAVITA")] {
            let url = setting(&format!("{prefix}_URL")).trim().trim_end_matches('/').to_string();
            let key = setting(&format!("{prefix}_API_KEY")).trim().to_string();
            if url.starts_with("http") && !key.is_empty() {
                servers.push(Server { kind, url, key, only: list(&setting(&format!("{prefix}_LIBRARIES"))), last: Mutex::new(None) });
            } else if !url.is_empty() || !key.is_empty() {
                eprintln!("{}: both {prefix}_URL (http or https) and {prefix}_API_KEY are needed", kind.name());
            }
        }
        let http = reqwest::Client::builder().timeout(Duration::from_secs(20)).build().expect("http client");
        Self { servers, http, every }
    }

    /// How the last scan went for a server: when, and its error if it failed.
    pub fn last(&self, server: &Server) -> Option<(i64, Result<(), String>)> {
        server.last.lock().unwrap().clone()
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
            *server.last.lock().unwrap() = Some((now(), result));
        }
    }

    /// What a reply means, without the key or the address in it.
    async fn check(name: &str, reply: Result<reqwest::Response, reqwest::Error>) -> Res<reqwest::Response> {
        let reply = reply.map_err(|e| format!("{name} did not answer: {}", e.without_url()))?;
        match reply.status().as_u16() {
            200..=299 => Ok(reply),
            401 | 403 => Err(format!("{name} did not accept the API key")),
            code => Err(format!("{name} answered with status {code}")),
        }
    }

    async fn komga(&self, server: &Server) -> Res<()> {
        let get = self.http.get(format!("{}/api/v1/libraries", server.url)).header("X-API-Key", &server.key).send().await;
        let libraries: Value = Self::check("Komga", get).await?.json().await.map_err(|_| "Komga did not answer as expected".to_string())?;
        let ids: Vec<String> = libraries.as_array().into_iter().flatten()
            .filter(|l| chosen(&server.only, l["id"].as_str().unwrap_or(""), l["name"].as_str().unwrap_or("")))
            .filter_map(|l| l["id"].as_str().map(str::to_string))
            .collect();
        if ids.is_empty() {
            return Err("Komga has no library of those names".into());
        }
        for id in ids {
            let scan = self.http.post(format!("{}/api/v1/libraries/{id}/scan", server.url)).header("X-API-Key", &server.key).send().await;
            Self::check("Komga", scan).await?;
        }
        Ok(())
    }

    async fn kavita(&self, server: &Server) -> Res<()> {
        let address = reqwest::Url::parse_with_params(&format!("{}/api/Plugin/authenticate", server.url), &[("apiKey", server.key.as_str()), ("pluginName", "Mangarove")])
            .map_err(|_| "KAVITA_URL is not an address".to_string())?;
        let login = self.http.post(address).send().await;
        let user: Value = Self::check("Kavita", login).await?.json().await.map_err(|_| "Kavita did not answer as expected".to_string())?;
        let token = user["token"].as_str().filter(|t| !t.is_empty()).ok_or("Kavita did not answer as expected")?.to_string();
        if server.only.is_empty() {
            let scan = self.http.post(format!("{}/api/Library/scan-all", server.url)).bearer_auth(&token).send().await;
            return Self::check("Kavita", scan).await.map(drop);
        }
        let get = self.http.get(format!("{}/api/Library/libraries", server.url)).bearer_auth(&token).send().await;
        let libraries: Value = Self::check("Kavita", get).await?.json().await.map_err(|_| "Kavita did not answer as expected".to_string())?;
        let ids: Vec<i64> = libraries.as_array().into_iter().flatten()
            .filter_map(|l| Some((l["id"].as_i64()?, l["name"].as_str().unwrap_or(""))))
            .filter(|(id, name)| chosen(&server.only, &id.to_string(), name))
            .map(|(id, _)| id)
            .collect();
        if ids.is_empty() {
            return Err("Kavita has no library of those names".into());
        }
        for id in ids {
            let scan = self.http.post(format!("{}/api/Library/scan?libraryId={id}", server.url)).bearer_auth(&token).send().await;
            Self::check("Kavita", scan).await?;
        }
        Ok(())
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
        let given = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|(n, _)| *n == name).map_or(String::new(), |(_, v)| v.to_string());
        let set = Scanners::new(given(&[("KOMGA_URL", "http://komga:25600/"), ("KOMGA_API_KEY", "k"), ("KAVITA_URL", "http://kavita:5000")]), Duration::from_secs(1));
        assert_eq!(set.servers.iter().map(|s| (s.kind, s.url.as_str())).collect::<Vec<_>>(), [(Kind::Komga, "http://komga:25600")]);
        let none = Scanners::new(given(&[("KOMGA_URL", "komga:25600"), ("KOMGA_API_KEY", "k")]), Duration::from_secs(1));
        assert!(none.servers.is_empty());
    }

    #[test]
    fn libraries_are_chosen_by_name_or_id() {
        let only = list(" Manga, 3 ,");
        assert_eq!(only, ["Manga", "3"]);
        assert!(chosen(&only, "9", "manga") && chosen(&only, "3", "Comics") && !chosen(&only, "4", "Comics"));
        assert!(chosen(&[], "4", "Anything"));
    }
}
