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
    Oauth {
        tracker: i64,
        callback: String,
    },
    Login {
        tracker: i64,
        username: String,
        password: String,
    },
    Logout {
        tracker: i64,
    },
}

/// Answers with a sentence to show when it did not work. What was typed never shows up again.
async fn sign(State(app): Shared, headers: HeaderMap, Json(sign): Json<Sign>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match sign {
        Sign::Oauth { tracker, callback } => app.api.login_tracker_oauth(tracker, &callback).await.and_then(signed),
        Sign::Login { tracker, username, password } => {
            app.api.login_tracker_credentials(tracker, &username, &password).await.and_then(signed)
        }
        Sign::Logout { tracker } => app.api.logout_tracker(tracker).await,
    };
    app.tracking.forget();
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(cause) => (StatusCode::BAD_GATEWAY, cause).into_response(),
    }
}

fn signed(is_in: bool) -> Res<()> {
    if is_in {
        Ok(())
    } else {
        Err(tr!("tracking-sign-in-refused"))
    }
}

/// Where a tracker's site sends the browser back after signing in. web/settings.js hands the
/// address to Suwayomi and goes on to Settings.
async fn signed_in(State(app): Shared, settings: Settings) -> Response {
    let frame = app.frame(settings).await;
    layout(
        &tr!("tracking-signing-in-title"),
        Place::Settings,
        &frame,
        &Default::default(),
        &["settings.js"],
        html! {
            main class="max-w-2xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
                p id="tracker-callback" role="status" class="text-muted" { (tr!("tracking-signing-in")) }
            }
        },
    )
    .into_response()
}

pub fn trackers_settings(trackers: &Res<Vec<Tracker>>) -> Html {
    html! {
        details id="trackers" class="settings-section" {
            (section_head(icon!("bookmark-check-fill"), &tr!("tracking-trackers")))
            p class="text-sm text-muted" {
                (tr!("tracking-settings-intro"))
            }
            @match trackers {
                Err(_) => p class="mt-3 text-sm text-highlight" role="alert" { (tr!("tracking-no-tracker-list")) },
                Ok(list) if list.is_empty() => p class="mt-3 text-sm text-muted" { (tr!("tracking-none")) },
                Ok(list) => ul id="trackers-list" class="mt-2 divide-y divide-line" {
                    @for tracker in list {
                        li class="py-3" data-tracker=(tracker.id) data-name=(tracker.name) {
                            div class="flex flex-wrap items-center gap-x-3 gap-y-1" {
                                (tracker_icon(tracker))
                                span class="font-medium" { (tracker.name) }
                                @if tracker.is_logged_in && tracker.is_token_expired {
                                    span class="text-sm text-highlight" role="alert" { (tr!("tracking-expired")) }
                                } @else if tracker.is_logged_in {
                                    span class="text-sm text-muted" { (tr!("tracking-signed-in")) }
                                } @else {
                                    span class="text-sm text-muted" { (tr!("tracking-not-signed-in")) }
                                }
                                span class="ml-auto flex gap-1" {
                                    @if tracker.is_logged_in {
                                        button type="button" class=(BUTTON) data-tracker-logout { (icon!("power")) (tr!("tracking-sign-out")) }
                                    }
                                    @if let Some(url) = tracker.auth_url.as_ref().filter(|_| !tracker.is_usable()) {
                                        button type="button" class={ (BUTTON) " border border-line" } data-tracker-auth=(url) { (icon!("box-arrow-up-right")) (tr!("tracking-sign-in-on", tracker = &tracker.name)) }
                                    }
                                }
                            }
                            @if tracker.auth_url.is_none() && !tracker.is_usable() {
                                form class="mt-2 flex flex-wrap items-center gap-2" data-tracker-login {
                                    input class=(FIELD) name="username" autocomplete="username" required placeholder=(tr!("tracking-name")) aria-label=(tr!("tracking-name-on", tracker = &tracker.name));
                                    input class=(FIELD) name="password" type="password" autocomplete="current-password" required placeholder=(tr!("tracking-password")) aria-label=(tr!("tracking-password-on", tracker = &tracker.name));
                                    button class={ (BUTTON) " border border-line" } { (icon!("key")) (tr!("tracking-sign-in")) }
                                }
                            }
                        }
                    }
                },
            }
            p class="mt-2 text-sm text-muted" { (tr!("tracking-kept-by-suwayomi")) }
        }
    }
}

/* ---- a title's links ---- */

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Change {
    Search {
        tracker: i64,
        q: String,
    },
    /// Links the title to what a search found; only ever asked for by a person.
    Bind {
        tracker: i64,
        remote: String,
        #[serde(default)]
        private: bool,
    },
    Update {
        record: i64,
        status: Option<i64>,
        chapter: Option<f64>,
        score: Option<String>,
        start: Option<String>,
        finish: Option<String>,
        private: Option<bool>,
    },
    Unbind {
        record: i64,
        #[serde(default)]
        remove: bool,
    },
    /// Sends the progress again.
    Send,
    /// Reads a link again from its tracker.
    Refresh {
        record: i64,
    },
    /// Marks chapters read up to a tracker's progress.
    Take {
        upto: f64,
    },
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

async fn change(
    State(app): Shared,
    settings: Settings,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(change): Json<Change>,
) -> Result<Response, Failure> {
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
        tr!("tracking-not-reached")
    });
    section(&app, id, found, error).await
}

/// "2024-05-01" as ms at the start of that day here; empty for none.
fn day_to_ms(day: &str) -> String {
    let at =
        day.trim().parse::<jiff::civil::Date>().ok().and_then(|d| d.at(0, 0, 0, 0).to_zoned_datetime(jiff::tz::TimeZone::system()).ok());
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
    tr!("tracking-take-over-what", count = chapters.len(), first = number(first), last = number(end))
}

/// A link's status, progress and score, in one line.
fn summary(status: &str, record: &TrackRecord, score: Option<&str>) -> String {
    let chapter = number(record.last_chapter_read);
    match (record.total_chapters > 0, score) {
        (false, None) => tr!("tracking-summary", status = status, chapter = chapter),
        (true, None) => tr!("tracking-summary-of", status = status, chapter = chapter, total = record.total_chapters),
        (false, Some(score)) => tr!("tracking-summary-score", status = status, chapter = chapter, score = score),
        (true, Some(score)) => {
            tr!("tracking-summary-of-score", status = status, chapter = chapter, total = record.total_chapters, score = score)
        }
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
        _ => return Ok(html! { p class="text-sm text-highlight" role="alert" { (tr!("tracking-no-records")) } }.into_response()),
    };
    let last = last_read(manga.chapters.nodes.iter().filter(|c| c.is_read).map(|c| c.chapter_number));
    let lagging = behind(&records, last);
    Ok(html! {
        h2 class="text-sm font-semibold" { (tr!("tracking-heading")) }
        @if let Some(error) = &error { p class="mt-2 text-sm text-highlight" role="alert" { (error) } }
        @if records.is_empty() && !trackers.iter().any(|t| t.is_usable()) {
            p class="mt-1 text-sm text-muted" {
                (tr_html!("tracking-sign-in-first", link = html! { a class="underline hover:text-fg" href="/settings#trackers" { (tr!("tracking-sign-in-first-link")) } }))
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
                        (tracker_icon(tracker)) (tr!("tracking-find-on", tracker = &tracker.name))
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
                (summary(tracker.status_name(record.status), record, score))
            }
            @if tracker.is_logged_in && tracker.is_token_expired {
                p class="mt-1 text-sm text-highlight" role="alert" {
                    (tr_html!("tracking-expired-waits", link = html! { a class="underline" href="/settings#trackers" { (tr!("tracking-sign-in-again")) } }; tracker = &tracker.name))
                }
            } @else if !tracker.is_logged_in {
                p class="mt-1 text-sm text-highlight" role="alert" {
                    (tr_html!("tracking-not-signed-in-waits", link = html! { a class="underline" href="/settings#trackers" { (tr!("tracking-sign-in")) } }; tracker = &tracker.name))
                }
            } @else if is_behind {
                p class="mt-1 flex flex-wrap items-center gap-x-2 text-sm text-highlight" data-unsent {
                    (tr!("tracking-behind", chapter = number(last), tracker = &tracker.name))
                    button type="button" class={ (BUTTON) " -ml-3" } data-track-op="send" { (icon!("send")) (tr!("tracking-send-now")) }
                }
            }
            @if !ahead.is_empty() {
                p class="mt-1 flex flex-wrap items-center gap-x-2 text-sm" {
                    (tr!("tracking-ahead", tracker = &tracker.name, chapter = number(record.last_chapter_read)))
                    button type="button" class={ (BUTTON) " -ml-3" } data-track-op="take" data-upto=(record.last_chapter_read) data-what=(take_over_text(&ahead)) {
                        (icon!("check2-all")) (tr!("tracking-take-over"))
                    }
                }
            }
            details class="mt-1" {
                summary class="inline-flex min-h-11 cursor-pointer items-center gap-2 text-sm text-muted hover:text-fg" { (icon!("pencil")) (tr!("tracking-change")) }
                form class="mt-2 grid gap-3 sm:grid-cols-2" data-track-update=(record.id) {
                    label class="grid gap-1 text-sm" { (tr!("tracking-status"))
                        select class=(FIELD) name="status" {
                            @for status in &tracker.statuses { option value=(status.value) selected[status.value == record.status] { (status.name) } }
                        }
                    }
                    label class="grid gap-1 text-sm" { (tr!("tracking-last-chapter"))
                        input class=(FIELD) name="chapter" type="number" min="0" step="any" inputmode="decimal" value=(number(record.last_chapter_read));
                    }
                    @if !tracker.scores.is_empty() {
                        label class="grid gap-1 text-sm" { (tr!("tracking-score"))
                            select class=(FIELD) name="score" {
                                @for score in &tracker.scores { option value=(score) selected[*score == record.display_score] { @if score.is_empty() { (tr!("tracking-score-none")) } @else { (score) } } }
                            }
                        }
                    }
                    @if tracker.supports_reading_dates {
                        label class="grid gap-1 text-sm" { (tr!("tracking-started")) input class=(FIELD) name="start" type="date" value=(ms_to_day(record.start_date)); }
                        label class="grid gap-1 text-sm" { (tr!("tracking-finished")) input class=(FIELD) name="finish" type="date" value=(ms_to_day(record.finish_date)); }
                    }
                    @if tracker.supports_private_tracking {
                        label class="flex min-h-11 items-center gap-3 text-sm" {
                            input type="checkbox" name="private" class="size-5 accent-brand" checked[record.private];
                            (tr!("tracking-private-on", tracker = &tracker.name))
                        }
                    }
                    div class="-ml-3 flex flex-wrap gap-x-2 sm:col-span-2" {
                        button class={ (BUTTON) " border border-line" } { (icon!("check2")) (tr!("tracking-save")) }
                        button type="button" class=(BUTTON) data-track-op="refresh" { (icon!("arrow-repeat")) (tr!("tracking-read-again", tracker = &tracker.name)) }
                        button type="button" class=(BUTTON) data-track-op="unbind" data-can-remove[tracker.supports_track_deletion] { (icon!("x-lg")) (tr!("tracking-unlink")) }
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
                input class={ (FIELD) " flex-1" } name="q" type="search" value=(found.q) aria-label=(tr!("tracking-find-on", tracker = &tracker.name)) autocomplete="off";
                button class={ (BUTTON) " border border-line" } { (icon!("search")) (tr!("tracking-find")) }
            }
            @if tracker.supports_private_tracking {
                label class="mt-2 flex min-h-11 items-center gap-3 text-sm" {
                    input type="checkbox" name="private" class="size-5 accent-brand" data-track-private;
                    (tr!("tracking-keep-private", tracker = &tracker.name))
                }
            }
            @match &found.results {
                Err(_) => p class="mt-2 text-sm text-highlight" role="alert" { (tr!("tracking-no-answer", tracker = &tracker.name)) },
                Ok(results) if results.is_empty() => p class="mt-2 text-sm text-muted" { (tr!("tracking-nothing-found")) },
                Ok(results) => {
                    @let best = best(results, title);
                    p class="mt-2 text-sm text-muted" { (tr!("tracking-pick")) }
                    ul class="mt-1 divide-y divide-line" {
                        @for (index, result) in results.iter().enumerate() {
                            li class="flex items-start gap-3 py-2" data-best[best == Some(index)] {
                                div class="min-w-0 flex-1 text-sm" {
                                    p class="font-medium" {
                                        (result.title)
                                        @if best == Some(index) { " " span class="rounded bg-surface px-1.5 text-xs text-highlight" { (tr!("tracking-best-match")) } }
                                    }
                                    p class="text-muted" {
                                        @let facts: Vec<String> = [result.publishing_type.clone(), result.publishing_status.clone(), result.start_date.chars().take(4).collect(),
                                            if result.total_chapters > 0 { tr!("tracking-found-chapters", count = result.total_chapters) } else { String::new() }]
                                            .into_iter().filter(|f| !f.is_empty()).collect();
                                        (facts.join(", "))
                                    }
                                    @if !result.summary.is_empty() { p class="line-clamp-2 text-muted" { (result.summary) } }
                                    @if !result.tracking_url.is_empty() {
                                        a class="text-muted underline hover:text-fg" href=(result.tracking_url) target="_blank" rel="noopener noreferrer" { (tr!("tracking-see-on", tracker = &tracker.name)) }
                                    }
                                }
                                button type="button" class={ (BUTTON) " shrink-0 border border-line" } data-track-op="bind" data-tracker=(tracker.id) data-remote=(result.remote_id) {
                                    (icon!("bookmark-plus")) (tr!("tracking-link"))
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
            remote_id: "1".into(),
            title: title.into(),
            total_chapters: 0,
            tracking_url: String::new(),
            summary: String::new(),
            publishing_status: String::new(),
            publishing_type: String::new(),
            start_date: String::new(),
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
