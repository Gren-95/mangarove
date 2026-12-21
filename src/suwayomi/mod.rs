//! Every call to the Suwayomi API lives here, by subject, so an API change is fixed in one place.
mod chapters;
mod downloads;
mod extensions;
mod library;
pub mod login;
mod server;
mod sources;
mod tracking;
mod upkeep;

use crate::locked::Locked;
pub use chapters::*;
pub use downloads::*;
pub use extensions::*;
pub use library::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
pub use server::*;
pub use sources::*;
use std::time::Duration;
pub use tracking::*;
pub use upkeep::*;

pub type Res<T> = Result<T, String>;

/// Suwayomi builds Mangarove was tested with (the last number of the version, such as v2.4.2373).
/// Also in docs/configuration.md.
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
    /// For a Suwayomi that asks for a login.
    login: Option<std::sync::Arc<login::Login>>,
}

fn unreachable(error: reqwest::Error) -> String {
    // Without the address: it can hold a user and password.
    format!("{}{}", crate::failure::UNREACHABLE, error.without_url())
}

/// The biggest picture read from Suwayomi. A broken or hostile source could otherwise send one
/// larger than the memory of the container.
const MOST_PICTURE_BYTES: usize = 64 << 20;

impl Suwayomi {
    pub fn new(base: String, login: Option<login::Login>) -> Self {
        let http =
            crate::http_client(reqwest::Client::builder().timeout(Duration::from_secs(90)).pool_idle_timeout(Duration::from_secs(60)));
        Self { http, base, login: login.map(std::sync::Arc::new) }
    }

    /// Sends a request, signed in when Suwayomi asks for a login. A refused pass is renewed once.
    async fn send(&self, build: impl Fn() -> reqwest::RequestBuilder) -> Res<reqwest::Response> {
        let Some(login) = &self.login else { return build().send().await.map_err(unreachable) };
        let pass = login.pass(&self.http, &self.base).await?;
        let reply = login.apply(build(), &pass).send().await.map_err(unreachable)?;
        if !login::is_refused(&reply, login.mode) {
            return Ok(reply);
        }
        let pass = login.renew(&self.http, &self.base, &pass).await?;
        let reply = login.apply(build(), &pass).send().await.map_err(unreachable)?;
        if login::is_refused(&reply, login.mode) {
            return Err(format!("{}check SUWAYOMI_USER and SUWAYOMI_PASSWORD", login::REFUSED));
        }
        Ok(reply)
    }

    async fn gql(&self, query: &str, variables: Value) -> Res<Value> {
        // Kept for the maintenance page, which shows the last errors.
        self.gql_noted(query, variables).await.inspect_err(|error| crate::failure::remember("Suwayomi", error))
    }

    async fn gql_noted(&self, query: &str, variables: Value) -> Res<Value> {
        let body = json!({ "query": query, "variables": variables });
        let mut reply = self.gql_once(&body).await?;
        // A user login can say no in the answer itself: renew the token once.
        if let (Some(login), Some(error)) = (&self.login, reply["errors"][0]["message"].as_str()) {
            if login::is_refused_message(error) {
                let pass = login.pass(&self.http, &self.base).await?;
                login.renew(&self.http, &self.base, &pass).await?;
                reply = self.gql_once(&body).await?;
            }
        }
        Self::answer_of(query, reply)
    }

    /// The data of an answer, or its first error. Errors that mean Suwayomi's API changed are
    /// also kept for About.
    fn answer_of(query: &str, reply: Value) -> Res<Value> {
        if let Some(error) = reply["errors"][0]["message"].as_str().filter(|e| e.starts_with("Validation error")) {
            // A field or argument this Suwayomi does not have: a different API, not a failing source.
            let operation: String =
                query.split(['(', '{']).filter(|p| !p.trim().is_empty()).nth(1).unwrap_or(query).trim().chars().take(60).collect();
            let mut seen = NOT_UNDERSTOOD.locked();
            if !seen.contains(&operation) {
                eprintln!("Suwayomi did not understand {operation}: {error}");
                seen.push(operation);
            }
        }
        if let Some(error) = reply["errors"][0]["message"].as_str() {
            return Err(without_trace(error));
        }
        Ok(reply["data"].clone())
    }

    async fn gql_once(&self, body: &Value) -> Res<Value> {
        let url = format!("{}/api/graphql", self.base);
        self.send(|| self.http.post(&url).json(body)).await?.json().await.map_err(unreachable)
    }

    pub async fn bytes(&self, path: &str) -> Res<(String, axum::body::Bytes)> {
        self.bytes_noted(path).await.inspect_err(|error| crate::failure::remember("Suwayomi", error))
    }

    async fn bytes_noted(&self, path: &str) -> Res<(String, axum::body::Bytes)> {
        // Only Suwayomi's own paths: anything else could send its login to another host.
        if !path.starts_with('/') || path.starts_with("//") || path.contains('\\') {
            return Err("Suwayomi gave an address that is not its own".into());
        }
        let url = format!("{}{path}", self.base);
        let mut reply = self.send(|| self.http.get(&url)).await?.error_for_status().map_err(|e| e.without_url().to_string())?;
        if reply.content_length().is_some_and(|n| n > MOST_PICTURE_BYTES as u64) {
            return Err("The picture is too big".into());
        }
        let mime =
            reply.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("image/jpeg").replace("image/jpg", "image/jpeg");
        let mut body = Vec::new();
        while let Some(chunk) = reply.chunk().await.map_err(|e| e.without_url().to_string())? {
            if body.len() + chunk.len() > MOST_PICTURE_BYTES {
                return Err("The picture is too big".into());
            }
            body.extend_from_slice(&chunk);
        }
        Ok((mime, body.into()))
    }
}

fn parse<T: serde::de::DeserializeOwned>(value: &Value) -> Res<T> {
    if value.is_null() {
        return Err("Not found".into());
    }
    T::deserialize(value).map_err(|e| e.to_string())
}

/// An error as Suwayomi words it, without the Java stack trace it can carry: tens of lines of
/// `at okhttp3...` that say nothing to whoever reads the log or the page.
fn without_trace(error: &str) -> String {
    let lines: Vec<&str> = error
        .lines()
        .take_while(|line| !line.trim_start().starts_with("at ") && !line.trim_start().starts_with("Caused by"))
        .filter(|line| !line.trim().is_empty())
        .take(2)
        .collect();
    let short = if lines.is_empty() { error.lines().next().unwrap_or(error).to_string() } else { lines.join("\n") };
    short.chars().take(400).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_java_stack_trace_is_left_out() {
        let error = "Exception while fetching data (/fetchChapterPages) : timeout\njava.io.IOException: timeout\n\tat okhttp3.internal.http2.Http2Stream.waitForIo(Http2Stream.kt:675)\n\tat okhttp3.RealCall.run(RealCall.kt:582)";
        assert_eq!(
            super::without_trace(error),
            "Exception while fetching data (/fetchChapterPages) : timeout\njava.io.IOException: timeout"
        );
        assert_eq!(super::without_trace("Unauthorized"), "Unauthorized");
    }

    use super::*;

    #[test]
    fn reads_the_build_of_a_version() {
        assert_eq!(build_of("v2.4.2373"), Some(2373));
        assert_eq!(build_of("r2373"), Some(2373));
        assert!(is_tested(&format!("v2.4.{}", TESTED.0)) && !is_tested("v1.0.1500") && !is_tested("nonsense"));
    }
}
