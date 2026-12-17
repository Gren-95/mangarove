//! Updates, history and bookmarks, and checking for new chapters.
use crate::app::*;
use crate::ui::*;
use crate::{library, updates};
use crate::library::View;
use crate::settings::Settings;
use crate::suwayomi::*;
use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use maud::{html, Markup};
use serde::Deserialize;
use crate::updates::Day;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/updates", get(updates_page))
        .route("/updates/status", get(update_status))
        .route("/api/check", post(check))
        .route("/history", get(history))
        .route("/bookmarks", get(bookmarks))
}

#[derive(Deserialize)]
pub struct UpdatesQuery {
    #[serde(default)]
    from: usize,
    #[serde(default, deserialize_with = "library::flag")]
    unread: bool,
}

pub async fn updates_page(State(app): Shared, settings: Settings, Query(query): Query<UpdatesQuery>) -> Result<Response, Failure> {
    app.settle().await;
    let feed = async {
        if query.from == 0 {
            app.latest_updates().await
        } else {
            app.api.updates(query.from.min(1_000_000)).await
        }
    };
    let ((mut updates, older), status) = tokio::try_join!(feed, app.api.check())?;
    if query.unread {
        updates.retain(|update| !update.is_read);
    }
    let now = jiff::Zoned::now();
    let days = updates::by_day(updates, now.time_zone(), now.date());
    Ok(updates_view(&days, &status, older, query.unread, &app.frame(settings).await).into_response())
}

pub async fn update_status(State(app): Shared) -> Result<Response, Failure> {
    let status = app.api.check().await?;
    if status.is_running {
        app.forget();
        app.updates.forget();
    }
    Ok(check_status(&status).into_response())
}

#[derive(Deserialize)]
pub struct CheckBody {
    run: bool,
}

pub async fn check(State(app): Shared, headers: HeaderMap, Json(body): Json<CheckBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(if body.run { app.api.start_check().await } else { app.api.stop_check().await })
}

#[derive(Deserialize)]
pub struct ReadQuery {
    #[serde(default)]
    from: usize,
}

pub async fn history(State(app): Shared, settings: Settings, Query(query): Query<ReadQuery>) -> Result<Response, Failure> {
    app.settle().await;
    let (chapters, older) = app.api.history(query.from.min(1_000_000)).await?;
    let now = jiff::Zoned::now();
    let days = updates::by_day(chapters, now.time_zone(), now.date());
    Ok(history_page(&days, older, &app.frame(settings).await).into_response())
}

pub async fn bookmarks(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    app.settle().await;
    let days = updates::by_title(app.api.bookmarks().await?);
    Ok(bookmarks_page(&days, &app.frame(settings).await).into_response())
}

pub fn updates_view(days: &[Day], status: &Check, older: Option<usize>, only_unread: bool, frame: &Frame) -> Markup {
    layout("Updates", Place::Updates, frame, &View::default(), &["updates.js"], html! {
        main class="max-w-5xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Updates" }
            div id="check" aria-live="polite" class="mt-1" { (check_status(status)) }
            div class="mt-3" { (unread_toggle("/updates", only_unread)) }
            @if days.is_empty() {
                p class=(EMPTY) { @if only_unread { "No unread chapters here." } @else { "No new chapters yet. Use Check now to look for some." } }
            }
            @for day in days {
                section class="mt-8" {
                    h2 class="border-b border-line pb-2 font-bold" { (day.label) }
                    ul class="gap-x-8 lg:grid lg:grid-cols-2" {
                        @for group in &day.groups { (update_row(group)) }
                    }
                }
            }
            @if let Some(from) = older {
                p class="pt-8 text-center" { a class=(BUTTON) href={ "/updates?from=" (from) @if only_unread { "&unread=1" } } { "Show older" } }
            }
        }
    })
}

pub const CHAPTERS_PER_UPDATE: usize = 3;

pub fn update_row(group: &[crate::suwayomi::Update]) -> Markup {
    let manga = &group[0].manga;
    // Newest first in the feed; reading order is oldest first.
    let shown = group.iter().rev().take(CHAPTERS_PER_UPDATE);
    html! {
        li class="flex gap-4 py-3" {
            a href={ "/m/" (manga.id) } tabindex="-1" aria-hidden="true" class="cover w-14 shrink-0 self-start" {
                img src={ "/cover/" (manga.id) } alt="" width="320" height="480" loading="lazy" decoding="async";
            }
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="block truncate font-semibold hover:text-obi" { (manga.title) }
                div class="mt-1 flex flex-wrap gap-2 text-sm" {
                    @for chapter in shown {
                        a href={ "/r/" (chapter.id) } class="chapter-link inline-flex min-h-11 max-w-full items-center rounded-md bg-panel px-3 hover:bg-raised" data-read[chapter.is_read] {
                            span class="truncate" { (chapter.name) }
                            @if chapter.is_read { span class="sr-only" { " (read)" } }
                        }
                    }
                    @if group.len() > CHAPTERS_PER_UPDATE {
                        a href={ "/m/" (manga.id) } class="inline-flex min-h-11 items-center px-2 text-mute hover:text-paper" { (group.len() - CHAPTERS_PER_UPDATE) " more" }
                    }
                }
            }
        }
    }
}

pub fn check_status(status: &Check) -> Markup {
    let last = status.last.and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok());
    html! {
        div class="flex items-center gap-3" data-running[status.is_running] {
            div class="min-w-0 flex-1 text-sm text-mute" {
                @if status.is_running {
                    p { "Checking " (status.finished) " of " (status.total) }
                    progress class="mt-2 block h-1 w-full" max=(status.total.max(1)) value=(status.finished) {}
                } @else if let Some(last) = last {
                    p { "Last checked " (last.to_zoned(jiff::tz::TimeZone::system()).strftime("%-d %b, %H:%M").to_string()) }
                } @else { p { "Not checked yet" } }
            }
            @if status.is_running {
                button class=(BUTTON) data-check="stop" title="Stop" { (act(icon!("stop-fill"), "Stop")) }
            } @else {
                button class=(BUTTON) data-check="run" title="Check now" { (act(icon!("arrow-repeat"), "Check now")) }
            }
        }
        @if !status.is_running && !status.failed.is_empty() {
            details class="text-sm text-mute" {
                summary class="cursor-pointer py-2" { (status.failed.len()) " titles could not be checked" }
                p { a class=(BUTTON) href={ "/move?titles=" (status.failed.iter().map(|m| m.id.to_string()).collect::<Vec<_>>().join(",")) } { (icon!("shuffle")) "Move all of them" } }
                ul class="pb-2" {
                    @for manga in &status.failed {
                        li class="flex items-center" {
                            a href={ "/m/" (manga.id) } class="flex-1 truncate py-2 text-paper" { (manga.title) }
                            a class=(BUTTON) href={ "/m/" (manga.id) "/move" } { "Move" }
                        }
                    }
                }
            }
        }
    }
}

pub fn unread_toggle(path: &str, is_on: bool) -> Markup {
    toggle("Unread only", is_on, if is_on { path.into() } else { format!("{path}?unread=1") })
}

pub fn history_page(days: &[Day], older: Option<usize>, frame: &Frame) -> Markup {
    layout("History", Place::History, frame, &Default::default(), &[], html! {
        main class="max-w-5xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "History" }
            @if days.is_empty() { p class=(EMPTY) { "Chapters you read show up here." } }
            (day_list(days))
            @if let Some(from) = older { p class="pt-8 text-center" { a class=(BUTTON) href={ "/history?from=" (from) } { "Show older" } } }
        }
    })
}

pub fn bookmarks_page(days: &[Day], frame: &Frame) -> Markup {
    layout("Bookmarks", Place::Bookmarks, frame, &Default::default(), &[], html! {
        main class="max-w-5xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Bookmarks" }
            @if days.is_empty() { p class=(EMPTY) { "Bookmark a chapter from its menu or from the reader to find it here." } }
            (day_list(days))
        }
    })
}

pub fn day_list(days: &[Day]) -> Markup {
    html! {
        @for day in days {
            section class="mt-8" {
                @if !day.label.is_empty() { h2 class="border-b border-line pb-2 font-bold" { (day.label) } }
                ul class="gap-x-8 lg:grid lg:grid-cols-2" { @for group in &day.groups { (title_row(group)) } }
            }
        }
    }
}

pub const CHAPTERS_PER_TITLE: usize = 3;

pub fn title_row(group: &[Update]) -> Markup {
    let manga = &group[0].manga;
    html! {
        li class="flex gap-4 py-3" {
            a href={ "/m/" (manga.id) } tabindex="-1" aria-hidden="true" class="cover w-14 shrink-0 self-start" {
                img src={ "/cover/" (manga.id) } alt="" width="320" height="480" loading="lazy" decoding="async";
            }
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="block truncate font-semibold hover:text-obi" { (manga.title) }
                div class="mt-1 flex flex-wrap gap-2 text-sm" {
                    @for chapter in group.iter().take(CHAPTERS_PER_TITLE) {
                        a href={ "/r/" (chapter.id) } class="chapter-link inline-flex min-h-11 max-w-full items-center rounded-md bg-panel px-3 hover:bg-raised" data-read[chapter.is_read] {
                            span class="truncate" { (chapter.name) @if !chapter.is_read && chapter.last_page_read > 0 { ", page " (chapter.last_page_read + 1) } }
                        }
                    }
                    @if group.len() > CHAPTERS_PER_TITLE { span class="inline-flex min-h-11 items-center px-2 text-mute" { (group.len() - CHAPTERS_PER_TITLE) " more" } }
                }
            }
        }
    }
}
