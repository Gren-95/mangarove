//! Maintenance: upkeep that otherwise needs Suwayomi's own page or the server. Backups and
//! restoring them, clearing caches, versions, covers, titles that need attention, last errors.
use crate::app::*;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use maud::{html, Html};
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::Arc;

/// The largest backup file taken for checking or restoring. Backups are compressed, so even a
/// large library with its chapters stays well below this.
pub const BACKUP_MOST: usize = 64 << 20;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/maintenance", get(maintenance_page))
        .route("/api/maintenance/backup", post(make_backup))
        .route("/api/maintenance/check", post(check_backup).layer(DefaultBodyLimit::max(BACKUP_MOST)))
        .route("/api/maintenance/restore", post(restore).layer(DefaultBodyLimit::max(BACKUP_MOST)))
        .route("/api/maintenance/restore/{id}", get(restore_status))
        .route("/api/maintenance/clear", post(clear))
        .route("/api/maintenance/version", get(newer_version))
        .route("/api/covers", post(new_covers))
}

/// Answers about backups are never kept by the browser: they can hold sign-ins.
const NO_STORE: (header::HeaderName, &str) = (header::CACHE_CONTROL, "no-store");

/// Why a title is on the list of titles that need attention.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Trouble {
    NoSource,
    NoChapters,
    FailedCheck,
}

impl Trouble {
    fn text(self) -> String {
        match self {
            Self::NoSource => tr!("maintenance-trouble-no-source"),
            Self::NoChapters => tr!("maintenance-trouble-no-chapters"),
            Self::FailedCheck => tr!("maintenance-trouble-failed-check"),
        }
    }
}

/// The titles with something wrong, in the order given, each with what is wrong.
pub fn troubled<'a>(cards: &'a [Card], with_chapters: &HashSet<i64>, failed: &HashSet<i64>) -> Vec<(&'a Card, Vec<Trouble>)> {
    cards
        .iter()
        .filter_map(|card| {
            let mut found = Vec::new();
            if card.source.is_none() {
                found.push(Trouble::NoSource);
            }
            if !with_chapters.contains(&card.id) {
                found.push(Trouble::NoChapters);
            }
            if failed.contains(&card.id) {
                found.push(Trouble::FailedCheck);
            }
            (!found.is_empty()).then_some((card, found))
        })
        .collect()
}

/// The text of an error without the names of titles that are out of sight.
pub fn without_titles(text: &str, hidden: &[&str]) -> String {
    let private = tr!("maintenance-private-title");
    hidden.iter().filter(|t| t.chars().count() >= 3).fold(text.to_string(), |text, title| text.replace(title, &private))
}

fn when(seconds: i64) -> String {
    jiff::Timestamp::from_second(seconds).map_or_else(|_| tr!("maintenance-some-time"), |t| crate::i18n::date_at("day-mon-time", t))
}

pub async fn maintenance_page(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let privacy = app.privacy(&settings).await;
    let all = app.cards().await?;
    let (check, chapters, about) = tokio::join!(app.api.check(), app.api.dated_chapters(), app.api.about());
    let hidden: Vec<&str> = all.iter().filter(|c| privacy.hides(c.id)).map(|c| c.title.as_str()).collect();
    let errors: Vec<_> = crate::failure::noted()
        .into_iter()
        .map(|mut e| {
            e.text = without_titles(&e.text, &hidden);
            e
        })
        .collect();
    let cards = privacy.cards(all.clone());
    // Without the chapters, no title is said to have none.
    let with_chapters: HashSet<i64> = match &chapters {
        Ok(list) => list.iter().map(|c| c.manga_id).collect(),
        Err(_) => cards.iter().map(|c| c.id).collect(),
    };
    let failed: HashSet<i64> = check.as_ref().map(|c| c.failed.iter().map(|t| t.id).collect()).unwrap_or_default();
    let troubled = troubled(&cards, &with_chapters, &failed);
    let (covers, covers_size) = app.covers.space();
    let dir = app.automation.downloads_dir().map(std::path::Path::to_path_buf);
    // Counting a large downloads folder never holds the page up for long.
    let downloads = tokio::time::timeout(
        std::time::Duration::from_secs(3),
        tokio::task::spawn_blocking(move || dir.map(|dir| crate::space::per_title(&dir).iter().map(|(_, size)| size).sum::<u64>())),
    )
    .await
    .ok()
    .and_then(Result::ok)
    .flatten();
    let frame = app.frame(settings).await;
    let link = |id: &str, label: &str| {
        let symbol = match id {
            "backup" => icon!("database"),
            "clearing" => icon!("eraser"),
            "version" => icon!("info-circle"),
            "covers" => icon!("images"),
            "attention" => icon!("exclamation-triangle"),
            _ => icon!("bug"),
        };
        html! { a class=(CHIP) href={ "#" (id) } { (symbol) (label) } }
    };
    Ok(layout(&tr!("maintenance-title"), Place::Settings, &frame, &Default::default(), &["maintenance.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            a class={ (BUTTON) " -ml-3" } href="/settings" data-back { (icon!("arrow-left")) (tr!("maintenance-back")) }
            h1 class="text-2xl font-bold tracking-tight" { (tr!("maintenance-title")) }
            p class="mt-2 text-sm text-muted" { (tr!("maintenance-intro")) }
            nav class="-ml-1 mt-2 flex flex-wrap gap-1" aria-label=(tr!("maintenance-sections")) {
                (link("backup", &tr!("maintenance-nav-backups"))) (link("clearing", &tr!("maintenance-nav-clearing")))
                (link("version", &tr!("maintenance-nav-version"))) (link("covers", &tr!("maintenance-nav-covers")))
                (link("attention", &tr!("maintenance-nav-attention"))) (link("errors", &tr!("maintenance-nav-errors")))
            }
            (backup_section())
            (clearing_section())
            section id="version" class="settings-section" {
                h2 { (tr!("maintenance-version-heading")) }
                @match &about {
                    Ok(about) => {
                        p id="server-version" class="text-sm" {
                            @if about.build_type.is_empty() { (tr!("maintenance-version-is", version = &about.version)) }
                            @else { (tr!("maintenance-version-is-build", version = &about.version, build = &about.build_type)) }
                        }
                        button class={ (BUTTON) " -ml-3 mt-2" } data-check-version { (icon!("arrow-repeat")) (tr!("maintenance-version-look")) }
                        p id="version-state" class="text-sm text-muted" aria-live="polite" hidden {}
                        p class="mt-2 text-xs text-muted" { (tr!("maintenance-version-install")) }
                    }
                    Err(_) => { p class="text-sm text-highlight" { (tr!("maintenance-version-unknown")) } }
                }
            }
            section id="covers" class="settings-section" {
                h2 { (tr!("maintenance-covers-heading")) }
                p id="covers-space" class="text-sm" { (tr!("maintenance-covers-kept", count = covers, size = crate::space::size(covers_size))) }
                @if let Some(bytes) = downloads {
                    p id="downloads-space" class="text-sm" {
                        (tr_html!("maintenance-downloads-space", link = html! { a class="underline hover:text-fg" href="/downloads" { (tr!("maintenance-downloads-see")) } }; size = crate::space::size(bytes)))
                    }
                }
                p class="mt-2 text-sm text-muted" { (tr!("maintenance-covers-explain")) }
                button class={ (BUTTON) " -ml-3 mt-2" } data-covers-all
                    data-yes=(tr!("maintenance-covers-again-yes")) data-confirm=(tr!("maintenance-covers-again-confirm")) {
                    (icon!("image")) (tr!("maintenance-covers-again"))
                }
            }
            section id="attention" class="settings-section" {
                h2 { (tr!("maintenance-attention-heading")) }
                @if let Err(cause) = &check {
                    p class="text-sm text-highlight" { (tr!("maintenance-attention-unread", cause = crate::failure::scrub(&crate::failure::short(cause)))) }
                }
                @if troubled.is_empty() {
                    p id="no-trouble" class="text-sm text-muted" { (tr!("maintenance-attention-none")) }
                } @else {
                    p class="text-sm text-muted" { (tr!("maintenance-attention-hint")) }
                    ul id="troubled" class="mt-3 space-y-3" {
                        @for (card, found) in &troubled {
                            li class="flex gap-3" data-id=(card.id) {
                                a class="cover w-12 shrink-0" href={ "/m/" (card.id) } tabindex="-1" aria-hidden="true" { img src={ "/cover/" (card.id) } alt="" width="320" height="480" loading="lazy" decoding="async"; }
                                div class="min-w-0 flex-1" {
                                    a class="line-clamp-2 text-sm font-semibold leading-snug hover:text-highlight" href={ "/m/" (card.id) } { (card.title) }
                                    @for trouble in found { p class="text-xs text-muted" { (trouble.text()) } }
                                    div class="-ml-3 flex flex-wrap" {
                                        a class=(BUTTON) href={ "/m/" (card.id) "/move" } { (icon!("shuffle")) (tr!("maintenance-attention-move")) }
                                        @if card.source.is_some() { button class=(BUTTON) data-manga-do="refresh" { (icon!("arrow-repeat")) (tr!("maintenance-attention-refresh")) } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            section id="errors" class="settings-section" {
                h2 { (tr!("maintenance-errors-heading")) }
                @if errors.is_empty() {
                    p class="text-sm text-muted" { (tr!("maintenance-errors-none")) }
                } @else {
                    details {
                        summary class="min-h-11 cursor-pointer content-center text-sm" { (tr!("maintenance-errors-count", count = errors.len())) }
                        p class="text-xs text-muted" { (tr!("maintenance-errors-hint")) }
                        ul id="error-list" class="mt-2 space-y-2 text-sm" {
                            @for error in &errors {
                                li {
                                    p class="text-xs text-muted" {
                                        @if error.times > 1 { (tr!("maintenance-error-at-times", when = when(error.at), place = error.place, times = error.times)) }
                                        @else { (tr!("maintenance-error-at", when = when(error.at), place = error.place)) }
                                    }
                                    p class="break-words" { (error.text) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }).into_response())
}

fn backup_section() -> Html {
    let flags = [
        ("includeManga", tr!("maintenance-backup-manga"), String::new()),
        ("includeCategories", tr!("maintenance-backup-categories"), String::new()),
        ("includeChapters", tr!("maintenance-backup-chapters"), String::new()),
        ("includeHistory", tr!("maintenance-backup-history"), String::new()),
        ("includeTracking", tr!("maintenance-backup-tracking"), tr!("maintenance-backup-tracking-hint")),
        ("includeClientData", tr!("maintenance-backup-client-data"), tr!("maintenance-backup-client-data-hint")),
        ("includeServerSettings", tr!("maintenance-backup-server-settings"), String::new()),
    ];
    html! {
        section id="backup" class="settings-section" {
            h2 { (tr!("maintenance-backup-heading")) }
            div data-unit {
                p class="text-sm text-muted" {
                    (tr_html!("maintenance-backup-intro", warning = html! { b class="text-fg" { (tr!("maintenance-backup-intro-warning")) } }))
                }
                details class="mt-2" {
                    summary class="min-h-11 cursor-pointer content-center text-sm" { (tr!("maintenance-backup-choose")) }
                    div id="backup-flags" class="mt-1 grid gap-1" {
                        @for (flag, label, hint) in flags {
                            label class="flex min-h-11 cursor-pointer items-start gap-3 text-sm" {
                                input type="checkbox" class="mt-0.5 size-5 shrink-0 accent-brand" data-flag=(flag) checked autocomplete="off";
                                span { (label) @if !hint.is_empty() { span class="block text-xs text-muted" { (hint) } } }
                            }
                        }
                    }
                }
                button id="backup-make" class={ (PRIMARY) " mt-3" } data-backup-make { (icon!("download")) (tr!("maintenance-backup-make")) }
                p id="backup-state" class="mt-2 text-sm text-muted" aria-live="polite" hidden {}
            }
            div data-unit {
                h3 class="mt-5 text-sm font-semibold" { (tr!("maintenance-restore-heading")) }
                p class="mt-1 text-sm text-muted" { (tr!("maintenance-restore-hint", most = BACKUP_MOST >> 20)) }
                label class={ (BUTTON) " mt-2 -ml-3 cursor-pointer" } {
                    (icon!("upload")) (tr!("maintenance-restore-choose"))
                    input id="backup-file" type="file" accept=".tachibk,.gz,.proto.gz,application/octet-stream,application/gzip" class="sr-only" autocomplete="off" data-most=(BACKUP_MOST);
                }
                div id="backup-checked" class="mt-2 text-sm" aria-live="polite" hidden {}
                button id="restore-start" class={ (BUTTON) " mt-2 border border-line" } data-open="restore-dialog" hidden { (icon!("arrow-counterclockwise")) (tr!("maintenance-restore-start")) }
                p id="restore-state" class="mt-2 text-sm" aria-live="polite" hidden {}
            }
            (dialog("restore-dialog", &tr!("maintenance-restore-dialog-title"), html! {
                div class="space-y-2 text-sm" {
                    p { (tr!("maintenance-restore-dialog-adds")) }
                    p { (tr_html!("maintenance-restore-dialog-replaces", replace = html! { b { (tr!("maintenance-restore-dialog-replace")) } })) }
                    p { (tr!("maintenance-restore-dialog-undo")) }
                }
                div class="mt-4 flex flex-wrap justify-end gap-2" {
                    button id="restore-cancel" class=(BUTTON) data-close { (tr!("maintenance-restore-cancel")) }
                    button id="restore-confirm" class=(PRIMARY) { (icon!("arrow-counterclockwise")) (tr!("maintenance-restore-confirm")) }
                }
            }))
        }
    }
}

fn clearing_section() -> Html {
    html! {
        section id="clearing" class="settings-section" {
            h2 { (tr!("maintenance-clearing-heading")) }
            div data-unit {
                h3 class="text-sm font-semibold" { (tr!("maintenance-clear-images-heading")) }
                p class="mt-1 text-sm text-muted" { (tr!("maintenance-clear-images-hint")) }
                button class={ (BUTTON) " -ml-3 mt-1" } data-clear="images"
                    data-yes=(tr!("maintenance-clear-yes")) data-confirm=(tr!("maintenance-clear-images-confirm")) {
                    (icon!("trash3")) (tr!("maintenance-clear-images"))
                }
            }
            div data-unit {
                h3 class="mt-4 text-sm font-semibold" { (tr!("maintenance-clear-browser-heading")) }
                p class="mt-1 text-sm text-muted" { (tr!("maintenance-clear-browser-hint")) }
                button class={ (BUTTON) " -ml-3 mt-1" } data-clear="browser"
                    data-yes=(tr!("maintenance-clear-yes")) data-confirm=(tr!("maintenance-clear-browser-confirm")) {
                    (icon!("trash3")) (tr!("maintenance-clear-browser"))
                }
            }
            p id="clear-state" class="mt-2 text-sm text-muted" aria-live="polite" hidden {}
        }
    }
}

/// A safe file name for the backup, from where Suwayomi keeps it.
pub fn file_name(path: &str) -> String {
    let last = path.rsplit('/').next().unwrap_or_default().split('?').next().unwrap_or_default();
    let name: String = last.chars().filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c)).take(100).collect();
    if name.trim_matches('.').is_empty() {
        "suwayomi-backup.tachibk".into()
    } else {
        name
    }
}

pub async fn make_backup(State(app): Shared, headers: HeaderMap, Json(flags): Json<BackupFlags>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let made = async {
        let path = app.api.create_backup(&flags).await?;
        Ok::<_, String>((file_name(&path), app.api.backup_file(&path).await?))
    };
    match made.await {
        Ok((name, file)) => {
            // Only to the one who asked, as a download, and never kept by the browser.
            let disposition = format!("attachment; filename=\"{name}\"");
            ([NO_STORE, (header::CONTENT_TYPE, "application/octet-stream"), (header::CONTENT_DISPOSITION, disposition.as_str())], file)
                .into_response()
        }
        Err(cause) => outcome(Err(cause)),
    }
}

/// What a page says about a backup Suwayomi could not read.
fn unreadable() -> String {
    tr!("maintenance-backup-unreadable")
}

pub async fn check_backup(State(app): Shared, headers: HeaderMap, file: Bytes) -> Response {
    if !is_own_request(&headers) || file.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match app.api.validate_backup(&file, "backup.tachibk").await {
        Ok(found) => ([NO_STORE], Json(found)).into_response(),
        Err(cause) if cause.starts_with(crate::failure::UNREACHABLE) => outcome(Err(cause)),
        Err(cause) => {
            eprintln!("backup check: {cause}");
            (StatusCode::UNPROCESSABLE_ENTITY, [NO_STORE], Json(serde_json::json!({ "error": unreadable() }))).into_response()
        }
    }
}

pub async fn restore(State(app): Shared, headers: HeaderMap, file: Bytes) -> Response {
    if !is_own_request(&headers) || file.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match app.api.restore_backup(&file, "backup.tachibk").await {
        Ok(id) => ([NO_STORE], Json(serde_json::json!({ "id": id }))).into_response(),
        Err(cause) if cause.starts_with(crate::failure::UNREACHABLE) => outcome(Err(cause)),
        Err(cause) => {
            eprintln!("restore: {cause}");
            (StatusCode::UNPROCESSABLE_ENTITY, [NO_STORE], Json(serde_json::json!({ "error": unreadable() }))).into_response()
        }
    }
}

pub async fn restore_status(State(app): Shared, Path(id): Path<String>) -> Response {
    match app.api.restore_status(&id).await {
        Ok(status) => {
            if status.state == "SUCCESS" {
                // The library, categories and progress changed underneath.
                app.forget();
                app.updates.forget();
                app.saving.mark_changed();
            }
            ([NO_STORE], Json(status)).into_response()
        }
        Err(cause) => outcome(Err(cause)),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Clear {
    Images,
    Browser,
}

#[derive(Deserialize)]
pub struct ClearBody {
    what: Clear,
}

pub async fn clear(State(app): Shared, headers: HeaderMap, Json(body): Json<ClearBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(match body.what {
        Clear::Images => app.api.clear_cached_images().await,
        Clear::Browser => app.api.clear_browser().await,
    })
}

pub async fn newer_version(State(app): Shared) -> Response {
    let found = async {
        let (about, releases) = tokio::try_join!(app.api.about(), app.api.server_releases())?;
        // The same channel as the build that runs; a Preview build also hears of Stable ones.
        let newer = releases
            .into_iter()
            .filter(|r| r.channel.eq_ignore_ascii_case(&about.build_type) || r.channel.eq_ignore_ascii_case("stable"))
            .filter(|r| is_newer(&r.tag, &about.version))
            .max_by_key(|r| build_of(&r.tag));
        Ok::<_, String>(serde_json::json!({ "current": about.version, "newer": newer }))
    };
    match found.await {
        Ok(answer) => ([NO_STORE], Json(answer)).into_response(),
        Err(cause) => outcome(Err(cause)),
    }
}

#[derive(Deserialize)]
pub struct CoversBody {
    /// One title; none means every cover.
    #[serde(default)]
    id: Option<i64>,
}

/// Makes covers again: one title's from what its source gives now, or all from Suwayomi.
pub async fn new_covers(State(app): Shared, settings: Settings, headers: HeaderMap, Json(body): Json<CoversBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(id) = body.id else {
        return outcome(app.covers.forget_all().await.map(drop));
    };
    if app.hides_picture(&settings, id).await {
        return StatusCode::NOT_FOUND.into_response();
    }
    let result = async {
        app.api.refresh_details(id).await?;
        app.covers.forget(id).await?;
        // Made now, so a failing source shows here and not as a missing cover later.
        app.covers.get(&app.api, id).await.map(drop)
    };
    let result = result.await;
    app.forget();
    outcome(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: i64, has_source: bool) -> Card {
        let source = has_source.then(|| {
            serde_json::from_value(serde_json::json!({ "id": "1", "displayName": "S", "extension": { "pkgName": "p" } })).unwrap()
        });
        Card {
            id,
            title: format!("t{id}"),
            author: None,
            unread_count: 0,
            download_count: 0,
            last_read_chapter: None,
            in_library_at: "0".into(),
            categories: Nodes { nodes: vec![] },
            status: "ONGOING".into(),
            source,
            genre: vec![],
            meta: vec![],
        }
    }

    #[test]
    fn titles_in_trouble_say_why() {
        let cards = [card(1, true), card(2, false), card(3, true), card(4, true)];
        let found = troubled(&cards, &HashSet::from([1, 2, 4]), &HashSet::from([4]));
        let found: Vec<(i64, Vec<Trouble>)> = found.into_iter().map(|(c, t)| (c.id, t)).collect();
        assert_eq!(found, [(2, vec![Trouble::NoSource]), (3, vec![Trouble::NoChapters]), (4, vec![Trouble::FailedCheck])]);
    }

    #[test]
    fn errors_name_no_private_titles() {
        assert_eq!(without_titles("Could not move Secret Garden: 503", &["Secret Garden", "ab"]), "Could not move a private title: 503");
    }

    #[test]
    fn backup_names_are_safe() {
        assert_eq!(file_name("/api/graphql/files/backup/suwayomi_2026-12-18_10-00.tachibk"), "suwayomi_2026-12-18_10-00.tachibk");
        assert_eq!(file_name("/x/\"bad\nname\".tachibk"), "badname.tachibk");
        assert_eq!(file_name("/x/.."), "suwayomi-backup.tachibk");
    }
}
