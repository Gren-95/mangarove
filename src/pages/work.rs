//! Starting background work (`work`) and the line in the menu that shows it.
use crate::app::*;
use crate::settings::Settings;
use crate::work::{Kind, Work};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/work", get(lines))
        .route("/api/work", post(start))
        .route("/api/work/dismiss", post(dismiss))
        .route("/api/changes", get(changes))
        .route("/api/counts", get(counts))
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum Start {
    Refresh { ids: Vec<i64> },
    Move { from: i64, to: i64 },
}

/// The most titles one refresh may ask for.
const MOST: usize = 2000;

pub async fn start(State(app): Shared, settings: Settings, headers: HeaderMap, Json(body): Json<Start>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let privacy = app.privacy(&settings).await;
    let (kind, titles) = match body {
        Start::Refresh { ids } if !ids.is_empty() && ids.len() <= MOST => (Kind::Refresh, ids),
        Start::Move { from, to } if from != to => (Kind::Move, vec![from, to]),
        _ => return StatusCode::BAD_REQUEST.into_response(),
    };
    if titles.iter().any(|t| privacy.hides(*t)) {
        return StatusCode::NOT_FOUND.into_response();
    }
    // A name for the menu when there is one title to name: the one being moved or refreshed.
    let name = match titles.first() {
        Some(first) if kind == Kind::Move || titles.len() == 1 => app.api.manga(*first).await.map(|m| m.title).unwrap_or_default(),
        _ => String::new(),
    };
    let id = Work::start(&app, kind, titles, name);
    Json(serde_json::json!({ "id": id })).into_response()
}

#[derive(Deserialize)]
pub struct Dismiss {
    id: u64,
}

pub async fn dismiss(State(app): Shared, headers: HeaderMap, Json(body): Json<Dismiss>) -> StatusCode {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST;
    }
    app.work.dismiss(body.id);
    StatusCode::NO_CONTENT
}

/// In place of a page that waits on a source or another site: shown at once, it loads again once
/// the work is done (web/app.js), also when that work failed, and the page then says so.
pub fn waiting_page(
    title: &str,
    place: crate::ui::Place,
    frame: &crate::ui::Frame,
    task: u64,
    text: &str,
    cover: Option<i64>,
) -> maud::Html {
    use crate::ui::*;
    layout(
        title,
        place,
        frame,
        &Default::default(),
        &[],
        maud::html! {
            main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" data-work-wait=(task) {
                div class="flex items-start gap-5" {
                    @if let Some(id) = cover { div class="cover w-28 shrink-0" { img src={ "/cover/" (id) } alt="" width="320" height="480"; } }
                    div class="min-w-0" {
                        h1 class=(HEADING) { (title) }
                        p class="mt-3 flex items-center gap-2 text-muted" { (spinner()) (text) }
                        p class="mt-2 text-sm text-muted" { (tr!("work-wait-note")) }
                    }
                }
            }
        },
    )
}

/// The line in the menu, as web/app.js puts it in while work runs.
pub async fn lines(State(app): Shared, settings: Settings) -> Response {
    let privacy = app.privacy(&settings).await;
    app.queue_counts.forget(); // how far downloads are, now
    let waiting = app.queue_known().await.map(|q| q.0);
    ([(header::CACHE_CONTROL, "no-store")], crate::ui::work_lines(&app.work_lines(&privacy, waiting))).into_response()
}

/// How many changes the server has seen (`App::changes`): a page shown again asks, to tell if it
/// is out of date. Never waits for Suwayomi.
/// Titles in the library ("all") and in each category, for the menu after a change on the page.
async fn counts(State(app): Shared, settings: Settings) -> impl axum::response::IntoResponse {
    let frame = app.frame(settings).await;
    let mut counts: std::collections::BTreeMap<String, usize> = frame.tabs.iter().map(|(count, c)| (c.id.to_string(), *count)).collect();
    counts.insert("all".into(), frame.total);
    ([(axum::http::header::CACHE_CONTROL, "no-store")], axum::Json(counts))
}

async fn changes(State(app): Shared) -> impl axum::response::IntoResponse {
    ([(axum::http::header::CACHE_CONTROL, "no-store")], app.changes().to_string())
}
