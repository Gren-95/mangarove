//! Static files, covers, the service worker, About and the health check.
use crate::app::*;
use crate::ui::*;
use crate::library;
use crate::settings::Settings;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get, Router,
};
use serde::Deserialize;
use std::{sync::Arc, time::Duration};

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/sw.js", get(service_worker))
        .route("/about", get(about))
        .route("/cover/{id}", get(cover))
        .route("/static/{name}", get(asset))
        .route("/healthz", get(healthz))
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
    match tokio::time::timeout(Duration::from_secs(5), app.api.version()).await {
        Ok(Ok(_)) => "ok".into_response(),
        Ok(Err(cause)) => (StatusCode::SERVICE_UNAVAILABLE, format!("Suwayomi: {cause}")).into_response(),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "Suwayomi: no answer within 5 s").into_response(),
    }
}

pub async fn about(State(app): Shared, settings: Settings) -> Response {
    let (version, frame) = tokio::join!(app.api.version(), app.frame(settings));
    about_facts(version.as_deref().ok(), &frame).into_response()
}

pub async fn asset(Path(name): Path<String>) -> Response {
    let binary = match name.as_str() {
        "m-plus-2.woff2" => Some(("font/woff2", FONT)),
        "icon-180.png" => Some(("image/png", ICON_180)),
        "icon-192.png" => Some(("image/png", ICON_192)),
        "icon-512.png" => Some(("image/png", ICON_512)),
        _ => None,
    };
    if let Some((mime, bytes)) = binary {
        return ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, FOREVER)], bytes).into_response();
    }
    if let Some((_, script)) = SCRIPTS.iter().find(|(file, _)| *file == name) {
        return ([(header::CONTENT_TYPE, "text/javascript"), (header::CACHE_CONTROL, FOREVER)], *script).into_response();
    }
    let (mime, body) = match name.as_str() {
        "app.css" => ("text/css", CSS),
        "manifest.json" => ("application/manifest+json", MANIFEST),
        "icon.svg" => ("image/svg+xml", ICON),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, FOREVER)], body).into_response()
}

pub async fn cover(State(app): Shared, Path(id): Path<i64>) -> Response {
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
