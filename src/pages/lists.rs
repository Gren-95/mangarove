//! Updates, history and bookmarks, and checking for new chapters.
use crate::app::*;
use crate::library::View;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::updates::Day;
use crate::{library, updates};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/updates", get(updates_page))
        .route("/updates/status", get(update_status))
        .route("/api/check", post(check))
        .route("/api/check-settings", post(change_check_settings))
        .route("/history", get(history))
        .route("/bookmarks", get(bookmarks))
}

#[derive(Deserialize)]
pub struct UpdatesQuery {
    #[serde(default)]
    from: usize,
    /// Only unread chapters, unless the address says `unread=0`.
    #[serde(default = "yes", deserialize_with = "library::flag")]
    unread: bool,
}

fn yes() -> bool {
    true
}

pub async fn updates_page(State(app): Shared, settings: Settings, Query(query): Query<UpdatesQuery>) -> Result<Response, Failure> {
    app.settle().await;
    let feed = async { if query.from == 0 { app.latest_updates().await } else { app.api.updates(query.from.min(1_000_000)).await } };
    let ((mut updates, older), mut status, rules, categories, cards) =
        tokio::try_join!(feed, app.api.check(), app.api.check_settings(), app.api.categories(), app.cards())?;
    let privacy = app.privacy(&settings).await;
    updates = crate::groups::once(updates, &cards);
    updates.retain(|update| !privacy.hides(update.manga.id));
    out_of_sight(&mut status, &privacy);
    if query.unread {
        updates.retain(|update| !update.is_read);
    }
    let now = jiff::ZonedDateTime::now();
    let days = updates::by_day(updates, now.time_zone(), now.date());
    let skipped: Vec<(Titled, String)> =
        status.skipped.iter().map(|t| (t.clone(), why_skipped(t.id, &cards, &categories, &rules))).collect();
    let what = what_is_checked(&rules, &categories, status.last, &skipped);
    let stalled = app.stalled(&status);
    let mut frame = app.frame(settings).await;
    let page = |frame: &Frame| updates_view(&days, &status, stalled, older, query.unread, what, frame);
    if query.from > 0 {
        return Ok(page(&frame).into_response());
    }
    // All of it is in sight now, so nothing in the menu is new.
    frame.fresh = 0;
    let seen = format!(
        "{}={}; Path=/; Max-Age=31536000; SameSite=Lax; HttpOnly",
        crate::settings::UPDATES_SEEN_COOKIE,
        now.timestamp().as_second()
    );
    Ok(([(axum::http::header::SET_COOKIE, seen)], page(&frame)).into_response())
}

/// Titles of private categories leave the state of a check too.
fn out_of_sight(status: &mut Check, privacy: &crate::privacy::Privacy) {
    status.failed.retain(|title| !privacy.hides(title.id));
    status.skipped.retain(|title| !privacy.hides(title.id));
}

pub async fn update_status(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let mut status = app.api.check().await?;
    out_of_sight(&mut status, &app.privacy(&settings).await);
    // New chapters come in while a check runs: fetched again in the background, the page shows
    // what is known meanwhile instead of waiting.
    if status.is_running {
        app.library.expire();
        app.updates.expire();
    }
    let stalled = app.stalled(&status);
    Ok(check_status(&status, stalled).into_response())
}

#[derive(Deserialize)]
pub struct CheckBody {
    run: bool,
    /// Only the titles of these categories.
    #[serde(default)]
    categories: Vec<i64>,
}

pub async fn check(State(app): Shared, headers: HeaderMap, Json(body): Json<CheckBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(match (body.run, body.categories.is_empty()) {
        (true, true) => app.api.start_check().await,
        (true, false) => app.api.start_check_of(&body.categories).await,
        (false, _) => app.api.stop_check().await,
    })
}

/// Changes Suwayomi's check and download settings; only the fields given.
pub async fn change_check_settings(State(app): Shared, headers: HeaderMap, Json(changes): Json<serde_json::Value>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let current = match app.api.check_settings().await {
        Ok(current) => current,
        Err(cause) => return outcome(Err(cause)),
    };
    let mut merged = serde_json::to_value(&current).unwrap_or_default();
    for (key, value) in changes.as_object().into_iter().flatten() {
        if merged.get(key).is_some() {
            merged[key] = value.clone();
        }
    }
    let Ok(next) = serde_json::from_value::<CheckSettings>(merged) else { return StatusCode::BAD_REQUEST.into_response() };
    if !INTERVALS.contains(&(next.global_update_interval as u32)) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(app.api.set_check_settings(&next).await)
}

/// Hours between checks on offer; 0 is never.
const INTERVALS: [u32; 6] = [0, 6, 12, 24, 48, 168];

/// Why the last check left a title out, as far as the rules tell.
fn why_skipped(id: i64, cards: &[Card], categories: &[Category], rules: &CheckSettings) -> String {
    let Some(card) = cards.iter().find(|c| c.id == id) else { return tr!("lists-skipped-not-in-library") };
    let mut why = Vec::new();
    for category in categories.iter().filter(|c| c.include_in_update == "EXCLUDE" && card.is_in(c.id)) {
        why.push(tr!("lists-skipped-in-category", category = category.name.as_str()));
    }
    if rules.exclude_completed && matches!(card.status.as_str(), "COMPLETED" | "PUBLISHING_FINISHED") {
        why.push(tr!("lists-skipped-completed"));
    }
    if rules.exclude_not_started && card.last_read_chapter.is_none() {
        why.push(tr!("lists-skipped-not-started"));
    }
    if rules.exclude_entry_with_unread_chapters && card.unread_count > 0 {
        why.push(tr!("lists-skipped-unread"));
    }
    if why.is_empty() { tr!("lists-skipped-by-suwayomi") } else { capitalize(&why.join(&tr!("lists-skipped-separator"))) }
}

/// The first letter a capital, where the script has capitals (Chinese and Japanese stay as they are).
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().collect::<String>() + chars.as_str())
}

/// How often Suwayomi checks, what it leaves out, and why titles were left out last time.
fn what_is_checked(rules: &CheckSettings, categories: &[Category], last: Option<i64>, skipped: &[(Titled, String)]) -> Html {
    let hours = rules.global_update_interval as u32;
    let next = last.filter(|_| hours > 0).and_then(|ms| jiff::Timestamp::from_millisecond(ms + i64::from(hours) * 3_600_000).ok());
    let rule = |name: &str, label: &str, on: bool| {
        html! {
            label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                input type="checkbox" class="size-5 accent-brand" data-rule=(name) checked[on] autocomplete="off"; (label)
            }
        }
    };
    html! {
        (crate::filter_ui::panel("what-is-checked", &tr!("lists-checked-what"), None, html! {
            div class="text-sm" {
                p class="font-medium first-letter:uppercase" {
                    @if hours == 0 {
                        (tr!("lists-checked-never"))
                    } @else if let Some(next) = next {
                        (tr!("lists-checked-every-next", hours = hours, date = crate::i18n::date_at("day-mon-time", next)))
                    } @else {
                        (tr!("lists-checked-every", hours = hours))
                    }
                }
                p class="text-muted" { (tr!("lists-checked-in-suwayomi")) }
                label class="mt-3 flex items-center gap-3" {
                    span class="flex-1" { (tr!("lists-check-by-itself")) }
                    select class=(MENU) data-rule="globalUpdateInterval" autocomplete="off" {
                        @for h in INTERVALS { option value=(h) selected[h == hours] { (match h { 0 => tr!("lists-check-never"), 24 => tr!("lists-check-daily"), 168 => tr!("lists-check-weekly"), h => tr!("lists-check-every", hours = h) }) } }
                    }
                }
                h3 class="mt-4 font-semibold" { (tr!("lists-leave-out")) }
                (rule("excludeCompleted", &tr!("lists-leave-out-completed"), rules.exclude_completed))
                (rule("excludeNotStarted", &tr!("lists-leave-out-not-started"), rules.exclude_not_started))
                (rule("excludeEntryWithUnreadChapters", &tr!("lists-leave-out-unread"), rules.exclude_entry_with_unread_chapters))
                h3 class="mt-4 font-semibold" { (tr!("lists-categories")) }
                ul {
                    @for category in categories {
                        li class="flex min-h-11 items-center gap-2" {
                            span class="flex-1" { (category.name) }
                            (crate::pages::downloads::include_choice(category, "update"))
                            button class=(BUTTON) data-check-category=(category.id) title=(tr!("lists-check-only", category = category.name.as_str())) { (icon!("arrow-repeat")) (tr!("lists-check-category")) }
                        }
                    }
                }
                @if !skipped.is_empty() {
                    h3 class="mt-4 font-semibold" { (tr!("lists-skipped")) }
                    ul {
                        @for (title, why) in skipped {
                            li class="flex items-baseline gap-3 py-1" {
                                a class="min-w-0 flex-1 truncate hover:text-highlight" href={ "/m/" (title.id) } { (title.title) }
                                span class="text-muted" { (why) }
                            }
                        }
                    }
                }
            }
        }))
    }
}

#[derive(Deserialize)]
pub struct ReadQuery {
    #[serde(default)]
    from: usize,
}

pub async fn history(State(app): Shared, settings: Settings, Query(query): Query<ReadQuery>) -> Result<Response, Failure> {
    app.settle().await;
    let (mut chapters, older) = app.api.history(query.from.min(1_000_000)).await?;
    let privacy = app.privacy(&settings).await;
    chapters.retain(|chapter| !privacy.hides(chapter.manga.id));
    app.places.note(chapters.iter().map(|u| (u.id, u.manga.id, u.chapter_number)));
    let now = jiff::ZonedDateTime::now();
    let days = updates::by_day(chapters, now.time_zone(), now.date());
    Ok(history_page(&days, older, &app.frame(settings).await).into_response())
}

pub async fn bookmarks(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    app.settle().await;
    let privacy = app.privacy(&settings).await;
    let mut marked = app.api.bookmarks().await?;
    marked.retain(|chapter| !privacy.hides(chapter.manga.id));
    let days = updates::by_title(marked);
    Ok(bookmarks_page(&days, &app.frame(settings).await).into_response())
}

pub fn updates_view(
    days: &[Day],
    status: &Check,
    stalled: Option<std::time::Duration>,
    older: Option<usize>,
    only_unread: bool,
    what: Html,
    frame: &Frame,
) -> Html {
    layout(
        &tr!("lists-updates"),
        Place::Updates,
        frame,
        &View::default(),
        &["updates.js", "touch.js"],
        html! {
            main class="max-w-6xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" data-only-unread[only_unread] {
                div class="flex items-center gap-1" {
                    h1 class={ (HEADING) " flex-1" } { (tr!("lists-updates")) }
                    (toggle(icon!("circle"), &tr!("lists-unread-only"), only_unread, if only_unread { "/updates?unread=0".into() } else { "/updates".into() }))
                    button type="button" class=(BUTTON) data-open="what-is-checked" aria-haspopup="dialog" aria-label=(tr!("lists-checked-what")) title=(tr!("lists-checked-what")) {
                        (icon!("three-dots"))
                    }
                }
                div id="check" aria-live="polite" { (check_status(status, stalled)) }
                (what)
                @if days.is_empty() {
                    (empty(icon!("bell"), &if only_unread { tr!("lists-updates-none-unread") } else { tr!("lists-updates-none") }, None))
                }
                @for day in days {
                    section class="mt-5" {
                        h2 class=(DAY) { (day.label) span class="text-sm font-normal text-muted" { (tr!("lists-titles", count = day.groups.len())) } }
                        ul class="lg:grid lg:grid-cols-2 lg:items-start lg:gap-x-8" {
                            @for group in &day.groups { (update_row(group)) }
                        }
                    }
                }
                @if let Some(from) = older {
                    p class="pt-8 text-center" { a class=(BUTTON) href={ "/updates?from=" (from) @if !only_unread { "&unread=0" } } { (icon!("clock-history")) (tr!("lists-show-older")) } }
                }
            }
        },
    )
}

const DAY: &str = "flex items-baseline gap-3 border-b border-line pb-2 font-bold";

/// A row about a title. All of it is the way to its chapter (`ROW_LINK`), but for what lies above that.
const ROW: &str = "relative flex items-center gap-3.5 has-[details[open]]:items-start border-b border-line/60 py-3";
const ROW_LINK: &str = "chapter-link block min-w-0 after:absolute after:inset-0 hover:text-highlight";
const ABOVE: &str = "relative z-1";
const DISC: &str = "inline-flex size-11 shrink-0 items-center justify-center rounded-full";

/// The cover in such a row, which leads to the title's page.
fn row_cover(manga: &UpdateManga, unread: usize) -> Html {
    html! {
        a href={ "/m/" (manga.id) } title=(manga.title) class={ "cover w-12 shrink-0 self-start " (ABOVE) } {
            img src={ "/cover/" (manga.id) } alt=(manga.title) width="320" height="480" loading="lazy" decoding="async";
            // Only the number fits on a small cover; the row's link says what is unread.
            @if unread > 0 { span class="obi justify-center px-1 py-px" aria-hidden="true" { b { (unread) } } }
        }
    }
}

/// The other chapters of a row, on request.
fn row_chapters(label: &str, chapters: &[&Update]) -> Html {
    // Marked only where there is something to tell apart.
    let is_mixed = chapters.iter().any(|c| !c.is_read);
    html! {
        details class=(ABOVE) {
            // Only its words can be tapped; the rest of the line belongs to the row.
            summary class="inline-flex min-h-8 cursor-pointer list-none items-center gap-1 text-sm text-muted hover:text-fg" { (label) (icon!("chevron-down")) }
            ul class="flex flex-wrap gap-2 pb-1 pt-1 text-sm" {
                @for chapter in chapters {
                    li class="max-w-full" { a href={ "/r/" (chapter.id) } data-read[chapter.is_read] class="chapter-link inline-flex min-h-10 max-w-full items-center gap-1 rounded-md bg-surface px-3 hover:bg-raised" {
                        @if chapter.is_read && is_mixed { (icon!("check2")) } span class="truncate" { (name_and_page(chapter)) }
                        @if chapter.is_read { span class="sr-only" { " " (tr!("lists-chapter-read")) } }
                    } }
                }
            }
        }
    }
}

/// "Chapter 12", or "Chapter 12, page 7" when it was left there.
fn name_and_page(chapter: &Update) -> String {
    if !chapter.is_read && chapter.last_page_read > 0 {
        tr!("lists-chapter-at-page", chapter = chapter.name.as_str(), page = chapter.last_page_read + 1)
    } else {
        chapter.name.clone()
    }
}

/// A title's new chapters of one day. The row opens the first unread one.
pub fn update_row(group: &[Update]) -> Html {
    let manga = &group[0].manga;
    // Newest first in the feed; reading order is oldest first.
    let chapters: Vec<_> = group.iter().rev().collect();
    let unread = chapters.iter().filter(|c| !c.is_read).count();
    let span = match (chapters.first(), chapters.last()) {
        (Some(first), Some(last)) if chapters.len() > 1 => {
            tr!("lists-chapter-span", first = first.name.as_str(), last = last.name.as_str())
        }
        (Some(only), _) => only.name.clone(),
        _ => String::new(),
    };
    html! {
        // Swiped to the left on a touch screen, its unread chapters are marked read (web/touch.js).
        li class={ "upd touch-pan-y data-read:[&_img]:opacity-55 " (ROW) } data-read[unread == 0] data-name=(manga.title)
            data-swipe=[(unread > 0).then(|| chapters.iter().filter(|c| !c.is_read).map(|c| c.id.to_string()).collect::<Vec<_>>().join(","))] {
            (row_cover(manga, unread))
            div class="min-w-0 flex-1" {
                @if let Some(chapter) = chapters.iter().find(|c| !c.is_read).or(chapters.last()) {
                    a href={ "/r/" (chapter.id) } class=(ROW_LINK) data-read[chapter.is_read] {
                        span class="line-clamp-2 font-semibold leading-snug" { (manga.title) }
                        span class="sr-only" { ": " (if unread > 0 { tr!("lists-read") } else { tr!("lists-read-again") }) ", " (chapter.name) }
                    }
                }
                p class="truncate text-sm text-muted" { (span) }
                @if chapters.len() > 1 { (row_chapters(&tr!("lists-all-chapters", count = chapters.len()), &chapters)) }
            }
            // A picture of what a tap on the row does.
            span class={ (DISC) @if unread > 0 { " bg-raised text-highlight" } @else { " text-muted" } } aria-hidden="true" {
                @if unread > 0 { (icon!("play-fill")) } @else { (icon!("check2")) }
            }
        }
    }
}

/// "25 minutes", "3 hours".
fn time_span(time: std::time::Duration) -> String {
    let minutes = time.as_secs() / 60;
    if minutes < 120 { tr!("common-minutes", count = minutes.max(1)) } else { tr!("common-hours", count = minutes / 60) }
}

pub fn check_status(status: &Check, stalled: Option<std::time::Duration>) -> Html {
    let last = status.last.and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok());
    html! {
        div class="flex min-h-11 items-center gap-1" data-running[status.is_running] {
            div class={ "min-w-0 text-sm text-muted" @if status.is_running { " flex-1" } } {
                @if status.is_running {
                    p { (tr!("lists-checking", finished = status.finished, total = status.total)) }
                    progress class="mt-2 block h-1 w-full" max=(status.total.max(1)) value=(status.finished) {}
                    // Held up: on what, and what to do about it.
                    @if let Some(stalled) = stalled {
                        div class="mt-2 text-highlight" data-stalled role="status" {
                            @for (title, source) in &status.running {
                                p { (tr!("lists-stuck", time = time_span(stalled), title = title.title.as_str(), source = source.as_str())) }
                            }
                            @if status.running.is_empty() { p { (tr!("lists-stuck-unknown", time = time_span(stalled))) } }
                            p class="text-muted" { (tr!("lists-stuck-hint")) }
                        }
                    }
                } @else if let Some(last) = last {
                    p { (tr!("lists-last-checked", date = crate::i18n::date_at("day-mon-time", last))) }
                } @else { p { (tr!("lists-not-checked")) } }
            }
            @if status.is_running {
                button class=(BUTTON) data-check="stop" title=(tr!("lists-check-stop")) { (act(icon!("stop-fill"), &tr!("lists-check-stop"))) }
            } @else {
                button class=(BUTTON) data-check="run" title=(tr!("lists-check-now")) { (icon!("arrow-repeat")) span class="max-md:sr-only" { (tr!("lists-check-now")) } }
            }
        }
        @if !status.is_running && !status.failed.is_empty() {
            details class="text-sm text-muted" {
                summary class="cursor-pointer py-2" { (tr!("lists-failed", count = status.failed.len())) }
                p { a class=(BUTTON) href={ "/move?titles=" (status.failed.iter().map(|m| m.id.to_string()).collect::<Vec<_>>().join(",")) } { (icon!("shuffle")) (tr!("lists-failed-move-all")) } }
                ul class="pb-2" {
                    @for manga in &status.failed {
                        li class="flex items-center" {
                            a href={ "/m/" (manga.id) } class="flex-1 truncate py-2 text-fg" { (manga.title) }
                            a class=(BUTTON) href={ "/m/" (manga.id) "/move" } { (icon!("shuffle")) (tr!("lists-failed-move")) }
                        }
                    }
                }
            }
        }
    }
}

pub fn history_page(days: &[Day], older: Option<usize>, frame: &Frame) -> Html {
    layout(
        &tr!("lists-history"),
        Place::History,
        frame,
        &Default::default(),
        &[],
        html! {
            main class="max-w-5xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                h1 class=(HEADING) { (tr!("lists-history")) }
                @if days.is_empty() { (empty(icon!("clock-history"), &tr!("lists-history-none"), Some(("/", &tr!("common-go-to-library"))))) }
                (day_list(days, history_row))
                @if let Some(from) = older { p class="pt-8 text-center" { a class=(BUTTON) href={ "/history?from=" (from) } { (icon!("clock-history")) (tr!("lists-show-older")) } } }
            }
        },
    )
}

pub fn bookmarks_page(days: &[Day], frame: &Frame) -> Html {
    layout(
        &tr!("lists-bookmarks"),
        Place::Bookmarks,
        frame,
        &Default::default(),
        &[],
        html! {
            main class="max-w-5xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                h1 class=(HEADING) { (tr!("lists-bookmarks")) }
                @if days.is_empty() { (empty(icon!("bookmark"), &tr!("lists-bookmarks-none"), Some(("/", &tr!("common-go-to-library"))))) }
                (day_list(days, bookmark_row))
            }
        },
    )
}

fn day_list(days: &[Day], row: fn(&[Update]) -> Html) -> Html {
    html! {
        @for day in days {
            section class="mt-5" {
                @if !day.label.is_empty() { h2 class=(DAY) { (day.label) } }
                ul class="lg:grid lg:grid-cols-2 lg:items-start lg:gap-x-8" { @for group in &day.groups { (row(group)) } }
            }
        }
    }
}

/// A title read on one day: the row opens the last chapter, the button reads on.
fn history_row(group: &[Update]) -> Html {
    let (last, manga) = (&group[0], &group[0].manga);
    let earlier: Vec<_> = group.iter().skip(1).collect();
    html! {
        li class=(ROW) {
            (row_cover(manga, 0))
            div class="min-w-0 flex-1" {
                a href={ "/r/" (last.id) } class=(ROW_LINK) {
                    span class="line-clamp-2 font-semibold leading-snug" { (manga.title) }
                    span class="block truncate text-sm text-muted" { (name_and_page(last)) }
                }
                @if !earlier.is_empty() { (row_chapters(&tr!("lists-more", count = earlier.len()), &earlier)) }
            }
            a href={ "/m/" (manga.id) "/continue" } aria-label=(tr!("lists-continue", title = manga.title.as_str())) title=(tr!("lists-continue", title = manga.title.as_str()))
                class={ (DISC) " bg-raised text-highlight hover:brightness-125 " (ABOVE) } { (icon!("play-fill")) }
        }
    }
}

/// A title with its bookmarked chapters, all in sight.
fn bookmark_row(group: &[Update]) -> Html {
    let manga = &group[0].manga;
    html! {
        li class=(ROW) {
            (row_cover(manga, 0))
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="block truncate font-semibold hover:text-highlight" { (manga.title) }
                div class="mt-1 flex flex-wrap gap-2 text-sm" {
                    @for chapter in group {
                        a href={ "/r/" (chapter.id) } class="chapter-link inline-flex min-h-11 max-w-full items-center rounded-md bg-surface px-3 hover:bg-raised" data-read[chapter.is_read] {
                            span class="truncate" { (name_and_page(chapter)) }
                        }
                    }
                }
            }
        }
    }
}
