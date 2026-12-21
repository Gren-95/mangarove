//! Updates, history and bookmarks, and checking for new chapters.
use crate::app::*;
use crate::library::View;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::updates::Day;
use crate::{library, updates};
use axum::{
    extract::{Query, State},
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
    Ok(updates_view(&days, &status, stalled, older, query.unread, what, &app.frame(settings).await).into_response())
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
    if why.is_empty() {
        tr!("lists-skipped-by-suwayomi")
    } else {
        capitalize(&why.join(&tr!("lists-skipped-separator")))
    }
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
        details id="what-is-checked" class="upd-rules" {
            summary {
                (icon!("sliders")) " " (tr!("lists-checked-what"))
                span class="text-muted" {
                    " · "
                    @if hours == 0 {
                        (tr!("lists-checked-never"))
                    } @else if let Some(next) = next {
                        (tr!("lists-checked-every-next", hours = hours, date = crate::i18n::date_at("day-mon-time", next)))
                    } @else {
                        (tr!("lists-checked-every", hours = hours))
                    }
                }
            }
            div class="pb-4" {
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
        }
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
        &["updates.js"],
        html! {
            main class="max-w-6xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
                div class="flex flex-wrap items-center gap-x-4 gap-y-2" {
                    h1 class="flex-1 text-2xl font-bold tracking-tight" { (tr!("lists-updates")) }
                    (unread_toggle("/updates", only_unread))
                }
                div id="check" aria-live="polite" class="mt-1" { (check_status(status, stalled)) }
                (what)
                @if days.is_empty() {
                    p class=(EMPTY) { @if only_unread { (tr!("lists-updates-none-unread")) } @else { (tr!("lists-updates-none")) } }
                }
                @for day in days {
                    section class="mt-6" {
                        h2 class="upd-day" { (day.label) span class="text-sm font-normal text-muted" { (tr!("lists-titles", count = day.groups.len())) } }
                        ul class="upd-list" {
                            @for group in &day.groups { (update_row(group)) }
                        }
                    }
                }
                @if let Some(from) = older {
                    p class="pt-8 text-center" { a class=(BUTTON) href={ "/updates?from=" (from) @if only_unread { "&unread=1" } } { (icon!("clock-history")) (tr!("lists-show-older")) } }
                }
            }
        },
    )
}

/// A title's new chapters of one day: the cover with its unread count, what came, and a button to
/// the first unread one. All of them open on request.
pub fn update_row(group: &[crate::suwayomi::Update]) -> Html {
    let manga = &group[0].manga;
    // Newest first in the feed; reading order is oldest first.
    let chapters: Vec<_> = group.iter().rev().collect();
    let unread = chapters.iter().filter(|c| !c.is_read).count();
    let next = chapters.iter().find(|c| !c.is_read).or(chapters.last()).copied();
    let span = match (chapters.first(), chapters.last()) {
        (Some(first), Some(last)) if chapters.len() > 1 => {
            tr!("lists-chapter-span", first = first.name.as_str(), last = last.name.as_str())
        }
        (Some(only), _) => only.name.clone(),
        _ => String::new(),
    };
    html! {
        li class="upd" data-read[unread == 0] {
            a href={ "/m/" (manga.id) } tabindex="-1" aria-hidden="true" class="cover upd-cover" {
                img src={ "/cover/" (manga.id) } alt="" width="320" height="480" loading="lazy" decoding="async";
                // Only the number fits on a small cover; the link is hidden from screen readers, and the
                // button says what is unread.
                @if unread > 0 { span class="obi upd-count" { b { (unread) } } }
            }
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="block truncate font-semibold hover:text-highlight" { (manga.title) }
                p class="truncate text-sm text-muted" { (span) }
                @if chapters.len() > 1 {
                    details class="upd-all" {
                        summary { (tr!("lists-all-chapters", count = chapters.len())) }
                        ul {
                            @for chapter in &chapters {
                                li { a href={ "/r/" (chapter.id) } data-read[chapter.is_read] {
                                    @if chapter.is_read { (icon!("check2")) } (chapter.name)
                                    @if chapter.is_read { span class="sr-only" { " " (tr!("lists-chapter-read")) } }
                                } }
                            }
                        }
                    }
                }
            }
            @if let Some(chapter) = next {
                a href={ "/r/" (chapter.id) } class={ "chapter-link " @if unread > 0 { (PRIMARY) } @else { (BUTTON) } " upd-read" } data-read[chapter.is_read]
                    title=(chapter.name) {
                    @if unread > 0 { (icon!("play-fill")) } @else { (icon!("check2")) }
                    span class="label" { (if unread > 0 { tr!("lists-read") } else { tr!("lists-read-again") }) }
                    span class="sr-only" { ", " (chapter.name) }
                }
            }
        }
    }
}

/// "25 minutes", "3 hours".
fn time_span(time: std::time::Duration) -> String {
    let minutes = time.as_secs() / 60;
    if minutes < 120 {
        tr!("common-minutes", count = minutes.max(1))
    } else {
        tr!("common-hours", count = minutes / 60)
    }
}

pub fn check_status(status: &Check, stalled: Option<std::time::Duration>) -> Html {
    let last = status.last.and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok());
    html! {
        div class="flex items-center gap-3" data-running[status.is_running] {
            div class="min-w-0 flex-1 text-sm text-muted" {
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
                button class=(BUTTON) data-check="run" title=(tr!("lists-check-now")) { (act(icon!("arrow-repeat"), &tr!("lists-check-now"))) }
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

pub fn unread_toggle(path: &str, is_on: bool) -> Html {
    toggle(icon!("circle"), &tr!("lists-unread-only"), is_on, if is_on { path.into() } else { format!("{path}?unread=1") })
}

pub fn history_page(days: &[Day], older: Option<usize>, frame: &Frame) -> Html {
    layout(
        &tr!("lists-history"),
        Place::History,
        frame,
        &Default::default(),
        &[],
        html! {
            main class="max-w-5xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
                h1 class="text-2xl font-bold tracking-tight" { (tr!("lists-history")) }
                @if days.is_empty() { p class=(EMPTY) { (tr!("lists-history-none")) } }
                (day_list(days))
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
            main class="max-w-5xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
                h1 class="text-2xl font-bold tracking-tight" { (tr!("lists-bookmarks")) }
                @if days.is_empty() { p class=(EMPTY) { (tr!("lists-bookmarks-none")) } }
                (day_list(days))
            }
        },
    )
}

pub fn day_list(days: &[Day]) -> Html {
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

pub fn title_row(group: &[Update]) -> Html {
    let manga = &group[0].manga;
    html! {
        li class="flex gap-4 py-3" {
            a href={ "/m/" (manga.id) } tabindex="-1" aria-hidden="true" class="cover w-14 shrink-0 self-start" {
                img src={ "/cover/" (manga.id) } alt="" width="320" height="480" loading="lazy" decoding="async";
            }
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="block truncate font-semibold hover:text-highlight" { (manga.title) }
                div class="mt-1 flex flex-wrap gap-2 text-sm" {
                    @for chapter in group.iter().take(CHAPTERS_PER_TITLE) {
                        a href={ "/r/" (chapter.id) } class="chapter-link inline-flex min-h-11 max-w-full items-center rounded-md bg-surface px-3 hover:bg-raised" data-read[chapter.is_read] {
                            span class="truncate" { @if !chapter.is_read && chapter.last_page_read > 0 { (tr!("lists-chapter-at-page", chapter = chapter.name.as_str(), page = chapter.last_page_read + 1)) } @else { (chapter.name) } }
                        }
                    }
                    @if group.len() > CHAPTERS_PER_TITLE { span class="inline-flex min-h-11 items-center px-2 text-muted" { (tr!("lists-more", count = group.len() - CHAPTERS_PER_TITLE)) } }
                }
            }
        }
    }
}
