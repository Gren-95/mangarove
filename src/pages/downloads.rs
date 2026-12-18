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
use maud::{html, Html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/downloads", get(downloads))
        .route("/downloads/list", get(download_list))
        .route("/api/prune", post(prune_downloads))
        .route("/api/downloads", post(control_downloads))
        .route("/api/categories/include", post(category_include))
}

pub async fn downloads(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (mut queue, mut stored, running, categories, rules) =
        tokio::try_join!(app.api.downloads(), app.api.stored(), app.api.downloader_running(), app.api.categories(), app.api.check_settings())?;
    let privacy = app.privacy(&settings).await;
    queue.retain(|d| !privacy.hides(d.manga.id));
    stored.retain(|s| !privacy.hides(s.manga.id));
    let categories = privacy.categories(categories);
    let shelf = prune::summary(&stored);
    let config = app.automation.config().await;
    let ahead = config.ahead;
    let own = app.automation.own_downloads().await;
    let dir = app.automation.downloads_dir().map(std::path::Path::to_path_buf);
    // Counting a large downloads folder never holds the page up for long.
    let measured = tokio::time::timeout(std::time::Duration::from_secs(3), tokio::task::spawn_blocking(move || {
        dir.map(|dir| (crate::space::disk(&dir), crate::space::per_title(&dir)))
    }))
    .await
    .ok()
    .and_then(Result::ok)
    .flatten();
    let space = Space {
        own: stored.iter().filter(|c| own.contains(&c.id)).count(),
        limit: config.limit,
        held: app.automation.held().await,
        disk: measured.as_ref().and_then(|(disk, _)| *disk),
        sizes: measured.map(|(_, sizes)| sizes).unwrap_or_default(),
    };
    let mut frame = app.frame(settings).await;
    // The queue is here already, so the menu counts it as it is now.
    let failed = queue.iter().filter(|d| d.state == "ERROR").count();
    frame.downloads = (queue.len() - failed, failed);
    let page = downloads_page(&queue, running, &shelf, &categories, rules.auto_download_new_chapters, ahead, &space, &frame);
    Ok(page.into_response())
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum QueueChange {
    Start,
    Stop,
    Clear,
    /// Every chapter of a title to the front, in reading order.
    First { manga: i64 },
    CancelTitle { manga: i64 },
    Move { chapter: i64, to: usize },
    /// Failed ones: out of the queue and in again, so they are tried anew.
    Retry { chapters: Vec<i64> },
}

pub async fn control_downloads(State(app): Shared, headers: HeaderMap, Json(change): Json<QueueChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match change {
        QueueChange::Start => app.api.downloader("start").await,
        QueueChange::Stop => app.api.downloader("stop").await,
        QueueChange::Clear => app.api.downloader("clear").await,
        QueueChange::Move { chapter, to } => app.api.reorder_download(chapter, to).await,
        QueueChange::First { manga } | QueueChange::CancelTitle { manga } => match app.api.downloads().await {
            Ok(queue) => {
                let own: Vec<i64> = queue.iter().filter(|d| d.manga.id == manga).map(|d| d.chapter.id).collect();
                if matches!(change, QueueChange::CancelTitle { .. }) {
                    app.api.cancel_download(&own).await
                } else {
                    let mut result = Ok(());
                    for (place, chapter) in own.iter().enumerate() {
                        result = result.and(app.api.reorder_download(*chapter, place).await);
                    }
                    result
                }
            }
            Err(cause) => Err(cause),
        },
        QueueChange::Retry { chapters } => match app.api.cancel_download(&chapters).await {
            Ok(()) => app.api.download(&chapters).await,
            Err(cause) => Err(cause),
        },
    };
    app.queue_counts.forget();
    outcome(result)
}

#[derive(Deserialize)]
pub struct Include {
    id: i64,
    /// update or download
    what: String,
    /// INCLUDE, EXCLUDE or UNSET
    value: String,
}

/// Whether Suwayomi checks, or downloads new chapters of, the titles of a category.
pub async fn category_include(State(app): Shared, headers: HeaderMap, Json(body): Json<Include>) -> Response {
    let field = match body.what.as_str() {
        "update" => "includeInUpdate",
        "download" => "includeInDownload",
        _ => return StatusCode::BAD_REQUEST.into_response(),
    };
    if !is_own_request(&headers) || !["INCLUDE", "EXCLUDE", "UNSET"].contains(&body.value.as_str()) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = app.api.set_category_include(body.id, field, &body.value).await;
    app.forget();
    outcome(result)
}

/// Always, never, or as Suwayomi decides, for one category.
pub fn include_choice(category: &Category, what: &str) -> Html {
    let current = if what == "update" { &category.include_in_update } else { &category.include_in_download };
    html! {
        select class=(MENU) data-include=(what) data-category=(category.id) aria-label={ (category.name) } autocomplete="off" {
            option value="UNSET" selected[current == "UNSET"] { "As usual" }
            option value="INCLUDE" selected[current == "INCLUDE"] { "Always" }
            option value="EXCLUDE" selected[current == "EXCLUDE"] { "Never" }
        }
    }
}

#[derive(Deserialize)]
pub struct PruneBody {
    /// One title, or all of them.
    manga: Option<i64>,
    #[serde(default)]
    all: bool,
}

/// Deletes downloaded chapters to free space: the read ones, or all of them.
pub async fn prune_downloads(State(app): Shared, settings: Settings, headers: HeaderMap, Json(body): Json<PruneBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let privacy = app.privacy(&settings).await;
    let result = match app.api.stored().await {
        Ok(mut stored) => {
            // Only what the page showed: titles out of sight keep their chapters.
            stored.retain(|s| !privacy.hides(s.manga.id));
            let ids = prune::chosen(&stored, body.manga, body.all);
            if ids.is_empty() { Ok(()) } else { app.api.delete_downloads(&ids).await }
        }
        Err(cause) => Err(cause),
    };
    app.forget();
    outcome(result)
}

pub async fn download_list(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (mut queue, running) = tokio::try_join!(app.api.downloads(), app.api.downloader_running())?;
    let privacy = app.privacy(&settings).await;
    queue.retain(|d| !privacy.hides(d.manga.id));
    Ok(queue_list(&queue, running).into_response())
}

/// Space used by downloads, and Mangarove's own share of them.
pub struct Space {
    pub own: usize,
    pub limit: usize,
    pub held: Option<String>,
    pub disk: Option<crate::space::Disk>,
    /// Per title folder, when the downloads folder is mounted.
    pub sizes: Vec<(String, u64)>,
}

impl Space {
    fn of(&self, title: &str) -> Option<u64> {
        self.sizes.iter().find(|(folder, _)| crate::space::same_name(folder, title)).map(|(_, size)| *size)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn downloads_page(
    queue: &[Download],
    running: bool,
    stored: &[prune::Title],
    categories: &[Category],
    auto_download: bool,
    ahead: usize,
    space: &Space,
    frame: &Frame,
) -> Html {
    let total: usize = stored.iter().map(|t| t.total).sum();
    let read: usize = stored.iter().map(|t| t.read).sum();
    let chapters = |n: usize| if n == 1 { "1 chapter".to_string() } else { format!("{n} chapters") };
    layout("Downloads", Place::Downloads, frame, &View::default(), &["downloads.js"], html! {
        main class="max-w-3xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Downloads" }
            div id="queue" data-poll="/downloads/list" class="mt-4" { (queue_list(queue, running)) }
            section id="stored" class="mt-10" {
                h2 class="border-b border-line pb-2 font-bold" { "On the server" }
                @if let Some(why) = &space.held {
                    p id="held" role="status" class="mt-3 rounded-md bg-surface p-3 text-sm text-highlight" {
                        "Mangarove stopped downloading by itself. " (why) " Change the limit under " a class="underline" href="/automation" { "Automation" } "."
                    }
                }
                p id="space" class="mt-3 text-sm text-muted" {
                    "Mangarove downloaded " (chapters(space.own)) " of these by itself"
                    @if space.limit > 0 { ", of " (space.limit) " at most" }
                    "."
                    @if let Some(disk) = &space.disk {
                        " The disk has " (crate::space::size(disk.free)) " free of " (crate::space::size(disk.total))
                        @if disk.is_nearly_full() { span class="text-highlight" { ", nearly full" } }
                        "."
                    }
                }
                @if stored.is_empty() {
                    p class=(EMPTY) { "No chapters are downloaded." }
                } @else {
                    div class="flex flex-wrap items-center gap-2 py-3" {
                        p class="flex-1 text-sm text-muted" {
                            (chapters(total)) " of " (stored.len()) @if stored.len() == 1 { " title" } @else { " titles" } ", " (read) " of them read."
                        }
                        button class={ (BUTTON) " border border-line" } data-prune="read" disabled[read == 0]
                            data-yes="Delete" data-confirm={ "Delete " (chapters(read)) " that you have read? Bookmarked ones stay." } title="Delete read chapters" {
                            (act(icon!("trash3"), "Delete read"))
                        }
                        button class=(BUTTON) data-prune="all" data-yes="Delete" data-confirm={ "Delete all " (chapters(total)) " from the server?" } title="Delete all downloads" {
                            (act(icon!("trash3"), "Delete all"))
                        }
                    }
                    ul {
                        @for title in stored {
                            li class="flex items-center gap-1 border-b border-line py-1" data-id=(title.id) {
                                div class="min-w-0 flex-1" {
                                    a class="block truncate hover:text-highlight" href={ "/m/" (title.id) } { (title.title) }
                                    p class="text-xs text-muted" {
                                        (chapters(title.total)) @if title.read > 0 { ", " (title.read) " read" }
                                        @if let Some(used) = space.of(&title.title) { ", " (crate::space::size(used)) }
                                    }
                                }
                                @if title.read > 0 {
                                    button class=(BUTTON) data-prune="read" data-yes="Delete" data-confirm={ "Delete the read chapters of " (title.title) "?" }
                                        aria-label={ "Delete read chapters of " (title.title) } title="Delete read" { (act(icon!("trash3"), "Read")) }
                                }
                                button class=(BUTTON) data-prune="all" data-yes="Delete" data-confirm={ "Delete every downloaded chapter of " (title.title) "?" }
                                    aria-label={ "Delete all downloads of " (title.title) } title="Delete all" { (act(icon!("trash3"), "All")) }
                            }
                        }
                    }
                }
            }
            section class="mt-10" {
                h2 class="border-b border-line pb-2 font-bold" { "New chapters" }
                details class="mt-3 text-sm text-muted" {
                    summary class="cursor-pointer py-2 text-fg" { "Who downloads new chapters by themselves" }
                    p {
                    "Two things download chapters by themselves. "
                    b class="text-fg" { "Suwayomi" } " can download new chapters as a check finds them, for the categories chosen here. These are Suwayomi's settings, so they count there too. "
                    b class="text-fg" { "Mangarove" } " keeps the next "
                    @if ahead == 0 { "chapters" } @else { (ahead) }
                    " chapters downloaded while you read, under " a class="underline" href="/automation" { "Automation" } @if ahead == 0 { " (now off)" } "."
                }
                }
                label class="mt-4 flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                    input type="checkbox" id="auto-download" class="size-5 accent-brand" checked[auto_download] autocomplete="off";
                    "Suwayomi downloads new chapters"
                }
                @let own: Vec<&Category> = categories.iter().filter(|c| c.id != crate::suwayomi::DEFAULT_CATEGORY || categories.len() == 1).collect();
                ul class="mt-2" hidden[!auto_download] id="auto-download-categories" {
                    @for category in &own {
                        li class="flex min-h-11 items-center gap-3 text-sm" {
                            span class="flex-1" { (category.name) }
                            (include_choice(category, "download"))
                        }
                    }
                }
            }
        }
    })
}

/// The queue by title, in its order, with the controls for it.
pub fn queue_list(queue: &[Download], running: bool) -> Html {
    let failed: Vec<&Download> = queue.iter().filter(|d| d.state == "ERROR").collect();
    let mut titles: Vec<(i64, &str, Vec<(usize, &Download)>)> = Vec::new();
    for (place, item) in queue.iter().enumerate() {
        match titles.iter_mut().find(|(id, ..)| *id == item.manga.id) {
            Some((_, _, items)) => items.push((place, item)),
            None => titles.push((item.manga.id, &item.manga.title, vec![(place, item)])),
        }
    }
    html! {
        div class="flex flex-wrap items-center gap-2 text-sm" data-running[running] {
            p class="min-w-0 flex-1 text-muted" {
                @if queue.is_empty() { "Nothing is waiting." }
                @else {
                    (queue.len() - failed.len()) " waiting"
                    @if !failed.is_empty() { ", " span class="text-highlight" { (failed.len()) " failed" } }
                    @if !running { ". Paused." }
                }
            }
            @if !queue.is_empty() {
                @if running { button class=(BUTTON) data-queue="stop" { (icon!("pause-circle")) "Pause" } }
                @else { button class={ (BUTTON) " border border-brand" } data-queue="start" { (icon!("play-fill")) "Go on" } }
                @if !failed.is_empty() {
                    button class=(BUTTON) data-queue="retry" data-chapters=(failed.iter().map(|d| d.chapter.id.to_string()).collect::<Vec<_>>().join(",")) {
                        (icon!("arrow-repeat")) "Try all again"
                    }
                }
                button class=(BUTTON) data-queue="clear" data-yes="Clear" data-confirm={ "Take all " (queue.len()) " chapters out of the queue?" } { (icon!("x-lg")) "Clear" }
            }
        }
        @if queue.is_empty() { p class=(EMPTY) { "Open a title to save chapters to the server." } }
        @for (manga, title, items) in &titles {
            section class="mt-4" data-manga=(manga) {
                div class="flex items-center gap-1 border-b border-line pb-1" {
                    a class="min-w-0 flex-1 truncate font-semibold hover:text-highlight" href={ "/m/" (manga) } { (title) }
                    @if items[0].0 > 0 { button class=(BUTTON) data-queue="first" title="Download these first" { (icon!("arrow-up")) "First" } }
                    button class=(BUTTON) data-queue="cancel_title" title="Cancel all of this title" aria-label={ "Cancel all of " (title) } { (icon!("x-lg")) }
                }
                ul {
                    @for (place, item) in items {
                        li class="queue-row flex items-center gap-2 py-2" draggable="true" data-id=(item.chapter.id) data-place=(place) {
                            span class="drag cursor-grab px-1 text-muted" aria-hidden="true" { "⠿" }
                            div class="min-w-0 flex-1" {
                                p class="truncate text-sm" {
                                    (item.chapter.name)
                                    @if item.state == "ERROR" { span class="text-highlight" { " · failed" @if item.tries > 0 { " after " (item.tries) @if item.tries == 1 { " try" } @else { " tries" } } } }
                                }
                                progress class="mt-1 block h-1 w-full" max="100" value=((item.progress * 100.0).round() as i64) {}
                            }
                            @if item.state == "ERROR" { button class=(BUTTON) data-queue="retry" data-chapters=(item.chapter.id) { (icon!("arrow-clockwise")) "Try again" } }
                            button class=(BUTTON) data-queue="up" aria-label={ "Earlier: " (item.chapter.name) } disabled[*place == 0] { (icon!("arrow-up")) }
                            button class=(BUTTON) data-queue="down" aria-label={ "Later: " (item.chapter.name) } disabled[*place + 1 == queue.len()] { (icon!("arrow-down")) }
                            button class=(BUTTON) data-do="cancel" aria-label={ "Cancel " (item.chapter.name) } { (icon!("x-lg")) }
                        }
                    }
                }
            }
        }
    }
}
