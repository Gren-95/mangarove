//! Downloads: the queue and freeing space.
use crate::app::*;
use crate::library::View;
use crate::prune;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use maud::{Html, html};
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
    let (mut queue, mut stored, running, categories, rules) = tokio::try_join!(
        app.api.downloads(),
        app.api.stored(),
        app.api.downloader_running(),
        app.api.categories(),
        app.api.check_settings()
    )?;
    let privacy = app.privacy(&settings).await;
    queue.retain(|d| !privacy.hides(d.manga.id));
    let all = stored.len();
    stored.retain(|s| !privacy.hides(s.manga.id));
    let is_whole = stored.len() == all;
    let categories = privacy.categories(categories);
    let mut shelf = prune::summary(&stored);
    let config = app.automation.config().await;
    let ahead = config.ahead;
    let own = app.automation.own_downloads().await;
    let dir = app.automation.downloads_dir().map(std::path::Path::to_path_buf);
    let dir_is_set = dir.is_some();
    // Counting a large downloads folder never holds the page up for long.
    let measured = tokio::time::timeout(
        std::time::Duration::from_secs(3),
        tokio::task::spawn_blocking(move || dir.map(|dir| (crate::space::disk(&dir), crate::space::per_title(&dir)))),
    )
    .await
    .ok()
    .and_then(Result::ok)
    .flatten();
    let mut space = Space {
        is_measurable: dir_is_set,
        used: None,
        own: stored.iter().filter(|c| own.contains(&c.id)).count(),
        limit: config.limit,
        held: app.automation.held().await,
        disk: measured.as_ref().and_then(|(disk, _)| *disk),
        sizes: measured.as_ref().map(|(_, sizes)| sizes.clone()).unwrap_or_default(),
    };
    if measured.is_some() {
        // What lies in the folder for titles no longer in the list counts too, unless some are out of
        // sight: then only what is shown.
        space.used = Some(if is_whole {
            space.sizes.iter().map(|(_, size)| size).sum()
        } else {
            shelf.iter().filter_map(|t| space.of(&t.title)).sum()
        });
        // The largest first.
        shelf.sort_by_key(|t| std::cmp::Reverse(space.of(&t.title).unwrap_or(0)));
    }
    let mut frame = app.frame(settings).await;
    // The queue is here already, so the menu counts it as it is now.
    let failed = queue.iter().filter(|d| d.state == "ERROR").count();
    frame.downloads = (queue.len() - failed, failed);
    frame.work = app.work_lines(&frame.privacy, Some(frame.downloads.0));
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
    First {
        manga: i64,
    },
    CancelTitle {
        manga: i64,
    },
    Move {
        chapter: i64,
        to: usize,
    },
    /// Failed ones: out of the queue and in again, so they are tried anew.
    Retry {
        chapters: Vec<i64>,
    },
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
            option value="UNSET" selected[current == "UNSET"] { (tr!("downloads-include-unset")) }
            option value="INCLUDE" selected[current == "INCLUDE"] { (tr!("downloads-include-always")) }
            option value="EXCLUDE" selected[current == "EXCLUDE"] { (tr!("downloads-include-never")) }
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
    /// What the downloads take, where the folder can be seen and was counted in time.
    pub used: Option<u64>,
    /// Whether Mangarove was given the downloads folder.
    pub is_measurable: bool,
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
    let automation = || html! { a class="underline" href="/automation" { (tr!("downloads-automation")) } };
    layout(
        &tr!("downloads-title"),
        Place::Downloads,
        frame,
        &View::default(),
        &["downloads.js"],
        html! {
            main class="max-w-3xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                div class="flex items-center gap-1" {
                    h1 class={ (HEADING) " flex-1" } { (tr!("downloads-title")) }
                    @if total > 0 {
                        button type="button" class=(BUTTON) data-open="downloads-more" aria-haspopup="dialog" aria-label=(tr!("common-more")) title=(tr!("common-more")) { (icon!("three-dots")) }
                    }
                }
                @if total > 0 {
                    (crate::filter_ui::panel("downloads-more", &tr!("downloads-title"), None, html! {
                        button class=(MENU_LINE) data-prune="read" disabled[read == 0] data-yes=(tr!("downloads-delete-yes")) data-confirm=(tr!("downloads-delete-read-confirm", count = read)) {
                            (icon!("check2")) (tr!("downloads-delete-read")) span class="ml-auto tabular-nums text-muted" { (read) }
                        }
                        button class=(MENU_LINE) data-prune="all" data-yes=(tr!("downloads-delete-yes")) data-confirm=(tr!("downloads-delete-all-confirm", count = total)) {
                            (icon!("trash3")) (tr!("downloads-delete-all")) span class="ml-auto tabular-nums text-muted" { (total) }
                        }
                    }))
                }
                (space_card(space, total, stored.len(), read))
                @if let Some(why) = &space.held {
                    p id="held" role="status" class="mt-3 rounded-md bg-surface p-3 text-sm text-highlight" {
                        (tr_html!("downloads-held", link = automation(); why = why))
                    }
                }
                div id="queue" data-poll="/downloads/list" class="mt-6" { (queue_list(queue, running)) }
                @if !stored.is_empty() {
                    section id="stored" class="mt-8" {
                        h2 class="border-b border-line pb-2 font-bold max-md:hidden" { (tr!("downloads-stored-heading")) }
                        (Fold {
                            key: "stored",
                            symbol: icon!("database"),
                            name: &tr!("downloads-stored-heading"),
                            note: fold_count(stored.len()),
                            everywhere: false,
                            is_open: frame.settings.is_unfolded("stored"),
                        }
                        .around(html! { ul { @for title in stored { (stored_row(title, space.of(&title.title))) } } }))
                        // Its heading and questions are those of the title it was opened for (web/downloads.js).
                        (crate::filter_ui::panel("stored-menu", "", None, html! {
                            button class=(MENU_LINE) data-prune="read" data-yes=(tr!("downloads-delete-yes")) { (icon!("check2")) (tr!("downloads-delete-read")) }
                            button class=(MENU_LINE) data-prune="all" data-yes=(tr!("downloads-delete-yes")) { (icon!("trash3")) (tr!("downloads-delete-all")) }
                        }))
                    }
                }
                section class="md:mt-8" {
                    h2 class="border-b border-line pb-2 font-bold max-md:hidden" { (tr!("downloads-new-heading")) }
                    (Fold {
                        key: "new-chapters",
                        symbol: icon!("cloud-download"),
                        name: &tr!("downloads-new-heading"),
                        note: html! {},
                        everywhere: false,
                        is_open: frame.settings.is_unfolded("new-chapters"),
                    }
                    .around(html! {
                    details class="mt-3 text-sm text-muted" {
                        summary class="cursor-pointer py-2 text-fg" { (tr!("downloads-new-who")) }
                        p {
                            (tr_html!("downloads-new-explain",
                                suwayomi = html! { b class="text-fg" { "Suwayomi" } }, mangarove = html! { b class="text-fg" { "Mangarove" } }, link = automation();
                                ahead = ahead))
                        }
                    }
                    label class="mt-4 flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                        input type="checkbox" id="auto-download" class="size-5 accent-brand" checked[auto_download] autocomplete="off";
                        (tr!("downloads-new-suwayomi"))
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
                    }))
                }
            }
        },
    )
}

/// What the downloads take, and what is left on their disk.
fn space_card(space: &Space, total: usize, titles: usize, read: usize) -> Html {
    let disk = space.disk.as_ref();
    html! {
        section id="space" class="mt-4 rounded-xl border border-line bg-surface p-4 sm:p-5" {
            @if total == 0 { p class="font-semibold" { (tr!("downloads-stored-none")) } }
            @else {
                @if let Some(used) = space.used { p id="space-used" class="text-3xl font-extrabold tracking-tight tabular-nums" { (crate::space::size(used)) } }
                p class={ @if space.used.is_some() { "mt-1 text-sm text-muted" } @else { "font-semibold" } } { (tr!("downloads-stored-summary", count = total, titles = titles, read = read)) }
            }
            @if let Some(disk) = disk {
                (disk_bar(space.used.unwrap_or(0), disk))
                p class="mt-2 text-sm text-muted" {
                    @if disk.is_nearly_full() {
                        (tr_html!("downloads-disk-full", warning = html! { span class="text-highlight" { (tr!("downloads-disk-nearly-full")) } };
                            free = crate::space::size(disk.free), total = crate::space::size(disk.total)))
                    } @else {
                        (tr!("downloads-disk", free = crate::space::size(disk.free), total = crate::space::size(disk.total)))
                    }
                }
            } @else if !space.is_measurable && total > 0 {
                p class="mt-2 text-sm text-muted" {
                    a class="underline" href={ (REPOSITORY) "/blob/main/docs/configuration.md#where-mangarove-listens-and-keeps-its-data" } { (tr!("downloads-space-how")) }
                }
            }
            @if space.limit > 0 { p class="mt-1 text-sm text-muted" { (tr!("downloads-own-limit", count = space.own, limit = space.limit)) } }
            @else if space.own > 0 { p class="mt-1 text-sm text-muted" { (tr!("downloads-own", count = space.own)) } }
        }
    }
}

/// The disk as a bar: the downloads, then everything else on it. The words below say the same.
fn disk_bar(used: u64, disk: &crate::space::Disk) -> Html {
    let part = |bytes: u64| (bytes as f64 / disk.total.max(1) as f64 * 1000.0).round() as u64;
    // Never too thin to be seen.
    let own = if used == 0 { 0 } else { part(used).max(8) };
    let taken = part(disk.total.saturating_sub(disk.free)).clamp(own, 1000);
    html! {
        svg class="mt-4 block h-2 w-full overflow-hidden rounded-full bg-raised" viewBox="0 0 1000 1" preserveAspectRatio="none" aria-hidden="true" {
            rect class="fill-muted/50" width=(taken) height="1" {}
            rect class="fill-brand" width=(own) height="1" {}
        }
    }
}

/// The small cover before a title.
fn row_cover(manga: i64) -> Html {
    html! {
        a href={ "/m/" (manga) } tabindex="-1" aria-hidden="true" class="cover w-10 shrink-0" { img src={ "/cover/" (manga) } alt="" width="320" height="480" loading="lazy" decoding="async"; }
    }
}

fn stored_row(title: &prune::Title, used: Option<u64>) -> Html {
    html! {
        li class="flex items-center gap-3.5 border-b border-line/60 py-2.5" data-id=(title.id) data-name=(title.title) data-spare=(title.read)
            data-sure-read=(tr!("downloads-title-delete-read-confirm", title = &title.title)) data-sure-all=(tr!("downloads-title-delete-all-confirm", title = &title.title)) {
            (row_cover(title.id))
            div class="min-w-0 flex-1" {
                a class="block truncate font-medium hover:text-highlight" href={ "/m/" (title.id) } { (title.title) }
                p class="truncate text-sm text-muted" { (tr!("downloads-title-chapters", count = title.total, read = title.read)) }
            }
            @if let Some(used) = used { span class="shrink-0 text-sm tabular-nums text-muted" { (crate::space::size(used)) } }
            button type="button" class={ (BUTTON) " -mr-2" } data-open="stored-menu" aria-haspopup="dialog" aria-label=(tr!("title-more-for", chapter = &title.title)) title=(tr!("common-more")) { (icon!("three-dots-vertical")) }
        }
    }
}

/// Downloads grouped by title: its id, its name, and each download with its place in the queue.
type ByTitle<'a> = Vec<(i64, &'a str, Vec<(usize, &'a Download)>)>;

/// The queue by title, in its order, with the controls for it.
pub fn queue_list(queue: &[Download], running: bool) -> Html {
    let failed: Vec<&Download> = queue.iter().filter(|d| d.state == "ERROR").collect();
    let mut titles: ByTitle = Vec::new();
    for (place, item) in queue.iter().enumerate() {
        match titles.iter_mut().find(|(id, ..)| *id == item.manga.id) {
            Some((_, _, items)) => items.push((place, item)),
            None => titles.push((item.manga.id, &item.manga.title, vec![(place, item)])),
        }
    }
    let waiting = if failed.is_empty() {
        html! { (tr!("downloads-queue-waiting", count = queue.len())) }
    } else {
        let marked = html! { span class="text-highlight" { (tr!("downloads-queue-failed", count = failed.len())) } };
        tr_html!("downloads-queue-waiting-failed", failed = marked; count = queue.len() - failed.len())
    };
    if queue.is_empty() {
        return html! { p class="text-sm text-muted" { (tr!("downloads-queue-empty")) " " (tr!("downloads-queue-hint")) } };
    }
    html! {
        div class="flex min-h-11 items-center gap-1 border-b border-line pb-1" data-running[running] {
            h2 class="min-w-0 flex-1 font-bold" { @if running { (waiting) } @else { (tr_html!("downloads-queue-paused", waiting = waiting)) } }
            @if !failed.is_empty() {
                button class=(BUTTON) data-queue="retry" data-chapters=(failed.iter().map(|d| d.chapter.id.to_string()).collect::<Vec<_>>().join(",")) aria-label=(tr!("downloads-queue-retry-all")) title=(tr!("downloads-queue-retry-all")) {
                    (icon!("arrow-repeat"))
                }
            }
            @if running { button class=(BUTTON) data-queue="stop" { (icon!("pause-circle")) (tr!("downloads-queue-pause")) } }
            @else { button class={ (BUTTON) " border border-brand" } data-queue="start" { (icon!("play-fill")) (tr!("downloads-queue-resume")) } }
            button class={ (BUTTON) " -mr-2" } data-queue="clear" aria-label=(tr!("downloads-queue-clear")) title=(tr!("downloads-queue-clear")) data-yes=(tr!("downloads-queue-clear-yes")) data-confirm=(tr!("downloads-queue-clear-confirm", count = queue.len())) {
                (icon!("trash3"))
            }
        }
        @for (manga, title, items) in &titles {
            @let broken = items.iter().filter(|(_, d)| d.state == "ERROR").count();
            @let list = format!("queue-{manga}");
            section class="border-b border-line/60 py-2.5" data-manga=(manga) {
                div class="flex items-center gap-3.5" {
                    (row_cover(*manga))
                    div class="min-w-0 flex-1" {
                        a class="block truncate font-medium hover:text-highlight" href={ "/m/" (manga) } { (title) }
                        p class="truncate text-sm text-muted" {
                            (tr!("downloads-title-chapters", count = items.len(), read = 0))
                            @if broken > 0 { ", " span class="text-highlight" { (tr!("downloads-queue-failed", count = broken)) } }
                        }
                        progress class="mt-1.5 block h-1 w-full" aria-label=(title) max="100" value=((items.iter().map(|(_, d)| d.progress * 100.0).sum::<f64>() / items.len() as f64).round() as i64) {}
                    }
                    div class="-mr-2 flex shrink-0" {
                        @if items[0].0 > 0 { button class=(BUTTON) data-queue="first" aria-label={ (tr!("downloads-queue-first-title")) ": " (title) } title=(tr!("downloads-queue-first-title")) { (icon!("arrow-up")) } }
                        button class=(BUTTON) data-queue="cancel_title" title=(tr!("downloads-queue-cancel-title")) aria-label=(tr!("downloads-queue-cancel-label", title = *title)) { (icon!("x-lg")) }
                        // Its chapters, kept open while the list follows the queue (web/downloads.js).
                        button class={ (BUTTON) " aria-expanded:[&>svg]:rotate-180" } data-queue="chapters" aria-expanded="false" aria-controls=(list) aria-label=(tr!("downloads-queue-chapters", title = *title)) title=(tr!("downloads-queue-chapters", title = *title)) { (icon!("chevron-down")) }
                    }
                }
                ul id=(list) hidden class="mt-1 sm:pl-13" {
                    @for (place, item) in items {
                        li class="queue-row flex items-center py-0.5" draggable="true" data-id=(item.chapter.id) data-place=(place) {
                            span class="cursor-grab px-1 text-muted max-md:hidden" aria-hidden="true" { (icon!("grip-vertical")) }
                            div class="min-w-0 flex-1" {
                                p class="truncate text-sm" {
                                    (item.chapter.name)
                                    @if item.state == "ERROR" {
                                        span class="text-highlight" {
                                            " "
                                            @if item.tries > 0 { (tr!("downloads-item-failed-after", tries = item.tries)) } @else { (tr!("downloads-item-failed")) }
                                        }
                                    }
                                }
                                @if item.progress > 0.0 { progress class="mt-1 block h-1 w-full" aria-label=(item.chapter.name) max="100" value=((item.progress * 100.0).round() as i64) {} }
                            }
                            @if item.state == "ERROR" { button class=(BUTTON) data-queue="retry" data-chapters=(item.chapter.id) { (icon!("arrow-clockwise")) (tr!("downloads-item-retry")) } }
                            button class=(BUTTON) data-queue="up" aria-label=(tr!("downloads-item-earlier", chapter = &item.chapter.name)) disabled[*place == 0] { (icon!("arrow-up")) }
                            button class=(BUTTON) data-queue="down" aria-label=(tr!("downloads-item-later", chapter = &item.chapter.name)) disabled[*place + 1 == queue.len()] {
                                (icon!("arrow-down"))
                            }
                            button class=(BUTTON) data-do="cancel" aria-label=(tr!("downloads-item-cancel", chapter = &item.chapter.name)) { (icon!("x-lg")) }
                        }
                    }
                }
            }
        }
    }
}
