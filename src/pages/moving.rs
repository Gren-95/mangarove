//! Moving a title to another source.
use crate::app::*;
use crate::ui::*;
use crate::{migrate, suwayomi};
use crate::settings::Settings;
use crate::suwayomi::*;
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use maud::{html, Markup};
use serde::Deserialize;
use crate::migrate::Plan;
use crate::pages::browse::{exactness, Search};
use crate::library::encode;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/m/{id}/move", get(move_search))
        .route("/m/{id}/move/{target}", get(move_confirm))
        .route("/api/move", post(move_manga))
}

pub async fn move_search(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<i64>,
    Query(search): Query<Search>,
) -> Result<Response, Failure> {
    let (manga, mut sources) = tokio::try_join!(app.api.manga(id), app.source_list())?;
    if let Some(current) = &manga.source {
        sources.retain(|source| source.display_name != current.display_name);
    }
    let text = if search.q.trim().is_empty() { manga.title.clone() } else { search.q.trim().into() };
    Ok(move_search_page(&manga, &text, search.loose, &sources, &app.frame(settings).await).into_response())
}

/// Both titles, with the chapters of the new one loaded.
pub async fn move_pair(app: &App, old: i64, new: i64) -> Result<(suwayomi::Manga, suwayomi::Manga), String> {
    if old == new {
        return Err("A title cannot be moved to itself".into());
    }
    let (from, mut to) = tokio::try_join!(app.api.manga(old), app.api.manga(new))?;
    if to.chapters.nodes.is_empty() {
        // Without chapters the page explains that this one cannot be used.
        match app.api.refresh(new).await {
            Ok(()) => to = app.api.manga(new).await?,
            Err(cause) => eprintln!("chapters of {new}: {cause}"),
        }
    }
    Ok((from, to))
}

pub async fn move_confirm(State(app): Shared, settings: Settings, Path((old, new)): Path<(i64, i64)>) -> Result<Response, Failure> {
    let (from, to) = move_pair(&app, old, new).await?;
    let plan = migrate::plan(&from.chapters.nodes, &to.chapters.nodes);
    Ok(move_confirm_page(&from, &to, &plan, &app.frame(settings).await).into_response())
}

#[derive(Deserialize)]
pub struct MoveBody {
    from: i64,
    to: i64,
}

pub async fn move_manga(State(app): Shared, headers: HeaderMap, Json(body): Json<MoveBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match move_pair(&app, body.from, body.to).await {
        Ok((_, to)) if to.chapters.nodes.is_empty() => Err("The new source has no chapters".into()),
        Ok((from, to)) => migrate::run(&app.api, &from, &to).await,
        Err(cause) => Err(cause),
    };
    app.forget();
    app.updates.forget();
    outcome(result)
}

/// Choosing the new source for a title.
pub fn move_search_page(manga: &Manga, search: &str, is_loose: bool, sources: &[SourceInfo], frame: &Frame) -> Markup {
    let path = format!("/m/{}/move", manga.id);
    layout("Move to another source", Place::Manga, frame, &Default::default(), &["browse.js"], html! {
        main class="max-w-6xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            a class={ (BUTTON) " -ml-3" } href={ "/m/" (manga.id) } data-back { (icon!("arrow-left")) "Back" }
            h1 class="text-2xl font-bold tracking-tight text-balance" { "Move " (manga.title) }
            p class="mt-2 max-w-prose text-sm text-mute" { "Pick the same title in another source. Read chapters, bookmarks and categories come along." }
            form action=(path) role="search" class="mt-4 flex max-w-2xl gap-2" {
                input name="q" type="search" required autocomplete="off" aria-label="Title to look for" value=(search) class={ (FIELD) " flex-1" };
                button class=(PRIMARY) aria-label="Search" { (icon!("search")) }
            }
            (exactness(&format!("{path}?q={}", encode(search)), is_loose))
            p id="search-state" role="status" class="mt-2 text-sm text-mute" { "Searching " (sources.len()) " sources" }
            div id="search-results" {
                @for source in sources { section hidden data-part={ "/browse/" (source.id) "/part?q=" (encode(search)) "&move=" (manga.id) @if is_loose { "&loose=1" } } {} }
            }
        }
    })
}

/// The last look before a title is moved.
pub fn move_confirm_page(old: &Manga, new: &Manga, plan: &Plan, frame: &Frame) -> Markup {
    let side = |manga: &Manga, label: &str| html! {
        div class="min-w-0 flex-1" {
            div class="cover max-w-44" { img src={ "/cover/" (manga.id) } alt="" width="320" height="480"; }
            p class="mt-3 text-sm text-mute" { (label) }
            p class="font-semibold leading-snug" { (manga.title) }
            p class="text-sm text-mute" { (manga.source.as_ref().map_or("Source not installed", |s| &s.display_name)) }
            p class="text-sm text-mute" { (manga.chapters.nodes.len()) " chapters" }
        }
    };
    let was_read = old.chapters.nodes.iter().filter(|c| c.is_read).count();
    layout("Move to another source", Place::Manga, frame, &Default::default(), &["moving.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            a class={ (BUTTON) " -ml-3" } href={ "/m/" (old.id) "/move" } data-back { (icon!("arrow-left")) "Back" }
            h1 class="text-2xl font-bold tracking-tight" { "Move this title?" }
            div class="mt-5 flex gap-6" { (side(old, "From")) (side(new, "To")) }
            ul class="mt-6 space-y-2 text-sm" {
                li { "Chapters to mark as read: " (plan.read.len()) ". Read in the old source: " (was_read) "." }
                @if !plan.started.is_empty() { li { "Started chapters that keep their page: " (plan.started.len()) "." } }
                @if !plan.bookmarked.is_empty() { li { "Bookmarks that come along: " (plan.bookmarked.len()) "." } }
                li { "The old title leaves your library. Chapters already downloaded from it stay on the server." }
            }
            @if new.chapters.nodes.is_empty() {
                p class="mt-6 text-sm text-obi" { "The new source has no chapters for this title, so it cannot be moved there." }
            } @else {
                button class={ (PRIMARY) " mt-6" } data-move-from=(old.id) data-move-to=(new.id) { (icon!("shuffle")) "Move title" }
            }
        }
    })
}
