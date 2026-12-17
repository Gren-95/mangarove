//! Downloads: the queue and freeing space.
use crate::app::*;
use crate::ui::*;
use crate::prune;
use crate::library::View;
use crate::settings::Settings;
use crate::suwayomi::*;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use maud::{html, Markup};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/downloads", get(downloads))
        .route("/downloads/list", get(download_list))
        .route("/api/prune", post(prune_downloads))
}

pub async fn downloads(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (queue, stored) = tokio::try_join!(app.api.downloads(), app.api.stored())?;
    let shelf = prune::summary(&stored);
    Ok(downloads_page(&queue, &shelf, &app.frame(settings).await).into_response())
}

#[derive(Deserialize)]
pub struct PruneBody {
    /// One title, or all of them.
    manga: Option<i64>,
    #[serde(default)]
    all: bool,
}

/// Deletes downloaded chapters to free space: the read ones, or all of them.
pub async fn prune_downloads(State(app): Shared, headers: HeaderMap, Json(body): Json<PruneBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match app.api.stored().await {
        Ok(stored) => {
            let ids = prune::chosen(&stored, body.manga, body.all);
            if ids.is_empty() { Ok(()) } else { app.api.delete_downloads(&ids).await }
        }
        Err(cause) => Err(cause),
    };
    app.forget();
    outcome(result)
}

pub async fn download_list(State(app): Shared) -> Result<Response, Failure> {
    Ok(queue_list(&app.api.downloads().await?).into_response())
}

pub fn downloads_page(queue: &[Download], stored: &[prune::Title], frame: &Frame) -> Markup {
    let total: usize = stored.iter().map(|t| t.total).sum();
    let read: usize = stored.iter().map(|t| t.read).sum();
    let chapters = |n: usize| if n == 1 { "1 chapter".to_string() } else { format!("{n} chapters") };
    layout("Downloads", Place::Downloads, frame, &View::default(), &["downloads.js"], html! {
        main class="max-w-3xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Downloads" }
            div id="queue" data-poll="/downloads/list" class="mt-4" { (queue_list(queue)) }
            section id="stored" class="mt-10" {
                h2 class="border-b border-line pb-2 font-bold" { "On the server" }
                @if stored.is_empty() {
                    p class=(EMPTY) { "No chapters are downloaded." }
                } @else {
                    div class="flex flex-wrap items-center gap-2 py-3" {
                        p class="flex-1 text-sm text-mute" {
                            (chapters(total)) " of " (stored.len()) @if stored.len() == 1 { " title" } @else { " titles" } ", " (read) " of them read."
                        }
                        button class={ (BUTTON) " border border-line" } data-prune="read" disabled[read == 0]
                            data-confirm={ "Delete " (chapters(read)) " that you have read? Bookmarked ones stay." } title="Delete read chapters" {
                            (act(icon!("trash3"), "Delete read"))
                        }
                        button class=(BUTTON) data-prune="all" data-confirm={ "Delete all " (chapters(total)) " from the server?" } title="Delete all downloads" {
                            (act(icon!("trash3"), "Delete all"))
                        }
                    }
                    ul {
                        @for title in stored {
                            li class="flex items-center gap-1 border-b border-line py-1" data-id=(title.id) {
                                div class="min-w-0 flex-1" {
                                    a class="block truncate hover:text-obi" href={ "/m/" (title.id) } { (title.title) }
                                    p class="text-xs text-mute" { (chapters(title.total)) @if title.read > 0 { ", " (title.read) " read" } }
                                }
                                @if title.read > 0 {
                                    button class=(BUTTON) data-prune="read" data-confirm={ "Delete the read chapters of " (title.title) "?" }
                                        aria-label={ "Delete read chapters of " (title.title) } title="Delete read" { (act(icon!("trash3"), "Read")) }
                                }
                                button class=(BUTTON) data-prune="all" data-confirm={ "Delete every downloaded chapter of " (title.title) "?" }
                                    aria-label={ "Delete all downloads of " (title.title) } title="Delete all" { (act(icon!("trash3"), "All")) }
                            }
                        }
                    }
                }
            }
        }
    })
}

pub fn queue_list(queue: &[Download]) -> Markup {
    html! {
        @if queue.is_empty() { p class=(EMPTY) { "Nothing is downloading. Open a title to save chapters to the server." } }
        ul {
            @for item in queue {
                li class="flex items-center gap-3 border-b border-line py-3" data-id=(item.chapter.id) {
                    div class="min-w-0 flex-1" {
                        a class="block truncate font-semibold hover:text-obi" href={ "/m/" (item.manga.id) } { (item.manga.title) }
                        p class="truncate text-sm text-mute" {
                            @if item.state == "ERROR" { "Failed: " } (item.chapter.name)
                        }
                        progress class="mt-2 block h-1 w-full" max="100" value=((item.progress * 100.0).round() as i64) {}
                    }
                    button class=(BUTTON) data-do="cancel" aria-label="Cancel download" { (icon!("x-lg")) }
                }
            }
        }
    }
}
