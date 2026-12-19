//! Trackers: signing in under Settings, and on a title's page (Other) its links, found and
//! changed there. Suwayomi keeps the sign ins and the links; see src/tracking.rs for progress.
use crate::app::*;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::tracking::{behind, last_read, to_take_over};
use crate::ui::*;
use axum::{
    extract::{Path, State},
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
        .route("/m/{id}/tracking", get(part).post(change))
        .route("/tracker-icon/{id}", get(icon))
        .route("/api/trackers", post(sign))
        .route("/trackers/signed-in", get(signed_in))
}

async fn icon(State(app): Shared, Path(id): Path<i64>) -> Response {
    match app.api.tracker_icon(id).await {
        Ok((mime, bytes)) => picture(&mime, PAGE_CACHE, bytes.into()),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

fn tracker_icon(tracker: &Tracker) -> Html {
    html! { img src={ "/tracker-icon/" (tracker.id) } alt="" width="20" height="20" loading="lazy" class="size-5 shrink-0 rounded"; }
}

/* ---- signing in, under Settings ---- */

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Sign {
    /// The address the tracker sent the browser back to, which holds the sign in.
    Oauth { tracker: i64, callback: String },
    Login { tracker: i64, username: String, password: String },
    Logout { tracker: i64 },
}

/// Answers with a sentence to show when it did not work. What was typed never shows up again.
async fn sign(State(app): Shared, headers: HeaderMap, Json(sign): Json<Sign>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match sign {
        Sign::Oauth { tracker, callback } => app.api.login_tracker_oauth(tracker, &callback).await.and_then(signed),
        Sign::Login { tracker, username, password } => app.api.login_tracker_credentials(tracker, &username, &password).await.and_then(signed),
        Sign::Logout { tracker } => app.api.logout_tracker(tracker).await,
    };
    app.tracking.forget();
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(cause) => (StatusCode::BAD_GATEWAY, cause).into_response(),
    }
}

fn signed(is_in: bool) -> Res<()> {
    if is_in { Ok(()) } else { Err("The tracker did not accept the sign in".into()) }
}

/// Where a tracker's site sends the browser back after signing in. web/settings.js hands the
/// address to Suwayomi and goes on to Settings.
async fn signed_in(State(app): Shared, settings: Settings) -> Response {
    let frame = app.frame(settings).await;
    layout("Signing in", Place::Settings, &frame, &Default::default(), &["settings.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            p id="tracker-callback" role="status" class="text-muted" { "Signing in…" }
        }
    })
    .into_response()
}

pub fn trackers_settings(trackers: &Res<Vec<Tracker>>) -> Html {
    html! {
        details id="trackers" class="settings-section" {
            (section_head(icon!("bookmark-check-fill"), "Trackers"))
            p class="text-sm text-muted" {
                "Keeps your reading lists on these sites up to date as you read. Link a title to them on its page, under Other."
            }
            @match trackers {
                Err(_) => p class="mt-3 text-sm text-highlight" role="alert" { "Suwayomi did not say which trackers it has. Try again later." },
                Ok(list) if list.is_empty() => p class="mt-3 text-sm text-muted" { "This Suwayomi has no trackers." },
                Ok(list) => ul id="trackers-list" class="mt-2 divide-y divide-line" {
                    @for tracker in list {
                        li class="py-3" data-tracker=(tracker.id) data-name=(tracker.name) {
                            div class="flex flex-wrap items-center gap-x-3 gap-y-1" {
                                (tracker_icon(tracker))
                                span class="font-medium" { (tracker.name) }
                                @if tracker.is_logged_in && tracker.is_token_expired {
                                    span class="text-sm text-highlight" role="alert" { "The sign in has expired. Sign in again." }
                                } @else if tracker.is_logged_in {
                                    span class="text-sm text-muted" { "Signed in" }
                                } @else {
                                    span class="text-sm text-muted" { "Not signed in" }
                                }
                                span class="ml-auto flex gap-1" {
                                    @if tracker.is_logged_in {
                                        button type="button" class=(BUTTON) data-tracker-logout { (icon!("power")) "Sign out" }
                                    }
                                    @if let Some(url) = tracker.auth_url.as_ref().filter(|_| !tracker.is_usable()) {
                                        button type="button" class={ (BUTTON) " border border-line" } data-tracker-auth=(url) { (icon!("box-arrow-up-right")) "Sign in on " (tracker.name) }
                                    }
                                }
                            }
                            @if tracker.auth_url.is_none() && !tracker.is_usable() {
                                form class="mt-2 flex flex-wrap items-center gap-2" data-tracker-login {
                                    input class=(FIELD) name="username" autocomplete="username" required placeholder="Name" aria-label={ "Name on " (tracker.name) };
                                    input class=(FIELD) name="password" type="password" autocomplete="current-password" required placeholder="Password" aria-label={ "Password on " (tracker.name) };
                                    button class={ (BUTTON) " border border-line" } { (icon!("key")) "Sign in" }
                                }
                            }
                        }
                    }
                },
            }
            p class="mt-2 text-sm text-muted" { "Names, passwords and sign ins go to Suwayomi, which keeps them. Mangarove does not." }
        }
    }
}

/* ---- a title's links ---- */

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Change {
    Search { tracker: i64, q: String },
    /// Links the title to what a search found; only ever asked for by a person.
    Bind { tracker: i64, remote: String, #[serde(default)] private: bool },
    Update {
        record: i64,
        status: Option<i64>,
        chapter: Option<f64>,
        score: Option<String>,
        start: Option<String>,
        finish: Option<String>,
        private: Option<bool>,
    },
    Unbind { record: i64, #[serde(default)] remove: bool },
    /// Sends the progress again.
    Send,
    /// Reads a link again from its tracker.
    Refresh { record: i64 },
    /// Marks chapters read up to a tracker's progress.
    Take { upto: f64 },
}

/// A search on one tracker, shown under it.
struct Found {
    tracker: i64,
    q: String,
    results: Res<Vec<TrackSearch>>,
}

async fn part(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    if app.privacy(&settings).await.hides(id) {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    section(&app, id, None, None).await
}

async fn change(State(app): Shared, settings: Settings, headers: HeaderMap, Path(id): Path<i64>, Json(change): Json<Change>) -> Result<Response, Failure> {
    if !is_own_request(&headers) || app.privacy(&settings).await.hides(id) {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    let api = &app.api;
    let mut found = None;
    let result: Res<()> = match change {
        Change::Search { tracker, q } => {
            let q = q.trim().chars().take(200).collect::<String>();
            found = Some(Found { tracker, results: api.search_tracker(tracker, &q).await, q });
            Ok(())
        }
        Change::Bind { tracker, remote, private } => {
            let done = api.bind_track(id, tracker, &remote, private).await;
            if done.is_ok() {
                let _ = app.tracking.send(api, id).await;
            }
            done
        }
        Change::Update { record, status, chapter, score, start, finish, private } => {
            let change = TrackChange {
                status,
                last_chapter_read: chapter.filter(|n| n.is_finite() && *n >= 0.0),
                score_string: score,
                start_date: start.map(|d| day_to_ms(&d)),
                finish_date: finish.map(|d| day_to_ms(&d)),
                private,
            };
            api.update_track(record, &change).await
        }
        Change::Unbind { record, remove } => api.unbind_track(record, remove).await,
        Change::Send => app.tracking.send(api, id).await.map(drop),
        Change::Refresh { record } => api.fetch_track(record).await,
        Change::Take { upto } => {
            let manga = api.manga(id).await?;
            let ids: Vec<i64> = to_take_over(&manga.chapters.nodes, upto).iter().map(|c| c.id).collect();
            if ids.is_empty() {
                Ok(())
            } else {
                let done = api.set_read(&ids, true).await;
                if done.is_ok() {
                    app.mark_updates(&ids, true);
                    app.saving.mark_changed();
                }
                done
            }
        }
    };
    let error = result.err().map(|cause| {
        eprintln!("trackers: {cause}");
        "That did not reach the tracker. Try again later.".to_string()
    });
    section(&app, id, found, error).await
}

/// "2024-05-01" as ms at the start of that day here; empty for none.
fn day_to_ms(day: &str) -> String {
    let at = day.trim().parse::<jiff::civil::Date>().ok().and_then(|d| d.at(0, 0, 0, 0).to_zoned_datetime(jiff::tz::TimeZone::system()).ok());
    at.map_or("0".into(), |z| z.timestamp().as_millisecond().to_string())
}

/// ms as "2024-05-01", empty for none.
fn ms_to_day(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    jiff::Timestamp::from_millisecond(ms).map(|t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).date().to_string()).unwrap_or_default()
}

fn number(n: f64) -> String {
    format!("{n}")
}

/// What taking over marks read, said before it is done.
fn take_over_text(chapters: &[&Chapter]) -> String {
    let first = chapters.first().map_or(0.0, |c| c.chapter_number);
    let end = chapters.last().map_or(0.0, |c| c.chapter_number);
    match chapters.len() {
        1 => format!("Marks chapter {} read here.", number(first)),
        n => format!("Marks {n} chapters read here, chapters {} to {}.", number(first), number(end)),
    }
}

/// The likeliest of what a search found: the same name, letters and digits only, else the first.
fn best(results: &[TrackSearch], title: &str) -> Option<usize> {
    let plain = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let wanted = plain(title);
    results.iter().position(|r| plain(&r.title) == wanted).or(if results.is_empty() { None } else { Some(0) })
}

async fn section(app: &App, id: i64, found: Option<Found>, error: Option<String>) -> Result<Response, Failure> {
    // Read fresh, so a sign in that just expired shows.
    let (trackers, records, manga) = tokio::join!(app.api.trackers(), app.api.track_records(id), app.api.manga(id));
    let manga = manga?;
    let (trackers, records) = match (trackers, records) {
        (Ok(t), Ok(r)) => (t, r),
        _ => return Ok(html! { p class="text-sm text-highlight" role="alert" { "Suwayomi did not say what is tracked. Try again later." } }.into_response()),
    };
    let last = last_read(manga.chapters.nodes.iter().filter(|c| c.is_read).map(|c| c.chapter_number));
    let lagging = behind(&records, last);
    Ok(html! {
        h2 class="text-sm font-semibold" { "Tracking" }
        @if let Some(error) = &error { p class="mt-2 text-sm text-highlight" role="alert" { (error) } }
        @if records.is_empty() && !trackers.iter().any(|t| t.is_usable()) {
            p class="mt-1 text-sm text-muted" {
                "Keep your reading list on AniList and other sites up to date: sign in to them in "
                a class="underline hover:text-fg" href="/settings#trackers" { "Settings, under Trackers" } "."
            }
        }
        @for record in &records {
            @if let Some(tracker) = trackers.iter().find(|t| t.id == record.tracker_id) {
                (record_html(tracker, record, last, lagging.iter().any(|r| r.id == record.id), &manga.chapters.nodes))
            }
        }
        @let unlinked: Vec<&Tracker> = trackers.iter().filter(|t| t.is_usable() && !records.iter().any(|r| r.tracker_id == t.id)).collect();
        @if !unlinked.is_empty() {
            div class="-ml-3 mt-2 flex flex-wrap gap-x-2" {
                @for tracker in &unlinked {
                    button type="button" class=(BUTTON) data-track-op="search" data-tracker=(tracker.id) data-q=(manga.title) {
                        (tracker_icon(tracker)) "Find on " (tracker.name)
                    }
                }
            }
        }
        @if let Some(found) = &found {
            @if let Some(tracker) = trackers.iter().find(|t| t.id == found.tracker) {
                (search_html(tracker, found, &manga.title))
            }
        }
    }
    .into_response())
}

fn record_html(tracker: &Tracker, record: &TrackRecord, last: f64, is_behind: bool, chapters: &[Chapter]) -> Html {
    let ahead = to_take_over(chapters, record.last_chapter_read);
    let score = Some(record.display_score.as_str()).filter(|s| !s.is_empty() && *s != "0" && *s != "-");
    html! {
        article class="mt-3 rounded-md border border-line p-3" data-record=(record.id) data-tracker-name=(tracker.name) {
            div class="flex flex-wrap items-center gap-x-2" {
                (tracker_icon(tracker))
                span class="font-medium" { (tracker.name) }
                @if !record.remote_url.is_empty() {
                    a class="inline-flex min-h-8 items-center gap-1 text-sm text-muted underline hover:text-fg" href=(record.remote_url) target="_blank" rel="noopener noreferrer" {
                        (record.title) " " (icon!("box-arrow-up-right"))
                    }
                }
            }
            p class="mt-1 text-sm text-muted" data-track-summary {
                (tracker.status_name(record.status))
                ", chapter " (number(record.last_chapter_read))
                @if record.total_chapters > 0 { " of " (record.total_chapters) }
                @if let Some(score) = score { ", score " (score) }
            }
            @if tracker.is_logged_in && tracker.is_token_expired {
                p class="mt-1 text-sm text-highlight" role="alert" {
                    "The sign in to " (tracker.name) " has expired, so progress waits. "
                    a class="underline" href="/settings#trackers" { "Sign in again" } "."
                }
            } @else if !tracker.is_logged_in {
                p class="mt-1 text-sm text-highlight" role="alert" {
                    "Not signed in to " (tracker.name) ", so progress waits. "
                    a class="underline" href="/settings#trackers" { "Sign in" } "."
                }
            } @else if is_behind {
                p class="mt-1 flex flex-wrap items-center gap-x-2 text-sm text-highlight" data-unsent {
                    "Read here up to chapter " (number(last)) ", but " (tracker.name) " did not take it yet."
                    button type="button" class={ (BUTTON) " -ml-3" } data-track-op="send" { (icon!("send")) "Send now" }
                }
            }
            @if !ahead.is_empty() {
                p class="mt-1 flex flex-wrap items-center gap-x-2 text-sm" {
                    (tracker.name) " is further, at chapter " (number(record.last_chapter_read)) "."
                    button type="button" class={ (BUTTON) " -ml-3" } data-track-op="take" data-upto=(record.last_chapter_read) data-what=(take_over_text(&ahead)) {
                        (icon!("check2-all")) "Mark them read here"
                    }
                }
            }
            details class="mt-1" {
                summary class="inline-flex min-h-11 cursor-pointer items-center gap-2 text-sm text-muted hover:text-fg" { (icon!("pencil")) "Change" }
                form class="mt-2 grid gap-3 sm:grid-cols-2" data-track-update=(record.id) {
                    label class="grid gap-1 text-sm" { "Status"
                        select class=(FIELD) name="status" {
                            @for status in &tracker.statuses { option value=(status.value) selected[status.value == record.status] { (status.name) } }
                        }
                    }
                    label class="grid gap-1 text-sm" { "Last chapter read"
                        input class=(FIELD) name="chapter" type="number" min="0" step="any" inputmode="decimal" value=(number(record.last_chapter_read));
                    }
                    @if !tracker.scores.is_empty() {
                        label class="grid gap-1 text-sm" { "Score"
                            select class=(FIELD) name="score" {
                                @for score in &tracker.scores { option value=(score) selected[*score == record.display_score] { @if score.is_empty() { "None" } @else { (score) } } }
                            }
                        }
                    }
                    @if tracker.supports_reading_dates {
                        label class="grid gap-1 text-sm" { "Started" input class=(FIELD) name="start" type="date" value=(ms_to_day(record.start_date)); }
                        label class="grid gap-1 text-sm" { "Finished" input class=(FIELD) name="finish" type="date" value=(ms_to_day(record.finish_date)); }
                    }
                    @if tracker.supports_private_tracking {
                        label class="flex min-h-11 items-center gap-3 text-sm" {
                            input type="checkbox" name="private" class="size-5 accent-brand" checked[record.private];
                            "Private on " (tracker.name)
                        }
                    }
                    div class="-ml-3 flex flex-wrap gap-x-2 sm:col-span-2" {
                        button class={ (BUTTON) " border border-line" } { (icon!("check2")) "Save" }
                        button type="button" class=(BUTTON) data-track-op="refresh" { (icon!("arrow-repeat")) "Read again from " (tracker.name) }
                        button type="button" class=(BUTTON) data-track-op="unbind" data-can-remove[tracker.supports_track_deletion] { (icon!("x-lg")) "Unlink" }
                    }
                }
            }
        }
    }
}

fn search_html(tracker: &Tracker, found: &Found, title: &str) -> Html {
    html! {
        div id="track-search" class="mt-3 rounded-md border border-line p-3" data-tracker=(tracker.id) {
            form class="flex gap-2" data-track-search=(tracker.id) {
                input class={ (FIELD) " flex-1" } name="q" type="search" value=(found.q) aria-label={ "Find on " (tracker.name) } autocomplete="off";
                button class={ (BUTTON) " border border-line" } { (icon!("search")) "Find" }
            }
            @if tracker.supports_private_tracking {
                label class="mt-2 flex min-h-11 items-center gap-3 text-sm" {
                    input type="checkbox" name="private" class="size-5 accent-brand" data-track-private;
                    "Keep it private on " (tracker.name)
                }
            }
            @match &found.results {
                Err(_) => p class="mt-2 text-sm text-highlight" role="alert" { (tracker.name) " did not answer. Try again later." },
                Ok(results) if results.is_empty() => p class="mt-2 text-sm text-muted" { "Nothing found. Try another name." },
                Ok(results) => {
                    @let best = best(results, title);
                    p class="mt-2 text-sm text-muted" { "Pick the one that is this title. Nothing is linked until you do." }
                    ul class="mt-1 divide-y divide-line" {
                        @for (index, result) in results.iter().enumerate() {
                            li class="flex items-start gap-3 py-2" data-best[best == Some(index)] {
                                div class="min-w-0 flex-1 text-sm" {
                                    p class="font-medium" {
                                        (result.title)
                                        @if best == Some(index) { " " span class="rounded bg-surface px-1.5 text-xs text-highlight" { "Best match" } }
                                    }
                                    p class="text-muted" {
                                        @let facts: Vec<String> = [result.publishing_type.clone(), result.publishing_status.clone(), result.start_date.chars().take(4).collect(),
                                            if result.total_chapters > 0 { format!("{} chapters", result.total_chapters) } else { String::new() }]
                                            .into_iter().filter(|f| !f.is_empty()).collect();
                                        (facts.join(", "))
                                    }
                                    @if !result.summary.is_empty() { p class="line-clamp-2 text-muted" { (result.summary) } }
                                    @if !result.tracking_url.is_empty() {
                                        a class="text-muted underline hover:text-fg" href=(result.tracking_url) target="_blank" rel="noopener noreferrer" { "See it on " (tracker.name) }
                                    }
                                }
                                button type="button" class={ (BUTTON) " shrink-0 border border-line" } data-track-op="bind" data-tracker=(tracker.id) data-remote=(result.remote_id) {
                                    (icon!("bookmark-plus")) "Link"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(title: &str) -> TrackSearch {
        TrackSearch {
            remote_id: "1".into(), title: title.into(), total_chapters: 0, tracking_url: String::new(),
            summary: String::new(), publishing_status: String::new(), publishing_type: String::new(), start_date: String::new(),
        }
    }

    #[test]
    fn the_best_match_has_the_same_name_or_comes_first() {
        let results = [found("Tide (Novel)"), found("Night: Tide!"), found("Other")];
        assert_eq!(best(&results, "Night Tide"), Some(1));
        assert_eq!(best(&results, "Something else"), Some(0));
        assert_eq!(best(&[], "x"), None);
    }

    #[test]
    fn days_go_both_ways() {
        let ms = day_to_ms("2024-05-01");
        assert_eq!(ms_to_day(ms.parse().unwrap()), "2024-05-01");
        assert_eq!(day_to_ms(""), "0");
        assert_eq!(ms_to_day(0), "");
    }
}
