//! Every call to the Suwayomi API lives here, by subject, so an API change is fixed in one place.
mod chapters;
mod downloads;
mod library;
mod server;
mod sources;

pub use chapters::*;
pub use downloads::*;
pub use library::*;
pub use server::*;
pub use sources::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

pub type Res<T> = Result<T, String>;

/// Suwayomi builds Mangarove was tested with (the last number of the version, such as v2.4.2373).
/// Also in the README.
pub const TESTED: (u32, u32) = (2373, 2373);

/// The build of a version such as "v2.4.2373".
pub fn build_of(version: &str) -> Option<u32> {
    version.rsplit('.').next()?.trim_start_matches(['v', 'r']).parse().ok()
}

pub fn is_tested(version: &str) -> bool {
    build_of(version).is_some_and(|b| (TESTED.0..=TESTED.1).contains(&b))
}

/// Requests Suwayomi did not understand: its API changed. Shown in About.
pub static NOT_UNDERSTOOD: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[derive(Clone)]
pub struct Suwayomi {
    http: reqwest::Client,
    base: String,
}

impl Suwayomi {
    pub fn new(base: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .pool_idle_timeout(Duration::from_secs(60))
            .build()
            .expect("http client");
        Self { http, base }
    }

    async fn gql(&self, query: &str, variables: Value) -> Res<Value> {
        let body = json!({ "query": query, "variables": variables });
        let reply: Value = self
            .http
            .post(format!("{}/api/graphql", self.base))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("{}{e}", crate::failure::UNREACHABLE))?
            .json()
            .await
            .map_err(|e| format!("{}{e}", crate::failure::UNREACHABLE))?;
        if let Some(error) = reply["errors"][0]["message"].as_str().filter(|e| e.starts_with("Validation error")) {
            // A field or argument this Suwayomi does not have: a different API, not a failing source.
            let operation: String = query.split(['(', '{']).filter(|p| !p.trim().is_empty()).nth(1).unwrap_or(query).trim().chars().take(60).collect();
            let mut seen = NOT_UNDERSTOOD.lock().unwrap();
            if !seen.contains(&operation) {
                eprintln!("Suwayomi did not understand {operation}: {error}");
                seen.push(operation);
            }
        }
        if let Some(error) = reply["errors"][0]["message"].as_str() {
            return Err(error.to_string());
        }
        Ok(reply["data"].clone())
    }

    pub async fn bytes(&self, path: &str) -> Res<(String, axum::body::Bytes)> {
        let reply = self
            .http
            .get(format!("{}{path}", self.base))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?;
        let mime = reply
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("image/jpeg")
            .replace("image/jpg", "image/jpeg");
        Ok((mime, reply.bytes().await.map_err(|e| e.to_string())?))
    }
}

fn parse<T: serde::de::DeserializeOwned>(value: &Value) -> Res<T> {
    if value.is_null() {
        return Err("Not found".into());
    }
    T::deserialize(value).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_build_of_a_version() {
        assert_eq!(build_of("v2.4.2373"), Some(2373));
        assert_eq!(build_of("r2373"), Some(2373));
        assert!(is_tested(&format!("v2.4.{}", TESTED.0)) && !is_tested("v1.0.1500") && !is_tested("nonsense"));
    }
}
