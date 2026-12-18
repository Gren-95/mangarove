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
    fn text(self) -> &'static str {
        match self {
            Self::NoSource => "Its source is not installed",
            Self::NoChapters => "It has no chapters",
            Self::FailedCheck => "It failed in the last check for new chapters",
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
    hidden.iter().filter(|t| t.chars().count() >= 3).fold(text.to_string(), |text, title| text.replace(title, "a private title"))
}

fn when(seconds: i64) -> String {
    jiff::Timestamp::from_second(seconds)
        .map_or_else(|_| "some time".into(), |t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%-d %b, %H:%M").to_string())
}

pub async fn maintenance_page(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let privacy = app.privacy(&settings).await;
    let all = app.cards().await?;
    let (check, chapters, about) = tokio::join!(app.api.check(), app.api.dated_chapters(), app.api.about());
    let hidden: Vec<&str> = all.iter().filter(|c| privacy.hides(c.id)).map(|c| c.title.as_str()).collect();
    let errors: Vec<_> = crate::failure::noted().into_iter().map(|mut e| { e.text = without_titles(&e.text, &hidden); e }).collect();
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
    let downloads = tokio::time::timeout(std::time::Duration::from_secs(3), tokio::task::spawn_blocking(move || {
        dir.map(|dir| crate::space::per_title(&dir).iter().map(|(_, size)| size).sum::<u64>())
    }))
    .await
    .ok()
    .and_then(Result::ok)
    .flatten();
    let frame = app.frame(settings).await;
    let link = |id: &str, label: &str| {
        let symbol = match id {
            "backup" => icon!("database"), "clearing" => icon!("eraser"), "version" => icon!("info-circle"), "covers" => icon!("images"),
            "attention" => icon!("exclamation-triangle"), _ => icon!("bug"),
        };
        html! { a class=(CHIP) href={ "#" (id) } { (symbol) (label) } }
    };
    Ok(layout("Maintenance", Place::Settings, &frame, &Default::default(), &["maintenance.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            a class={ (BUTTON) " -ml-3" } href="/settings" data-back { (icon!("arrow-left")) "Settings" }
            h1 class="text-2xl font-bold tracking-tight" { "Maintenance" }
            p class="mt-2 text-sm text-muted" { "Upkeep of Suwayomi and of Mangarove. Most of it is rarely needed." }
            nav class="-ml-1 mt-2 flex flex-wrap gap-1" aria-label="Sections" {
                (link("backup", "Backups")) (link("clearing", "Clearing")) (link("version", "Version")) (link("covers", "Covers"))
                (link("attention", "Needs attention")) (link("errors", "Errors"))
            }
            (backup_section())
            (clearing_section())
            section id="version" class="settings-section" {
                h2 { "Suwayomi version" }
                @match &about {
                    Ok(about) => {
                        p id="server-version" class="text-sm" { "Suwayomi " (about.version) @if !about.build_type.is_empty() { " (" (about.build_type) ")" } }
                        button class={ (BUTTON) " -ml-3 mt-2" } data-check-version { (icon!("arrow-repeat")) "Look for a newer version" }
                        p id="version-state" class="text-sm text-muted" aria-live="polite" hidden {}
                        p class="mt-2 text-xs text-muted" { "Installing a new version is up to whoever runs the server." }
                    }
                    Err(_) => { p class="text-sm text-highlight" { "Suwayomi does not answer, so its version is not known." } }
                }
            }
            section id="covers" class="settings-section" {
                h2 { "Covers" }
                p id="covers-space" class="text-sm" { (covers) @if covers == 1 { " cover" } @else { " covers" } " kept, " (crate::space::size(covers_size)) "." }
                @if let Some(bytes) = downloads {
                    p id="downloads-space" class="text-sm" { "Downloaded chapters: " (crate::space::size(bytes)) ". " a class="underline hover:text-fg" href="/downloads" { "See Downloads" } }
                }
                p class="mt-2 text-sm text-muted" {
                    "Mangarove keeps a small copy of every cover for good, so a new cover at the source does not show up by itself. "
                    "To get the new cover of one title, use New cover on its page, under Other."
                }
                button class={ (BUTTON) " -ml-3 mt-2" } data-covers-all
                    data-yes="Make again" data-confirm="Make all covers again? They are made again from Suwayomi as you browse, which is slower for a while." {
                    (icon!("image")) "Make all covers again"
                }
            }
            section id="attention" class="settings-section" {
                h2 { "Titles that need attention" }
                @if let Err(cause) = &check { p class="text-sm text-highlight" { "The last check could not be read: " (crate::failure::scrub(&crate::failure::short(cause))) } }
                @if troubled.is_empty() {
                    p id="no-trouble" class="text-sm text-muted" { "Nothing needs attention." }
                } @else {
                    p class="text-sm text-muted" { "Move a title to another source, or refresh it to ask its source again." }
                    ul id="troubled" class="mt-3 space-y-3" {
                        @for (card, found) in &troubled {
                            li class="flex gap-3" data-id=(card.id) {
                                a class="cover w-12 shrink-0" href={ "/m/" (card.id) } tabindex="-1" aria-hidden="true" { img src={ "/cover/" (card.id) } alt="" width="320" height="480" loading="lazy" decoding="async"; }
                                div class="min-w-0 flex-1" {
                                    a class="line-clamp-2 text-sm font-semibold leading-snug hover:text-highlight" href={ "/m/" (card.id) } { (card.title) }
                                    @for trouble in found { p class="text-xs text-muted" { (trouble.text()) } }
                                    div class="-ml-3 flex flex-wrap" {
                                        a class=(BUTTON) href={ "/m/" (card.id) "/move" } { (icon!("shuffle")) "Move" }
                                        @if card.source.is_some() { button class=(BUTTON) data-manga-do="refresh" { (icon!("arrow-repeat")) "Refresh" } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            section id="errors" class="settings-section" {
                h2 { "Last errors" }
                @if errors.is_empty() {
                    p class="text-sm text-muted" { "No errors since Mangarove started." }
                } @else {
                    details {
                        summary class="min-h-11 cursor-pointer content-center text-sm" {
                            (errors.len()) @if errors.len() == 1 { " error" } @else { " errors" } " since Mangarove started"
                        }
                        p class="text-xs text-muted" { "Addresses, keys and tokens are left out, so they can be shared in a report." }
                        ul id="error-list" class="mt-2 space-y-2 text-sm" {
                            @for error in &errors {
                                li {
                                    p class="text-xs text-muted" { (when(error.at)) ", " (error.place) @if error.times > 1 { ", " (error.times) " times" } }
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
        ("includeManga", "Titles in the library", ""),
        ("includeCategories", "Categories", ""),
        ("includeChapters", "Chapters and what was read", ""),
        ("includeHistory", "Reading history", ""),
        ("includeTracking", "Trackers", "May hold sign-ins to tracker sites."),
        ("includeClientData", "Data of apps such as Mangarove", "Notes, hidden groups and other settings kept in Suwayomi."),
        ("includeServerSettings", "Suwayomi's settings", ""),
    ];
    html! {
        section id="backup" class="settings-section" {
            h2 { "Backups of Suwayomi" }
            div data-unit {
                p class="text-sm text-muted" {
                    "A backup holds your library, categories, what was read and settings. "
                    b class="text-fg" { "It can also hold sign-ins to trackers, so keep it somewhere safe and do not share it." }
                    " It goes straight to this device as a download and is not kept anywhere else."
                }
                details class="mt-2" {
                    summary class="min-h-11 cursor-pointer content-center text-sm" { "Choose what goes in" }
                    div id="backup-flags" class="mt-1 grid gap-1" {
                        @for (flag, label, hint) in flags {
                            label class="flex min-h-11 cursor-pointer items-start gap-3 text-sm" {
                                input type="checkbox" class="mt-0.5 size-5 shrink-0 accent-brand" data-flag=(flag) checked autocomplete="off";
                                span { (label) @if !hint.is_empty() { span class="block text-xs text-muted" { (hint) } } }
                            }
                        }
                    }
                }
                button id="backup-make" class={ (PRIMARY) " mt-3" } data-backup-make { (icon!("download")) "Make a backup" }
                p id="backup-state" class="mt-2 text-sm text-muted" aria-live="polite" hidden {}
            }
            div data-unit {
                h3 class="mt-5 text-sm font-semibold" { "Check or restore a backup" }
                p class="mt-1 text-sm text-muted" { "Choose a backup file. It is checked first; nothing changes until you restore it. Up to " (BACKUP_MOST >> 20) " MB." }
                label class={ (BUTTON) " mt-2 -ml-3 cursor-pointer" } {
                    (icon!("upload")) "Choose a backup file"
                    input id="backup-file" type="file" accept=".tachibk,.gz,.proto.gz,application/octet-stream,application/gzip" class="sr-only" autocomplete="off" data-most=(BACKUP_MOST);
                }
                div id="backup-checked" class="mt-2 text-sm" aria-live="polite" hidden {}
                button id="restore-start" class={ (BUTTON) " mt-2 border border-line" } data-open="restore-dialog" hidden { (icon!("arrow-counterclockwise")) "Restore this backup" }
                p id="restore-state" class="mt-2 text-sm" aria-live="polite" hidden {}
            }
            (dialog("restore-dialog", "Restore this backup?", html! {
                div class="space-y-2 text-sm" {
                    p { "Titles, categories and what was read in the backup are added to what Suwayomi has now." }
                    p { b { "Settings in the backup replace the ones Suwayomi has now" } ", and so do the data of apps such as Mangarove: notes, hidden groups and the like." }
                    p { "This cannot be undone. Make a backup first if you may want things back as they are now." }
                }
                div class="mt-4 flex flex-wrap justify-end gap-2" {
                    button id="restore-cancel" class=(BUTTON) data-close { "Cancel" }
                    button id="restore-confirm" class=(PRIMARY) { (icon!("arrow-counterclockwise")) "Restore" }
                }
            }))
        }
    }
}

fn clearing_section() -> Html {
    html! {
        section id="clearing" class="settings-section" {
            h2 { "Clearing" }
            div data-unit {
                h3 class="text-sm font-semibold" { "Cached images" }
                p class="mt-1 text-sm text-muted" { "Helps when pages or covers look broken or out of date, or to free space on the server." }
                button class={ (BUTTON) " -ml-3 mt-1" } data-clear="images"
                    data-yes="Clear" data-confirm="Clear cached images? Pages and covers kept from browsing are removed and fetched again from the sources when needed. Downloaded chapters and the covers of your library stay." {
                    (icon!("trash3")) "Clear cached images"
                }
            }
            div data-unit {
                h3 class="mt-4 text-sm font-semibold" { "Cookies and cache of the built-in browser" }
                p class="mt-1 text-sm text-muted" { "Suwayomi opens some sites in a browser of its own. Clearing it helps when a source keeps failing its site check, or asks to sign in again and again." }
                button class={ (BUTTON) " -ml-3 mt-1" } data-clear="browser"
                    data-yes="Clear" data-confirm="Clear the cookies and cache of the built-in browser? Sign-ins at sources and passed site checks are forgotten." {
                    (icon!("trash3")) "Clear cookies and cache"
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
    if name.trim_matches('.').is_empty() { "suwayomi-backup.tachibk".into() } else { name }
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
            ([NO_STORE, (header::CONTENT_TYPE, "application/octet-stream"), (header::CONTENT_DISPOSITION, disposition.as_str())], file).into_response()
        }
        Err(cause) => outcome(Err(cause)),
    }
}

/// What a page says about a backup Suwayomi could not read.
const UNREADABLE: &str = "This file is not a backup Suwayomi can read. It may be damaged, cut off, or from another app.";

pub async fn check_backup(State(app): Shared, headers: HeaderMap, file: Bytes) -> Response {
    if !is_own_request(&headers) || file.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match app.api.validate_backup(&file, "backup.tachibk").await {
        Ok(found) => ([NO_STORE], Json(found)).into_response(),
        Err(cause) if cause.starts_with(crate::failure::UNREACHABLE) => outcome(Err(cause)),
        Err(cause) => {
            eprintln!("backup check: {cause}");
            (StatusCode::UNPROCESSABLE_ENTITY, [NO_STORE], Json(serde_json::json!({ "error": UNREADABLE }))).into_response()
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
            (StatusCode::UNPROCESSABLE_ENTITY, [NO_STORE], Json(serde_json::json!({ "error": UNREADABLE }))).into_response()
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
        let source = has_source.then(|| serde_json::from_value(serde_json::json!({ "id": "1", "displayName": "S", "extension": { "pkgName": "p" } })).unwrap());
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
