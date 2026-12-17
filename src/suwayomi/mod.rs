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
