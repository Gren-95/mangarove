//! Static files, covers, the service worker, About and the health check.
use crate::app::*;
use crate::library;
use crate::locked::Locked;
use crate::ui::*;
use axum::{
    Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use std::{sync::Arc, time::Duration};

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/sw.js", get(service_worker))
        .route("/cover/{id}", get(cover))
        .route("/static/{name}", get(asset))
        .route("/healthz", get(healthz))
        .route("/status", get(status))
}

#[derive(Deserialize)]
pub struct Deep {
    #[serde(default, deserialize_with = "library::flag")]
    deep: bool,
}

/// "ok" while Mangarove answers. With `?deep=1` Suwayomi must answer too: restarting Mangarove
/// does not help when Suwayomi is down, so that is a separate question.
pub async fn healthz(State(app): Shared, Query(query): Query<Deep>) -> Response {
    if !query.deep {
        return "ok".into_response();
    }
    // Anyone may ask (monitors have no login), so the answer is kept a few seconds: asking many
    // times does not ask Suwayomi many times.
    static DEEP: std::sync::Mutex<Option<(std::time::Instant, Result<(), String>)>> = std::sync::Mutex::new(None);
    let known = DEEP.locked().as_ref().filter(|(at, _)| at.elapsed() < DEEP_FRESH).map(|(_, r)| r.clone());
    let result = match known {
        Some(result) => result,
        None => {
            let result = match tokio::time::timeout(Duration::from_secs(5), app.api.version()).await {
                Ok(Ok(_)) => Ok(()),
                Ok(Err(cause)) => Err(format!("Suwayomi: {cause}")),
                Err(_) => Err("Suwayomi: no answer within 5 s".to_string()),
            };
            *DEEP.locked() = Some((std::time::Instant::now(), result.clone()));
            result
        }
    };
    match result {
        Ok(()) => "ok".into_response(),
        Err(why) => (StatusCode::SERVICE_UNAVAILABLE, why).into_response(),
    }
}

const DEEP_FRESH: Duration = Duration::from_secs(5);

/// Whether Suwayomi answers, for the optional connection check of open pages. Remembered for a
/// few seconds, so many open tabs do not mean many requests to Suwayomi.
static SUWAYOMI: std::sync::Mutex<Option<(std::time::Instant, bool)>> = std::sync::Mutex::new(None);
const STATUS_FRESH: Duration = Duration::from_secs(10);

pub async fn status(State(app): Shared) -> Response {
    let known = *SUWAYOMI.locked();
    let answers = match known {
        Some((at, answers)) if at.elapsed() < STATUS_FRESH => answers,
        _ => {
            let answers = matches!(tokio::time::timeout(Duration::from_secs(3), app.api.version()).await, Ok(Ok(_)));
            *SUWAYOMI.locked() = Some((std::time::Instant::now(), answers));
            answers
        }
    };
    let body = serde_json::json!({ "mangarove": true, "suwayomi": answers, "memory_peak_mb": memory_peak_mb() });
    ([(header::CACHE_CONTROL, "no-store")], axum::Json(body)).into_response()
}

/// The most memory the server has held, for the speed budget (tests/browser/test_speed.py):
/// making small images once ran out of a 512 MB container.
fn memory_peak_mb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?; // not text
    line.split_whitespace().nth(1)?.parse::<u64>().ok().map(|kb| kb / 1024)
}

pub async fn asset(Path(name): Path<String>) -> Response {
    let binary = match name.as_str() {
        "paper.webp" => Some(("image/webp", PAPER)),
        "m-plus-2.woff2" => Some(("font/woff2", FONT)),
        "m-plus-2-latin-ext.woff2" => Some(("font/woff2", FONT_EXT)),
        "icon-180.png" => Some(("image/png", ICON_180)),
        "icon-192.png" => Some(("image/png", ICON_192)),
        "icon-512.png" => Some(("image/png", ICON_512)),
        "icon-maskable-512.png" => Some(("image/png", ICON_MASKABLE)),
        _ => None,
    };
    if let Some((mime, bytes)) = binary {
        return ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, FOREVER)], bytes).into_response();
    }
    if let Some((_, script)) = SCRIPTS.iter().find(|(file, _)| *file == name) {
        return ([(header::CONTENT_TYPE, "text/javascript"), (header::CACHE_CONTROL, FOREVER)], *script).into_response();
    }
    // In the reader's language, so it is read again rather than kept.
    if name == "manifest.json" {
        return ([(header::CONTENT_TYPE, "application/manifest+json"), (header::CACHE_CONTROL, "private, no-cache")], manifest())
            .into_response();
    }
    // The accent's shades: the same address always gets the same sheet (src/accent.rs).
    if let Some(sheet) = name.strip_prefix("accent-").and_then(|n| n.strip_suffix(".css")).and_then(crate::accent::stylesheet) {
        return ([(header::CONTENT_TYPE, "text/css"), (header::CACHE_CONTROL, FOREVER)], sheet).into_response();
    }
    let (mime, body) = match name.as_str() {
        "app.css" => ("text/css", CSS),
        "icon.svg" => ("image/svg+xml", ICON),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, FOREVER)], body).into_response()
}

/// The app's manifest, its words in the reader's language.
fn manifest() -> String {
    // web/manifest.json is part of the program; a unit test checks that it reads.
    let mut manifest: serde_json::Value = serde_json::from_str(MANIFEST).unwrap_or_else(|_| serde_json::json!({}));
    manifest["lang"] = crate::i18n::current().code.into();
    manifest["description"] = tr!("common-manifest-description").into();
    for (shortcut, place) in manifest["shortcuts"].as_array_mut().into_iter().flatten().zip(["updates", "device"]) {
        shortcut["name"] = crate::i18n::text_of(&format!("place-{place}")).into();
    }
    // Icons are kept forever too, so a new icon needs a new address.
    for icon in manifest["icons"].as_array_mut().into_iter().flatten() {
        icon["src"] = format!("{}?v={}", icon["src"].as_str().unwrap_or_default(), *VERSION).into();
    }
    manifest.to_string()
}

pub async fn cover(State(app): Shared, settings: crate::settings::Settings, Path(id): Path<i64>) -> Response {
    if app.hides_picture(&settings, id).await {
        return StatusCode::NOT_FOUND.into_response();
    }
    match app.covers.get(&app.api, id).await {
        Ok((mime, bytes)) => picture(&mime, "private, max-age=86400", bytes.into()),
        Err(cause) => {
            eprintln!("cover {id}: {cause}");
            StatusCode::NOT_FOUND.into_response()
        }
    }
}

pub async fn service_worker() -> Response {
    ([(header::CONTENT_TYPE, "text/javascript")], service_worker_js()).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_reads_with_its_icons() {
        let read: serde_json::Value = serde_json::from_str(MANIFEST).expect("web/manifest.json reads");
        assert!(read["icons"].as_array().is_some_and(|icons| icons.len() == 3));
        assert!(manifest().contains("icon-maskable-512.png?v="));
    }
}
