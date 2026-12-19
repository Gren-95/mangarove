//! The page of a title: details, tags, the chapter list, and changes to them.
use crate::app::*;
use crate::ui::*;
use crate::groups::{self, Groups};
use crate::{chapters, library, suwayomi, tags};
use crate::library::View;
use crate::settings::Settings;
use crate::suwayomi::*;
use axum::{
    extract::{Path, RawQuery, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use maud::{html, Html};
use serde::Deserialize;
use crate::chapters::ChapterView;
use std::{collections::HashMap, sync::Arc, time::Duration};

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/m/{id}", get(manga))
        .route("/m/{id}/continue", get(continue_reading))
        .route("/m/{id}/number/{number}", get(chapter_by_number))
        .route("/api/manga", post(change_manga))
        .route("/api/chapters", post(chapters))
        .route("/api/note", post(set_note))
        .route("/api/notes", post(set_notes))
        .route("/api/groups", post(set_groups))
        // Looking up, which saves a match and sends the name to AniList, only by POST from this site.
        .route("/m/{id}/anilist", get(discussion).post(find_on_anilist))
        .route("/m/{id}/anilist/about", get(about_anilist))
        .route("/api/anilist", post(set_anilist))
        .route("/m/{id}/mangaupdates", get(mangaupdates_part).post(find_on_mangaupdates))
        .route("/api/mangaupdates", post(set_mangaupdates))
        .route("/r/{id}/source", get(chapter_at_source))
        .route("/cover/{id}/full", get(full_cover))
}

#[derive(Deserialize)]
pub struct Note {
    id: i64,
    note: String,
}

#[derive(Deserialize)]
pub struct NotesChoice {
    manga: i64,
    /// List the notes between chapters of this title whatever the setting.
    keep: bool,
}

pub async fn set_notes(State(app): Shared, settings: Settings, headers: HeaderMap, Json(body): Json<NotesChoice>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if app.privacy(&settings).await.hides(body.manga) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let result = if body.keep {
        app.api.set_manga_meta(body.manga, crate::notes::META, "keep").await
    } else {
        app.api.delete_manga_meta(body.manga, crate::notes::META).await
    };
    app.forget(); // unread counts in the library
    outcome(result)
}

/// Keeps a note of one's own on a title, or removes it when empty.
pub async fn set_note(State(app): Shared, headers: HeaderMap, Json(body): Json<Note>) -> Response {
    let note = body.note.trim();
    if !is_own_request(&headers) || note.chars().count() > NOTE_MOST {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = if note.is_empty() { app.api.delete_manga_meta(body.id, NOTE_META).await } else { app.api.set_manga_meta(body.id, NOTE_META, note).await };
    app.library.forget(); // the library searches notes too
    outcome(result)
}

#[derive(Deserialize)]
pub struct GroupChoice {
    id: i64,
    #[serde(flatten)]
    groups: Groups,
}

/// Groups of a title: which are preferred, and which are hidden.
pub async fn set_groups(State(app): Shared, headers: HeaderMap, Json(body): Json<GroupChoice>) -> Response {
    let names = body.groups.order.iter().chain(&body.groups.hidden);
    if !is_own_request(&headers) || body.groups.order.len() + body.groups.hidden.len() > 200 || names.clone().any(|n| n.chars().count() > 200) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = if body.groups.is_empty() {
        app.api.delete_manga_meta(body.id, groups::META).await
    } else {
        app.api.set_manga_meta(body.id, groups::META, &serde_json::to_string(&body.groups).unwrap_or_default()).await
    };
    app.forget(); // unread counts leave hidden groups out
    outcome(result)
}

#[derive(Deserialize)]
pub struct Look {
    /// Look the title up now.
    #[serde(default, deserialize_with = "crate::library::flag")]
    find: bool,
    /// Another name to look for.
    #[serde(default)]
    q: String,
    /// Show the choices even when one is clear: the link was wrong.
    #[serde(default, deserialize_with = "crate::library::flag")]
    choose: bool,
}

/// The discussion section of a title, fetched by web/title.js so AniList never holds the page up.
pub async fn discussion(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    discussion_of(&app, &settings, id, Look { find: false, q: String::new(), choose: false }).await
}

pub async fn find_on_anilist(State(app): Shared, settings: Settings, headers: HeaderMap, Path(id): Path<i64>, Json(look): Json<Look>) -> Result<Response, Failure> {
    if !is_own_request(&headers) {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    discussion_of(&app, &settings, id, Look { find: true, ..look }).await
}

async fn discussion_of(app: &App, settings: &Settings, id: i64, look: Look) -> Result<Response, Failure> {
    if app.privacy(settings).await.hides(id) || !app.automation.config().await.anilist {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let manga = app.api.manga(id).await?;
    let html = match (crate::anilist::linked(&manga.meta), look.find) {
        (Some(anilist), false) if anilist > 0 => match app.anilist.details(anilist).await {
            Ok(details) => discussion_html(&Discussion::Found(details)),
            Err(cause) => down(&cause),
        },
        (Some(0), false) => discussion_html(&Discussion::NotThere),
        (_, true) => {
            let name = if look.q.trim().is_empty() { manga.title.clone() } else { look.q.trim().chars().take(200).collect() };
            match app.anilist.search(&name).await {
                // Clear enough to use at once; it can still be changed.
                Ok(found) => match crate::anilist::clear_match(&name, &found).filter(|_| look.q.trim().is_empty() && !look.choose) {
                    Some(anilist) => {
                        app.api.set_manga_meta(id, crate::anilist::META, &anilist.to_string()).await?;
                        app.library.forget(); // its other names count in Browse and Duplicates
                        match app.anilist.details(anilist).await {
                            Ok(details) => discussion_html(&Discussion::Found(details)),
                            Err(cause) => down(&cause),
                        }
                    }
                    None => discussion_html(&Discussion::Choose(name, found)),
                },
                Err(cause) => down(&cause),
            }
        }
        _ => discussion_html(&Discussion::Ask),
    };
    Ok(html.into_response())
}

#[derive(Deserialize)]
pub struct AniListChoice {
    manga: i64,
    /// The AniList title; 0 for "not on AniList"; none to forget the choice.
    anilist: Option<i64>,
}

pub async fn set_anilist(State(app): Shared, headers: HeaderMap, Json(body): Json<AniListChoice>) -> Response {
    if !is_own_request(&headers) || body.anilist.is_some_and(|id| id < 0) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match body.anilist {
        Some(id) => app.api.set_manga_meta(body.manga, crate::anilist::META, &id.to_string()).await,
        None => app.api.delete_manga_meta(body.manga, crate::anilist::META).await,
    };
    app.library.forget(); // its other names count in Browse and Duplicates
    // Its names and details soon, in the background.
    if let (Ok(()), Some(id)) = (&result, body.anilist) {
        if app.automation.config().await.anilist {
            app.anilist.want(id);
        }
    }
    outcome(result)
}

/// What the About tab shows from AniList, fetched again by web/title.js after the link changed.
pub async fn about_anilist(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    if app.privacy(&settings).await.hides(id) || !app.automation.config().await.anilist {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let manga = app.api.manga(id).await?;
    let info = match crate::anilist::linked_id(&manga.meta) {
        // Just linked, so asked for now; when AniList does not answer, the background tries later.
        Some(anilist) => match app.anilist.kept_info(anilist) {
            Some(info) => Some(info),
            None => app.anilist.fetch_info(anilist).await.inspect_err(|cause| eprintln!("anilist: {cause}")).ok(),
        },
        None => None,
    };
    Ok(anilist_about(&manga, info.as_ref()).into_response())
}

enum Discussion {
    /// Not looked up yet.
    Ask,
    Choose(String, Vec<crate::anilist::Candidate>),
    Found(crate::anilist::Details),
    NotThere,
    Down,
}

/// AniList did not answer: the log says why, the page only that it did not.
fn down(cause: &str) -> Html {
    eprintln!("anilist: {cause}");
    discussion_html(&Discussion::Down)
}

fn discussion_html(state: &Discussion) -> Html {
    let ago = |seconds: i64| {
        let days = (jiff::Timestamp::now().as_second() - seconds).max(0) / 86400;
        match days { 0 => "today".to_string(), 1 => "yesterday".into(), d if d < 60 => format!("{d} days ago"), d => format!("{} months ago", d / 30) }
    };
    html! {
        p class="text-xs text-muted" { "From AniList" }
        @match state {
            Discussion::Ask => {
                p class="mt-1 text-sm text-muted" { "Scores, reviews and forum threads about this title. Looking it up sends its name to AniList." }
                button class={ (BUTTON) " -ml-3" } data-anilist-find { (icon!("search")) "Find on AniList" }
            }
            Discussion::Choose(name, found) => {
                @if found.is_empty() {
                    p class="mt-1 text-sm text-muted" { "AniList knows no title called " q { (name) } "." }
                } @else {
                    p class="mt-1 text-sm text-muted" { "Which of these is it?" }
                    ul class="mt-1" {
                        @for candidate in found {
                            li class="flex items-center gap-2 border-b border-line py-1" {
                                span class="min-w-0 flex-1 text-sm" {
                                    span class="block truncate font-medium" { (candidate.name()) }
                                    span class="block truncate text-xs text-muted" {
                                        @if let Some(year) = candidate.year { (year) }
                                        @if let Some(format) = &candidate.format { " " (format.replace('_', " ").to_lowercase()) }
                                        @if let Some(chapters) = candidate.chapters { ", " (chapters) " chapters" }
                                        @if candidate.names.len() > 1 { ", also " (candidate.names[1..].iter().take(2).cloned().collect::<Vec<_>>().join(", ")) }
                                    }
                                }
                                button class={ (BUTTON) " border border-line" } data-anilist=(candidate.id) { (icon!("check2")) "This one" }
                            }
                        }
                    }
                }
                form class="mt-2 flex gap-2" data-anilist-search {
                    input name="q" value=(name) aria-label="Another name to look for" autocomplete="off" class={ (FIELD) " min-w-0 flex-1" };
                    button class=(BUTTON) aria-label="Look for this name" { (icon!("search")) }
                }
                button class={ (BUTTON) " -ml-3" } data-anilist="0" { (icon!("x-circle")) "It is not on AniList" }
            }
            Discussion::Found(details) => {
                // web/title.js refreshes what the About tab shows from AniList when this changes.
                span hidden data-linked=(details.id) {}
                p class="mt-1 text-sm" {
                    @if let Some(score) = details.score { b class="text-base" { (score) "%" } " average score" }
                    @if let Some(popularity) = details.popularity { span class="text-muted" { @if details.score.is_some() { ", " } (popularity) " readers" } }
                }
                @if !details.reviews.is_empty() {
                    h3 class="mt-3 text-xs font-semibold text-muted" { "Reviews" }
                    ul {
                        @for review in &details.reviews {
                            li class="py-1.5 text-sm" {
                                a class="hover:text-highlight" href=(review.url) target="_blank" rel="noopener noreferrer" { (review.summary) }
                                span class="block text-xs text-muted" {
                                    (review.score) "/100 by " (review.user)
                                    @if review.rated > 0 { ", " (review.helpful) " of " (review.rated) " found it helpful" }
                                }
                            }
                        }
                    }
                }
                @if !details.threads.is_empty() {
                    h3 class="mt-3 text-xs font-semibold text-muted" { "Forum" }
                    ul {
                        @for thread in &details.threads {
                            li class="py-1.5 text-sm" {
                                a class="hover:text-highlight" href=(thread.url) target="_blank" rel="noopener noreferrer" { (thread.title) }
                                span class="block text-xs text-muted" { (thread.replies) @if thread.replies == 1 { " reply" } @else { " replies" } ", last " (ago(thread.at)) }
                            }
                        }
                    }
                }
                @if details.reviews.is_empty() && details.threads.is_empty() { p class="mt-1 text-sm text-muted" { "No reviews or threads yet." } }
                div class="mt-2 flex flex-wrap gap-x-3" {
                    a class={ (BUTTON) " -ml-3" } href=(details.url) target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) "Open on AniList" }
                    button class=(BUTTON) data-anilist-choose { (icon!("arrow-left-right")) "Not this title?" }
                }
            }
            Discussion::NotThere => {
                span hidden data-linked="0" {}
                p class="mt-1 text-sm text-muted" { "Marked as not on AniList." }
                button class={ (BUTTON) " -ml-3" } data-anilist-find { (icon!("search")) "Look again" }
            }
            Discussion::Down => {
                p class="mt-1 text-sm text-muted" { "AniList did not answer. The rest of Mangarove works as usual; try again later." }
                button class={ (BUTTON) " -ml-3" } data-anilist-retry { (icon!("arrow-counterclockwise")) "Try again" }
            }
        }
    }
}

/* ---- MangaUpdates: the newest chapter out anywhere, and who translates it ---- */

pub async fn mangaupdates_part(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    mangaupdates_of(&app, &settings, id, Look { find: false, q: String::new(), choose: false }).await
}

pub async fn find_on_mangaupdates(State(app): Shared, settings: Settings, headers: HeaderMap, Path(id): Path<i64>, Json(look): Json<Look>) -> Result<Response, Failure> {
    if !is_own_request(&headers) {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    mangaupdates_of(&app, &settings, id, Look { find: true, ..look }).await
}

enum Updates {
    Ask,
    Choose(String, Vec<crate::mangaupdates::Candidate>),
    /// What MangaUpdates knows, and the newest chapter number the source has.
    Found(crate::mangaupdates::Info, f64),
    NotThere,
    Down,
}

async fn mangaupdates_of(app: &App, settings: &Settings, id: i64, look: Look) -> Result<Response, Failure> {
    if app.privacy(settings).await.hides(id) || !app.automation.config().await.mangaupdates {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let manga = app.api.manga(id).await?;
    let newest = manga.chapters.nodes.iter().map(|c| c.chapter_number).fold(0.0, f64::max);
    let found = |result: Result<crate::mangaupdates::Info, String>| match result {
        Ok(info) => Updates::Found(info, newest),
        Err(cause) => {
            eprintln!("mangaupdates: {cause}");
            Updates::Down
        }
    };
    let state = match (crate::mangaupdates::linked(&manga.meta), look.find) {
        (Some(series), false) if series > 0 => found(app.mangaupdates.info(series).await),
        (Some(0), false) => Updates::NotThere,
        (_, true) => {
            let name = if look.q.trim().is_empty() { manga.title.clone() } else { look.q.trim().chars().take(200).collect() };
            match app.mangaupdates.search(&name).await {
                // Clear enough to use at once; it can still be changed.
                Ok(candidates) => match crate::mangaupdates::clear_match(&name, &candidates).filter(|_| look.q.trim().is_empty() && !look.choose) {
                    Some(series) => {
                        app.api.set_manga_meta(id, crate::mangaupdates::META, &series.to_string()).await?;
                        found(app.mangaupdates.fetch(series).await)
                    }
                    None => Updates::Choose(name, candidates),
                },
                Err(cause) => found(Err(cause)),
            }
        }
        _ => Updates::Ask,
    };
    Ok(mangaupdates_html(&state).into_response())
}

#[derive(Deserialize)]
pub struct UpdatesChoice {
    manga: i64,
    /// The MangaUpdates series; 0 for "not there"; none to forget the choice.
    series: Option<i64>,
}

pub async fn set_mangaupdates(State(app): Shared, headers: HeaderMap, Json(body): Json<UpdatesChoice>) -> Response {
    if !is_own_request(&headers) || body.series.is_some_and(|id| id < 0) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match body.series {
        Some(id) => app.api.set_manga_meta(body.manga, crate::mangaupdates::META, &id.to_string()).await,
        None => app.api.delete_manga_meta(body.manga, crate::mangaupdates::META).await,
    };
    outcome(result)
}

/// A chapter number as people write it: 12, or 12.5.
fn chapter_number(n: f64) -> String {
    if n.fract() == 0.0 { format!("{}", n as i64) } else { format!("{n}") }
}

fn mangaupdates_html(state: &Updates) -> Html {
    let find_again = |label: &str| html! { button class={ (BUTTON) " -ml-3" } data-mu-find { (icon!("search")) (label) } };
    html! {
        h3 class="text-xs text-muted" { "From MangaUpdates" }
        @match state {
            Updates::Ask => {
                p class="mt-1 text-sm text-muted" { "The newest chapter out anywhere, and which groups translate this title. Looking it up sends its name to MangaUpdates." }
                (find_again("Find on MangaUpdates"))
            }
            Updates::Choose(name, found) => {
                @if found.is_empty() {
                    p class="mt-1 text-sm text-muted" { "MangaUpdates knows no title called " q { (name) } "." }
                } @else {
                    p class="mt-1 text-sm text-muted" { "Which of these is it?" }
                    ul class="mt-1" {
                        @for candidate in found {
                            li class="flex items-center gap-2 border-b border-line py-1" {
                                span class="min-w-0 flex-1 text-sm" {
                                    span class="block truncate font-medium" { (candidate.name) }
                                    span class="block truncate text-xs text-muted" {
                                        (candidate.kind.as_deref().unwrap_or("")) @if let Some(year) = &candidate.year { " from " (year) }
                                        @if let Some(other) = &candidate.matched { ", also " (other) }
                                    }
                                }
                                button class={ (BUTTON) " border border-line" } data-mu=(candidate.id) { (icon!("check2")) "This one" }
                            }
                        }
                    }
                }
                form class="mt-2 flex gap-2" data-mu-search {
                    input name="q" value=(name) aria-label="Another name to look for on MangaUpdates" autocomplete="off" class={ (FIELD) " min-w-0 flex-1" };
                    button class=(BUTTON) aria-label="Look for this name" { (icon!("search")) }
                }
                button class={ (BUTTON) " -ml-3" } data-mu="0" { (icon!("x-circle")) "It is not on MangaUpdates" }
            }
            Updates::Found(info, newest) => {
                p id="mu-latest" class="mt-1 text-sm" {
                    @match info.latest {
                        Some(latest) => {
                            "Newest chapter out: " b { (chapter_number(latest)) }
                            @if info.completed { ", complete" }
                            "."
                            @match info.behind(*newest) {
                                Some(gap) => { " " span class="font-semibold text-highlight" { "Your source is " (chapter_number(gap)) " behind" } ", at " (chapter_number(*newest)) "." }
                                None => { " " span class="text-muted" { "Your source has it." } }
                            }
                        }
                        None => { span class="text-muted" { "MangaUpdates knows no chapter number yet." } }
                    }
                }
                @if !info.groups.is_empty() {
                    p id="mu-groups" class="mt-1 text-sm text-muted" {
                        "Translated by "
                        @for (i, group) in info.groups.iter().enumerate() {
                            @if i > 0 { ", " }
                            @let label = html! { (group.name) @if !group.active { " (no longer)" } };
                            @if group.url.is_empty() { (label) } @else { a class="underline decoration-line underline-offset-4 hover:text-fg" href=(group.url) target="_blank" rel="noopener noreferrer" { (label) } }
                        }
                    }
                }
                @if !info.releases.is_empty() {
                    details id="mu-releases" class="mt-1 text-sm" {
                        summary class="inline-flex min-h-11 cursor-pointer items-center gap-2 text-muted" { (icon!("clock-history")) "Latest releases" }
                        ul class="text-muted" {
                            @for release in &info.releases {
                                li class="py-0.5" { "Chapter " (release.chapter) @if !release.groups.is_empty() { " by " (release.groups) } @if !release.date.is_empty() { ", " (release.date) } }
                            }
                        }
                    }
                }
                div class="mt-1 flex flex-wrap gap-x-3" {
                    @if !info.url.is_empty() { a class={ (BUTTON) " -ml-3" } href=(info.url) target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) "Open on MangaUpdates" } }
                    button class=(BUTTON) data-mu-choose { (icon!("arrow-left-right")) "Not this title?" }
                }
            }
            Updates::NotThere => {
                p class="mt-1 text-sm text-muted" { "Marked as not on MangaUpdates." }
                (find_again("Look again"))
            }
            Updates::Down => {
                p class="mt-1 text-sm text-muted" { "MangaUpdates did not answer. The rest of Mangarove works as usual; try again later." }
                button class={ (BUTTON) " -ml-3" } data-mu-retry { (icon!("arrow-counterclockwise")) "Try again" }
            }
        }
    }
}

/// One line of facts from AniList, such as "Manhwa from 2018, still coming out. Story by A, art by B."
fn anilist_facts(info: &crate::anilist::Info) -> String {
    let mut first = info.kind.as_deref().map(|kind| { let mut k = kind.to_string(); k[..1].make_ascii_uppercase(); k }).unwrap_or_default();
    if let Some(year) = info.year {
        first = if first.is_empty() { format!("From {year}") } else { format!("{first} from {year}") };
    }
    if let Some(status) = &info.status {
        first = if first.is_empty() { let mut s = status.clone(); s[..1].make_ascii_uppercase(); s } else { format!("{first}, {status}") };
    }
    let names = |list: &[String]| list.join(", ");
    let people = match (info.story.is_empty(), info.art.is_empty()) {
        (false, false) if info.story == info.art => format!("Story and art by {}", names(&info.story)),
        (false, false) => format!("Story by {}, art by {}", names(&info.story), names(&info.art)),
        (false, true) => format!("Story by {}", names(&info.story)),
        (true, false) => format!("Art by {}", names(&info.art)),
        (true, true) => String::new(),
    };
    [first, people].into_iter().filter(|part| !part.is_empty()).map(|part| part + ".").collect::<Vec<_>>().join(" ")
}

/// Related or similar titles from AniList, each a search in one's own sources.
fn anilist_titles(id: &str, heading: &str, titles: &[crate::anilist::Related]) -> Html {
    html! {
        @if !titles.is_empty() {
            h3 class="mt-3 text-xs font-semibold text-muted" { (heading) }
            ul id=(id) {
                @for related in titles {
                    li {
                        a class="flex min-h-11 flex-col justify-center py-1 text-sm hover:text-highlight" href={ "/browse?q=" (crate::library::encode(related.title.name())) } title="Search your sources" {
                            span class="flex items-center gap-2" { span class="truncate" { (related.title.name()) } span class="shrink-0 text-muted" { (icon!("search")) } }
                            span class="text-xs text-muted" {
                                (related.relation)
                                @if let Some(year) = related.title.year { @if !related.relation.is_empty() { ", " } (year) }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// What the About tab shows from AniList: other names and a line of facts at a glance; its
/// description, tags and related titles on request. Each part says where it comes from.
fn anilist_about(manga: &Manga, info: Option<&crate::anilist::Info>) -> Html {
    let Some(info) = info else { return html! {} };
    let title = crate::search::key(&manga.title);
    let others: Vec<&str> = info.names.iter().map(String::as_str).filter(|n| crate::search::key(n) != title).collect();
    let facts = anilist_facts(info);
    let source_about = manga.description.as_deref().unwrap_or("").trim();
    // The same text as the source's says nothing new.
    let is_same_about = |a: &str, b: &str| crate::search::key(&a.chars().take(120).collect::<String>()) == crate::search::key(&b.chars().take(120).collect::<String>());
    let about = Some(info.description.as_str()).filter(|d| !d.is_empty() && !is_same_about(d, source_about));
    let has_more = (about.is_some() && !source_about.is_empty()) || !info.tags.is_empty() || !info.related.is_empty() || !info.similar.is_empty();
    html! {
        p class="mt-4 text-xs text-muted" {
            "From "
            @if info.url.is_empty() { "AniList" } @else { a class="underline hover:text-fg" href=(info.url) target="_blank" rel="noopener noreferrer" { "AniList" } }
        }
        @if !others.is_empty() {
            p id="names" class="folded mt-1 text-sm" data-fold { span class="text-muted" { "Also called " } (others.join(", ")) }
            button class={ (BUTTON) " -ml-3" } data-unfold="names" aria-controls="names" aria-expanded="false" data-more="All names" data-less="Fewer names" hidden { (icon!("chevron-down")) span class="fold-label" { "All names" } }
        }
        @if !facts.is_empty() { p id="anilist-facts" class="mt-1 text-sm text-muted" { (facts) } }
        @if let Some(about) = about.filter(|_| source_about.is_empty()) {
            p id="anilist-about" class="folded mt-2 whitespace-pre-line text-sm leading-relaxed text-muted" data-fold { (about) }
            button class={ (BUTTON) " -ml-3" } data-unfold="anilist-about" aria-controls="anilist-about" aria-expanded="false" data-more="More" data-less="Less" hidden { (icon!("chevron-down")) span class="fold-label" { "More" } }
        }
        @if has_more {
            details id="anilist-more" class="mt-1" {
                summary class="flex min-h-11 cursor-pointer items-center gap-1 text-sm font-medium" { "More from AniList" (icon!("chevron-down")) }
                @if let Some(about) = about.filter(|_| !source_about.is_empty()) {
                    h3 class="mt-1 text-xs font-semibold text-muted" { "Description" }
                    p class="whitespace-pre-line text-sm leading-relaxed text-muted" { (about) }
                }
                @if !info.tags.is_empty() {
                    h3 class="mt-3 text-xs font-semibold text-muted" { "Tags" }
                    p id="anilist-tags" class="mt-1 flex flex-wrap gap-1.5 text-sm" { @for tag in &info.tags { span class="rounded-full bg-surface px-3 py-1" { (tag) } } }
                }
                (anilist_titles("anilist-related", "Related titles", &info.related))
                (anilist_titles("anilist-similar", "Similar titles", &info.similar))
                @if !info.related.is_empty() || !info.similar.is_empty() { p class="mt-1 text-xs text-muted" { "A name opens a search in your sources." } }
            }
        }
    }
}

/// Opens a chapter on its source's site; the title's page there when the chapter has none.
pub async fn chapter_at_source(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    if let Some(page) = app.hidden(&settings, app.api.manga_id_of(id).await?).await {
        return Ok(page);
    }
    Ok(match app.api.chapter_url(id).await? {
        Some(url) => Redirect::to(&url).into_response(),
        None => {
            let frame = app.frame(settings).await;
            layout("Not on the web", Place::Manga, &frame, &View::default(), &[], html! {
                main class="max-w-xl px-3 pt-6 sm:px-6" {
                    h1 class="text-xl font-bold" { "No web page for this chapter" }
                    p class="mt-2 text-muted" { "Its source does not give an address on the web." }
                    a class={ (BUTTON) " mt-4 -ml-3" } href={ "/r/" (id) } { (icon!("arrow-left")) "Back to the chapter" }
                }
            })
            .into_response()
        }
    })
}

/// The cover as the source has it, for the larger view and saving.
pub async fn full_cover(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Response {
    if app.hides_picture(&settings, id).await {
        return StatusCode::NOT_FOUND.into_response();
    }
    let fetched = async { app.api.bytes(&app.api.thumbnail_url(id).await?).await }.await;
    match fetched {
        Ok((mime, bytes)) => picture(&mime, "private, max-age=86400", bytes.into()),
        Err(cause) => {
            eprintln!("full cover {id}: {cause}");
            StatusCode::NOT_FOUND.into_response()
        }
    }
}

/// Where the chapter view of a title is remembered, in Suwayomi, so every device shares it.
pub const CHAPTER_VIEW_META: &str = "mangarove_chapters";

pub async fn manga(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<i64>,
    RawQuery(query): RawQuery,
) -> Result<Response, Failure> {
    app.settle().await;
    if let Some(page) = app.hidden(&settings, id).await {
        return Ok(page);
    }
    let (mut manga, categories) = tokio::try_join!(app.api.manga(id), app.category_list())?;
    // A title fresh from the results only has a name so far.
    if !manga.in_library && (!manga.initialized || manga.chapters.nodes.is_empty()) {
        match app.api.refresh(id).await {
            Ok(()) => manga = app.api.manga(id).await?,
            Err(cause) => eprintln!("details of {id}: {cause}"),
        }
    }
    let general = chapters::ChapterView::new(settings.get("chapters") != "old");
    let remembered = manga.meta.iter().find(|m| m.key == CHAPTER_VIEW_META).map(|m| m.value.clone());
    let kept = remembered.as_deref().map_or(general.clone(), |text| chapters::ChapterView::parse(text, &general));
    let view = match query.as_deref().filter(|q| !q.is_empty()) {
        Some(query) => {
            let view = chapters::ChapterView::parse(query, &kept);
            // A choice made here is kept for this title; writing it never holds the page up.
            if remembered.as_deref() != Some(view.query().as_str()) && view != kept && manga.in_library {
                let (api, value) = (app.api.clone(), view.query());
                tokio::spawn(async move {
                    if let Err(cause) = api.set_manga_meta(id, CHAPTER_VIEW_META, &value).await {
                        eprintln!("chapter view of {id}: {cause}");
                    }
                });
            }
            view
        }
        None => kept,
    };
    let source_tags = source_tag_links(&app, &manga).await;
    // Before a title is added: whether it seems to be in the library already.
    let same: Vec<(i64, String, String)> = if manga.in_library { Vec::new() } else {
        let cards = app.privacy(&settings).await.cards(app.cards().await.unwrap_or_default());
        let anilist = crate::pages::duplicates::anilist_names(&app, &cards).await;
        crate::duplicates::likely(&crate::pages::duplicates::items(&cards, &anilist), id, &manga.title, manga.author.as_deref())
            .into_iter()
            .filter_map(|(other, _)| cards.iter().find(|c| c.id == other))
            .map(|c| (c.id, c.title.clone(), if c.source.is_some() { c.source_name().to_string() } else { "source not installed".into() }))
            .collect()
    };
    let plan = app.calendar.lock().unwrap().clone();
    let next = plan.as_ref().and_then(|plan| plan.estimates.get(&id).map(|e| crate::pages::calendar::next_line(e, plan.today.unwrap_or(e.next))));
    let has_anilist = app.automation.config().await.anilist;
    // Only what is kept: AniList never holds the page up. Missing or old names are fetched in the background.
    let from_anilist = crate::anilist::linked_id(&manga.meta).filter(|_| has_anilist).and_then(|anilist| {
        app.anilist.want(anilist);
        app.anilist.kept_info(anilist)
    });
    let status = manga.source.as_ref().map(|s| app.source_status.of(&s.id)).unwrap_or_default();
    let has_updates = app.automation.config().await.mangaupdates;
    Ok(title_page(&manga, &categories, &view, &source_tags, &status, next.as_deref(), has_anilist, has_updates, from_anilist.as_ref(), &same, &app.frame(settings).await).into_response())
}

/// For each tag of a title, the address that looks for it in the same source, when the source
/// has a matching filter. Best effort: a slow source never holds the page up.
pub async fn source_tag_links(app: &App, manga: &suwayomi::Manga) -> HashMap<String, String> {
    let Some(source) = manga.source.as_ref().filter(|s| !s.id.is_empty() && !manga.genre.is_empty()) else { return HashMap::new() };
    let known = app.filters.lock().unwrap().get(&source.id).cloned();
    let filters = match known {
        Some(list) => list,
        None => match tokio::time::timeout(Duration::from_millis(1500), app.api.filters(&source.id)).await {
            Ok(Ok(list)) => {
                app.filters.lock().unwrap().insert(source.id.clone(), list.clone());
                list
            }
            _ => return HashMap::new(),
        },
    };
    manga.genre.iter()
        .filter_map(|tag| tags::source_filter(&filters, tag).map(|param| (tags::key(tag), format!("/browse/{}?{param}", source.id))))
        .collect()
}

/// The chapter with this number, as after the chapter list changed; else the title.
pub async fn chapter_by_number(State(app): Shared, settings: Settings, Path((id, number)): Path<(i64, f64)>) -> Result<Response, Failure> {
    app.settle().await;
    if let Some(page) = app.hidden(&settings, id).await {
        return Ok(page);
    }

    let manga = app.api.manga(id).await?;
    Ok(match manga.chapters.nodes.iter().find(|c| c.chapter_number == number) {
        Some(chapter) => Redirect::to(&format!("/r/{}", chapter.id)),
        None => Redirect::to(&format!("/m/{id}")),
    }
    .into_response())
}

pub async fn continue_reading(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    app.settle().await;
    if let Some(page) = app.hidden(&settings, id).await {
        return Ok(page);
    }

    let manga = app.api.manga(id).await?;
    let list = &manga.chapters.nodes;
    let target = Groups::for_title(&manga).first_unread(list).map(|i| &list[i]).or(list.last());
    Ok(match target {
        Some(chapter) => Redirect::to(&format!("/r/{}", chapter.id)),
        None => Redirect::to(&format!("/m/{id}")),
    }
    .into_response())
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MangaAction {
    Add,
    Remove,
    Refresh,
}

#[derive(Deserialize)]
pub struct MangaChange {
    id: i64,
    action: MangaAction,
}

pub async fn change_manga(State(app): Shared, headers: HeaderMap, Json(body): Json<MangaChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match body.action {
        MangaAction::Add => app.api.set_in_library(body.id, true).await,
        MangaAction::Remove => app.api.set_in_library(body.id, false).await,
        MangaAction::Refresh => app.api.refresh(body.id).await,
    };
    app.forget();
    app.updates.forget();
    outcome(result)
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Read,
    Unread,
    Bookmark,
    Unbookmark,
    Download,
    Cancel,
    Delete,
}

#[derive(Deserialize)]
pub struct Change {
    ids: Vec<i64>,
    action: Action,
}

pub async fn chapters(State(app): Shared, headers: HeaderMap, Json(body): Json<Change>) -> Response {
    // Enough for every chapter of the longest titles; a body of millions is not one.
    if !is_own_request(&headers) || body.ids.is_empty() || body.ids.len() > 20_000 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    // A chapter is read or unread whichever group made it, so its copies change with it.
    let expanded = match body.action {
        Action::Read | Action::Unread => app.api.with_copies(&body.ids).await.unwrap_or_else(|_| body.ids.clone()),
        _ => body.ids.clone(),
    };
    let ids = &expanded;
    let result = match body.action {
        Action::Read => app.api.set_read(ids, true).await,
        Action::Unread => app.api.set_read(ids, false).await,
        Action::Bookmark => app.api.set_bookmarked(ids, true).await,
        Action::Unbookmark => app.api.set_bookmarked(ids, false).await,
        Action::Download => app.api.download(ids).await,
        Action::Cancel => app.api.cancel_download(ids).await,
        Action::Delete => app.api.delete_downloads(ids).await,
    };
    if result.is_ok() && matches!(body.action, Action::Read | Action::Unread) {
        app.mark_updates(ids, matches!(body.action, Action::Read));
    }
    if result.is_ok() && matches!(body.action, Action::Read) {
        app.read_elsewhere(ids).await;
    }
    if result.is_ok() {
        app.saving.mark_changed();
    }
    if matches!(body.action, Action::Download | Action::Cancel | Action::Delete) {
        app.queue_counts.forget();
    }
    app.forget();
    outcome(result)
}


#[allow(clippy::too_many_arguments)]
pub fn title_page(manga: &Manga, categories: &[Category], view: &ChapterView, source_tags: &std::collections::HashMap<String, String>, source_status: &crate::status::Status, expected: Option<&str>, has_discussion: bool, has_updates: bool, from_anilist: Option<&crate::anilist::Info>, same: &[(i64, String, String)], frame: &Frame) -> Html {
    let chapters = &manga.chapters.nodes;
    let choice = Groups::for_title(&manga);
    let all_groups = groups::all(chapters);
    // Each chapter counts once, whichever groups made it.
    let unread = choice.unread(chapters);
    let next = choice.first_unread(chapters).map(|i| &chapters[i]);
    let started = chapters.iter().any(|c| c.is_read || c.last_page_read > 0);
    // One group for every chapter says nothing; only name groups when they differ.
    let has_groups = all_groups.len() > 1;
    let hidden_count = chapters.iter().filter(|c| !choice.is_group_shown(c)).count();
    // Notes between chapters (crate::notes) stay in the list, out of sight until asked for.
    let note_count = chapters.iter().filter(|c| choice.is_group_shown(c) && choice.is_note(c)).count();
    let keeps_notes = crate::notes::keeps(&manga.meta) && crate::notes::rule() != crate::notes::Rule::Off
        && chapters.iter().any(|c| crate::notes::is_in_between(c.chapter_number));
    // Gaps only make sense in the whole list, in an order of chapters.
    let gaps = if view.filters.is_empty() && view.by != chapters::By::Date { groups::gaps(chapters, &choice) } else { Vec::new() };
    let gap_after = |index: usize| gaps.iter().find(|g| g.after == index);
    // Only links to a web site, never anything a source made up.
    let at_source = manga.real_url.as_deref().filter(|url| url.starts_with("https://") || url.starts_with("http://"));
    let description = manga.description.as_deref().filter(|d| !d.is_empty());
    let note = note_in(&manga.meta);
    layout(&manga.title, Place::Manga, frame, &View::default(), &["title.js"], html! {
        main class="max-w-7xl px-3 pb-12 sm:px-6" {
            div class="sticky top-0 z-5 -mx-3 flex items-center bg-canvas px-1 py-2 sm:mx-0 sm:px-0 md:static md:pt-5" {
                a class={ (BUTTON) " md:-ml-3" } href=(frame.settings.library.address()) data-back title="Back" { (act(icon!("arrow-left"), "Back")) }
            }
            div class="gap-10 lg:grid lg:grid-cols-[20rem_minmax(0,1fr)]" {
                // On large screens this column scrolls by itself, so a long description is
                // always in reach and never waits for the end of the chapter list.
                section class="side-column lg:sticky lg:top-0 lg:max-h-dvh lg:self-start lg:overflow-y-auto lg:pb-6 lg:pr-2" {
                    div class="flex gap-4 lg:block" {
                        button type="button" class="cover w-28 shrink-0 self-start sm:w-40 lg:mx-auto lg:block lg:w-56" data-open="cover-view" title="Larger cover" {
                            // Named by the picture's words and the unread count it shows.
                            img src={ "/cover/" (manga.id) } alt="Larger cover" width="320" height="480";
                            (obi(unread as i64))
                        }
                        div class="min-w-0 flex-1 lg:mt-5" {
                            h1 class="text-xl font-bold leading-tight tracking-tight text-balance lg:text-2xl" { (manga.title) }
                            @if let Some(author) = manga.author.as_deref().filter(|a| !a.is_empty()) { p class="mt-2 text-sm" { (author) } }
                            @if let Some(expected) = expected { p id="next-chapter" class="mt-1 text-sm text-muted" { a class="hover:text-highlight" href="/calendar" { (expected) } } }
                        }
                    }
                    @if let Some(chapter) = next.or(chapters.last()) {
                        a class={ (PRIMARY) " mt-4 w-full" } href={ "/m/" (manga.id) "/continue" } {
                            (icon!("play-fill"))
                            span class="truncate" { (if next.is_none() { "Reread " } else if started { "Continue " } else { "Start " }) (chapter.name) }
                        }
                    }
                    div class="mt-3 flex flex-wrap gap-2" data-id=(manga.id) {
                        @if manga.in_library {
                            button class={ (BUTTON) " -ml-3" } data-manga-do="remove" data-yes="Remove" data-confirm="Remove this title from your library?" title="In library" { (act(icon!("bookmark-check-fill"), "In library")) }
                        } @else {
                            @if !same.is_empty() {
                                div id="already-there" class="w-full rounded-md bg-surface p-3 text-sm" {
                                    p { "This seems to be in your library already:" }
                                    ul class="mt-1" {
                                        @for (other, name, source) in same {
                                            li { a class="underline hover:text-highlight" href={ "/m/" (other) } { (name) } span class="text-muted" { " from " (source) } }
                                        }
                                    }
                                    a class={ (BUTTON) " -ml-3 mt-1" } href={ "/duplicates/compare?ids=" (manga.id) @for (other, ..) in same { "," (other) } } { (icon!("layout-split")) "Compare" }
                                }
                            }
                            button class={ (BUTTON) " w-full border border-brand" } data-manga-do="add" { (icon!("bookmark-plus")) "Add to library" }
                        }
                        @if manga.source.is_some() {
                            button class=(BUTTON) data-manga-do="refresh" title="Ask the source for new chapters" { (act(icon!("arrow-repeat"), "Refresh")) }
                        }
                        button class=(BUTTON) data-share=(manga.title) title="Share or copy the link" { (act(icon!("share"), "Share")) }
                    }
                    @if manga.source.is_none() {
                        p class="mt-3 text-sm text-highlight" { "The source of this title is no longer installed, so it gets no new chapters. Use Move to pick another one." }
                    }
                    // About, comments and the rest, one at a time. web/title.js switches between them and
                    // remembers the last one on this device.
                    div class="title-tabs mt-5" {
                        div class="tabs" role="tablist" aria-label="More on this title" {
                            @for (key, symbol, label) in [("about", icon!("info-circle"), "About"), ("comments", icon!("chat-left-text"), "Comments"), ("other", icon!("three-dots"), "Other")] {
                                button type="button" role="tab" id={ "tab-" (key) } aria-controls={ "panel-" (key) } aria-selected=(key == "about")
                                    tabindex=(if key == "about" { "0" } else { "-1" }) data-tab=(key) { (symbol) (label) }
                            }
                        }
                        div id="panel-about" role="tabpanel" aria-labelledby="tab-about" class="tab-panel" {
                            p id="status" class="text-sm text-muted" {
                                (library::status(&manga.status)) @if let Some(source) = &manga.source { " on " (source.display_name) " " (source_dot(source_status)) }
                            }
                            // A tag opens the library with it. Two rows at first; web/title.js offers the rest.
                            div id="tags" class="folded mt-2 flex flex-wrap gap-1.5 text-sm" data-fold {
                                @if manga.genre.is_empty() {
                                    p class="text-muted" { "No tags yet." }
                                    @if manga.source.is_some() { span data-id=(manga.id) { button class={ (BUTTON) " min-h-8 py-0 text-xs" } data-manga-do="refresh" { (icon!("arrow-repeat")) "Refresh" } } }
                                }
                                @for tag in &manga.genre {
                                    @let key = crate::tags::key(tag);
                                    span class="inline-flex items-center rounded-full bg-surface" {
                                        a class="inline-flex min-h-8 items-center px-3 hover:text-highlight" href=(frame.settings.library.with(|v| { v.category = None; v.tag = key.clone(); })) title={ "Titles in your library tagged " (tag) } { (tag) }
                                        @if let Some(address) = source_tags.get(&key) {
                                            a class="inline-flex min-h-8 items-center pr-2 text-muted hover:text-highlight" href=(address) aria-label={ (tag) " in this source" } title="Look for it in this source" { (icon!("search")) }
                                        }
                                    }
                                }
                            }
                            button class={ (BUTTON) " -ml-3" } data-unfold="tags" aria-controls="tags" aria-expanded="false" data-more={ "Show all " (manga.genre.len()) } data-less="Show fewer" hidden {
                                (icon!("chevron-down")) span class="fold-label" { "Show all " (manga.genre.len()) }
                            }
                            @if let Some(text) = description {
                                p id="about" class="folded mt-3 whitespace-pre-line text-sm leading-relaxed text-muted" data-fold { (text) }
                                button class={ (BUTTON) " -ml-3" } data-unfold="about" aria-controls="about" aria-expanded="false" data-more="More" data-less="Less" hidden { (icon!("chevron-down")) span class="fold-label" { "More" } }
                            } @else if from_anilist.is_none_or(|info| info.description.is_empty()) {
                                p class="mt-3 text-sm text-muted" { "The source gives no description." }
                            }
                            // Names and details from AniList beside the source's, when the title is linked there.
                            @if has_discussion {
                                section id="from-anilist" data-src={ "/m/" (manga.id) "/anilist/about" } data-linked=[from_anilist.map(|info| info.id)] {
                                    (anilist_about(manga, from_anilist))
                                }
                            }
                            // Filled in by web/title.js, so MangaUpdates never holds the page up.
                            @if has_updates {
                                section id="from-mangaupdates" class="mt-4" data-src={ "/m/" (manga.id) "/mangaupdates" } data-manga=(manga.id) aria-live="polite" {
                                    p class="text-sm text-muted" { "Loading…" }
                                }
                            }
                        }
                        div id="panel-comments" role="tabpanel" aria-labelledby="tab-comments" class="tab-panel" hidden {
                            // Filled in by web/title.js from AniList when the tab is opened, so it never holds the page up.
                            @if has_discussion {
                                section id="discussion" data-src={ "/m/" (manga.id) "/anilist" } data-manga=(manga.id) aria-live="polite" {
                                    p class="text-sm text-muted" { "Loading…" }
                                }
                            } @else {
                                p class="text-sm text-muted" {
                                    "Scores, reviews and forum threads can come from AniList. Switch that on in "
                                    a class="underline hover:text-fg" href="/settings#automation" { "Settings, under Automation" } "."
                                }
                            }
                        }
                        div id="panel-other" role="tabpanel" aria-labelledby="tab-other" class="tab-panel" hidden {
                            @if manga.in_library || at_source.is_some() || manga.source.is_some() {
                                div id="other-actions" class="-ml-3 mb-3 flex flex-wrap gap-x-2" {
                                    @if manga.in_library { a class=(BUTTON) href={ "/m/" (manga.id) "/move" } { (icon!("shuffle")) "Move to another source" } }
                                    @if let Some(url) = at_source {
                                        a class=(BUTTON) href=(url) target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) "Open on the source's site" }
                                    }
                                    // Covers are kept for good, so a new one at the source only comes when asked for.
                                    @if manga.source.is_some() {
                                        button class=(BUTTON) data-new-cover=(manga.id) title="Get the cover the source has now" { (icon!("image")) "New cover" }
                                    }
                                }
                            }
                            @if manga.in_library && categories.iter().any(|c| c.id != DEFAULT_CATEGORY) {
                                fieldset id="categories" data-manga=(manga.id) class="mb-4" {
                                    legend class="text-sm font-semibold" { "Categories" }
                                    div class="flex flex-wrap gap-x-5" {
                                        @for category in categories.iter().filter(|c| c.id != DEFAULT_CATEGORY) {
                                            label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm text-muted has-checked:text-fg" {
                                                input type="checkbox" value=(category.id) autocomplete="off" class="size-5 accent-brand"
                                                    checked[manga.categories.nodes.iter().any(|c| c.id == category.id)];
                                                @if let Some(icon) = shelf_icon(category) { (icon) }
                                                (category.name)
                                            }
                                        }
                                    }
                                }
                            }
                            // Filled in by web/title.js when the tab opens, so trackers never hold the page up.
                            section id="tracking" class="mb-4" data-src={ "/m/" (manga.id) "/tracking" } data-manga=(manga.id) aria-live="polite" {
                                p class="text-sm text-muted" { "Loading…" }
                            }
                            // A note of one's own; Suwayomi keeps it, so every device shows it.
                            section id="note" data-manga=(manga.id) {
                                div class="flex items-center justify-between gap-2" {
                                    h2 class="text-sm font-semibold" hidden[note.is_none()] { "Note" }
                                    button class={ (BUTTON) " -ml-3" } data-open="note-edit" title="A note of your own on this title" {
                                        (icon!("pencil")) span id="note-button" { @if note.is_some() { "Edit" } @else { "Add a note" } }
                                    }
                                }
                                p id="note-text" class="whitespace-pre-line break-words text-sm leading-relaxed" hidden[note.is_none()] { (note.unwrap_or_default()) }
                            }
                        }
                    }
                }
                // On phones the ordering, filters and downloads open from one button.
                section id="chapter-tools" class="tools mt-6 lg:mt-0" {
                    @let listed = chapters.len() - hidden_count - note_count;
                    @let shown = chapters.iter().filter(|c| choice.is_shown(c) && view.admits(c)).count();
                    div class="flex flex-wrap items-center gap-1 border-b border-line pb-2" {
                        h2 class="flex-1 text-lg font-bold" {
                            (listed) @if listed == 1 { " chapter" } @else { " chapters" }
                            @if shown < listed { span id="chapters-shown" class="text-sm font-normal text-muted" { ", " (shown) " shown" } }
                        }
                        button type="button" class={ (BUTTON) " -mr-2 md:hidden" } data-phone-fold="chapter-tools" aria-controls="chapter-options" aria-expanded="false" {
                            (icon!("sliders"))
                            span { (if view.newest_first { "Newest first" } else { "Oldest first" }) @if !view.filters.is_empty() { span class="text-highlight" { ", " (view.filters.len()) " filter" @if view.filters.len() > 1 { "s" } } } }
                        }
                        div id="chapter-options" class="phone-fold flex basis-full flex-wrap gap-1 md:basis-auto" {
                            @if has_groups {
                                button class=(BUTTON) data-open="groups-edit" title="Choose and order the groups that translate this title" { (act(icon!("people"), "Groups")) }
                            }
                            button class=(BUTTON) data-download-next="5" title="Download the next 5 unread chapters" { (act(icon!("cloud-download"), "Next 5")) }
                            button class=(BUTTON) data-download-next="9999" title="Download all unread chapters" { (act(icon!("cloud-download"), "All unread")) }
                        }
                    }
                    (chapter_controls(manga.id, view, next.is_some() || started))
                    @if chapters.is_empty() { p class=(EMPTY) { "The source returned no chapters. Use Refresh to ask again." } }
                    // Every chapter is in the list, in reading order in data-order, so "Next 5" and
                    // the chapter menu mean the same whatever is shown.
                    @if hidden_count > 0 {
                        p class="pt-2 text-sm text-muted" {
                            (hidden_count) @if hidden_count == 1 { " chapter" } @else { " chapters" } " of hidden groups not listed. "
                            button class="underline hover:text-fg" data-open="groups-edit" { "Groups" }
                        }
                    }
                    @if note_count > 0 {
                        p id="notes-line" class="pt-2 text-sm text-muted" data-manga=(manga.id) {
                            (note_count) @if note_count == 1 { " note between chapters left out. " } @else { " notes between chapters left out. " }
                            button type="button" class="underline hover:text-fg" data-show-notes aria-controls="chapters" aria-expanded="false" { "Show them" }
                            " · "
                            button type="button" class="underline hover:text-fg" data-notes-keep="1" { "Always list them here" }
                        }
                    } @else if keeps_notes {
                        p id="notes-line" class="pt-2 text-sm text-muted" data-manga=(manga.id) {
                            "Notes between chapters are always listed for this title. "
                            button type="button" class="underline hover:text-fg" data-notes-keep="" { "Leave them out as set" }
                        }
                    }
                    ul id="chapters" class="pt-2" data-device-filter=[view.state(chapters::Flag::Device).map(|keep| if keep { "only" } else { "out" })] {
                        @for index in view.order(chapters).into_iter().filter(|i| choice.is_group_shown(&chapters[*i])) {
                            @let chapter = &chapters[index];
                            @if view.newest_first { @if let Some(gap) = gap_after(index) { (gap_row(manga, gap)) } }
                            (chapter_row(chapter, index, has_groups, !view.admits(chapter), next.is_some_and(|n| n.id == chapter.id), choice.is_note(chapter)))
                            @if !view.newest_first { @if let Some(gap) = gap_after(index) { (gap_row(manga, gap)) } }
                        }
                    }
                    p id="chapters-none" class=(EMPTY) hidden[shown > 0 || chapters.is_empty()] {
                        @if view.state(chapters::Flag::Unread) == Some(true) && unread == 0 { "You have read every chapter." } @else { "No chapters match these filters." }
                    }
                }
            }
        }
        (chapter_menu())
        @if has_groups { (groups_dialog(manga.id, &all_groups, &choice)) }
        (dialog("note-edit", "Note", html! {
            form id="note-form" data-manga=(manga.id) {
                label class="sr-only" for="note-field" { "Note" }
                textarea id="note-field" name="note" rows="5" maxlength=(NOTE_MOST) autocomplete="off" class={ (FIELD) " w-full" }
                    placeholder="Such as: stopped at the tournament" { (note.unwrap_or_default()) }
                p class="mt-1 text-xs text-muted" { "Kept in Suwayomi, so every device shows it. The library search looks in notes too." }
                div class="mt-4 flex justify-end gap-2" {
                    button type="button" class=(BUTTON) data-close { "Cancel" }
                    button class=(PRIMARY) { (icon!("check2")) "Save" }
                }
            }
        }))
        (dialog("cover-view", &manga.title, html! {
            img id="cover-full" data-src={ "/cover/" (manga.id) "/full" } alt={ "Cover of " (manga.title) } class="mx-auto max-h-[75dvh] w-auto rounded";
            div class="mt-4 flex justify-end gap-2" {
                a class=(BUTTON) href={ "/cover/" (manga.id) "/full" } download={ (manga.title) " cover" } { (icon!("download")) "Save" }
                button class=(PRIMARY) data-close { (icon!("check2")) "Done" }
            }
        }))
        // Choosing several chapters: web/title.js shows this bar and does the work.
        div id="selection" hidden role="toolbar" aria-label="Selected chapters" {
            span id="selection-count" class="px-2 text-sm font-semibold tabular-nums" aria-live="polite" {}
            button class=(BUTTON) data-select="all" title="Select every chapter shown" { (act(icon!("check2-circle"), "All shown")) }
            button class=(BUTTON) data-select="read" data-needs title="Mark read" { (act(icon!("check2"), "Read")) }
            button class=(BUTTON) data-select="unread" data-needs title="Mark unread" { (act(icon!("arrow-counterclockwise"), "Unread")) }
            button class=(BUTTON) data-select="bookmark" data-needs title="Bookmark" { (act(icon!("bookmark"), "Bookmark")) }
            button class=(BUTTON) data-select="unbookmark" data-needs title="Remove bookmarks" { (act(icon!("bookmark-fill"), "Unbookmark")) }
            button class=(BUTTON) data-select="download" data-needs title="Download to the server" { (act(icon!("cloud-download"), "Download")) }
            button class=(BUTTON) data-select="keep" data-needs title="Keep on this device" { (act(icon!("phone"), "Keep here")) }
            button class=(BUTTON) data-select="delete" data-needs title="Delete from the server" { (act(icon!("trash3"), "Delete")) }
            button class={ (PRIMARY) " ml-auto" } data-select="done" { (icon!("check2")) "Done" }
        }
    })
}

/// Order, filters and jumps for the chapter list of a title.
pub fn chapter_controls(manga: i64, view: &ChapterView, has_place: bool) -> Html {
    let address = |query: String| format!("/m/{manga}{query}");
    html! {
        div class="phone-fold flex flex-wrap items-center gap-2 py-2" {
            select class=(MENU) data-go aria-label="Order" autocomplete="off" {
                option value=(address(view.with(|v| v.newest_first = true))) selected[view.newest_first] { "Newest first" }
                option value=(address(view.with(|v| v.newest_first = false))) selected[!view.newest_first] { "Oldest first" }
            }
            select class=(MENU) data-go aria-label="Order by" autocomplete="off" {
                @for (by, _, label) in chapters::BY { option value=(address(view.with(|v| v.by = by))) selected[view.by == by] { "By " (label.to_lowercase()) } }
            }
            nav class="flex flex-wrap gap-2" aria-label="Filter chapters" {
                @for (flag, _, label) in chapters::FLAGS {
                    @let state = view.state(flag);
                    a class={ (TOGGLE) @if state == Some(false) { " line-through" } } href=(address(view.cycled(flag))) data-replace
                        aria-current=[state.map(|_| "true")] title=(match state { None => "Show only these", Some(true) => "Leave these out", Some(false) => "Show all" }) {
                        @match state {
                            Some(true) => { (icon!("check2")) }
                            Some(false) => { (icon!("x-lg")) }
                            None => { (match flag { chapters::Flag::Unread => icon!("circle"), chapters::Flag::Bookmarked => icon!("bookmark"), chapters::Flag::Downloaded => icon!("download"), chapters::Flag::Device => icon!("phone") }) }
                        }
                        (label)
                    }
                }
            }
            div class="flex flex-wrap items-center gap-2 md:ml-auto" {
                button id="chapters-select" class=(BUTTON) title="Choose several chapters to change at once" { (act(icon!("check2-circle"), "Select")) }
                @if has_place { button class=(BUTTON) data-jump="stopped" title="Scroll to the chapter to read next" { (act(icon!("play-fill"), "Where I stopped")) } }
                form class="flex items-center gap-1" data-jump="number" {
                    input name="n" type="number" step="any" min="0" placeholder="Ch." aria-label="Go to chapter number" autocomplete="off" class={ (FIELD) " w-20" };
                    button class=(BUTTON) aria-label="Go to chapter" title="Go to chapter" { (icon!("arrow-right")) }
                }
            }
        }
    }
}

pub fn chapter_row(chapter: &Chapter, order: usize, has_groups: bool, is_hidden: bool, is_next: bool, is_note: bool) -> Html {
    let uploaded = jiff::Timestamp::from_millisecond(chapters::upload(chapter)).ok().filter(|_| chapters::upload(chapter) > 0)
        .map(|t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%-d %b %Y").to_string());
    html! {
        li class="chapter flex items-center" data-id=(chapter.id) data-name=(chapter.name) data-order=(order) data-number=(chapter.chapter_number)
            data-read[chapter.is_read] data-saved[chapter.is_downloaded] data-marked[chapter.is_bookmarked] data-next[is_next] data-note[is_note] hidden[is_hidden] {
            a href={ "/r/" (chapter.id) } class="min-w-0 flex-1 px-2 py-3" {
                span class="name block truncate font-medium" { (chapter.name) }
                span class="block truncate text-xs text-muted" {
                    @if !chapter.is_read && chapter.last_page_read > 0 {
                        span class="text-highlight" { "Stopped at page " (chapter.last_page_read + 1) }
                    } @else if let Some(group) = chapter.scanlator.as_deref().filter(|g| has_groups && !g.is_empty()) {
                        (group)
                    }
                    @if let Some(date) = &uploaded {
                        @if (!chapter.is_read && chapter.last_page_read > 0) || chapter.scanlator.as_deref().is_some_and(|g| has_groups && !g.is_empty()) { " · " }
                        (date)
                    }
                }
            }
            span class="flex items-center gap-2 px-2 text-muted" {
                span class="if-marked text-highlight" role="img" aria-label="Bookmarked" title="Bookmarked" { (icon!("bookmark-fill")) }
                span class="if-device" role="img" aria-label="On this device" title="On this device" { (icon!("phone-fill")) }
                span class="if-saved" role="img" aria-label="On the server" title="On the server" { (icon!("hdd")) }
            }
            button class=(BUTTON) data-toggle="read" aria-label={ "Read: " (chapter.name) } aria-pressed=(chapter.is_read) title="Read or unread" { (icon!("check2")) }
            button class=(BUTTON) data-menu aria-label={ "More for " (chapter.name) } title="More" { (icon!("three-dots")) }
        }
    }
}

/// Where chapters are missing between two in the list.
fn gap_row(manga: &Manga, gap: &groups::Gap) -> Html {
    html! {
        li class="gap-row flex flex-wrap items-center gap-x-3 px-2 py-2 text-sm text-muted" role="note" {
            span class="flex items-center gap-2" { (icon!("exclamation-triangle")) (gap.text()) }
            @if manga.in_library { a class="underline hover:text-fg" href={ "/m/" (manga.id) "/move" } { "Look in other sources" } }
        }
    }
}

/// Order the groups of a title, and hide some. Kept in Suwayomi, for every device.
fn groups_dialog(manga: i64, all: &[&str], choice: &Groups) -> Html {
    // The chosen order first, then the others as the source lists them.
    let mut ordered: Vec<&str> = choice.order.iter().map(String::as_str).filter(|g| all.contains(g)).collect();
    let others: Vec<&str> = all.iter().copied().filter(|g| !ordered.contains(g)).collect();
    ordered.extend(others);
    dialog("groups-edit", "Groups", html! {
        p class="text-sm text-muted" { "When a chapter comes from several groups, reading goes on with the group read last. If it has no copy, the first group in this list is chosen. Hidden groups are left out of the list, reading and counts." }
        ol id="group-order" class="mt-4" data-manga=(manga) {
            @for name in &ordered {
                @let label = if name.is_empty() { "No group named" } else { name };
                li class="flex items-center gap-1 border-b border-line" data-group=(name) {
                    label class="flex min-h-11 min-w-0 flex-1 cursor-pointer items-center gap-3 text-sm" {
                        input type="checkbox" class="size-5 accent-brand" autocomplete="off" checked[!choice.hidden.iter().any(|h| h == name)];
                        span class="truncate" { (label) }
                    }
                    button type="button" class=(BUTTON) data-step="-1" aria-label={ "Move " (label) " up" } { (icon!("arrow-up")) }
                    button type="button" class=(BUTTON) data-step="1" aria-label={ "Move " (label) " down" } { (icon!("arrow-down")) }
                }
            }
        }
        div class="mt-6 flex items-center justify-between" {
            button type="button" class={ (BUTTON) " -ml-3" } id="groups-reset" { "Reset" }
            button type="button" class=(PRIMARY) id="groups-save" { "Save" }
        }
    })
}

/// One menu for all rows; web/app.js points it at the row that opened it.
pub fn chapter_menu() -> Html {
    let item = "side-link w-full";
    dialog("chapter-menu", "Chapter", html! {
        div id="chapter-actions" class="-mx-2" {
            button class={ (item) " unless-marked" } data-act="bookmark" { (icon!("bookmark")) "Bookmark" }
            button class={ (item) " if-marked" } data-act="unbookmark" { (icon!("bookmark-fill")) "Remove bookmark" }
            button class={ (item) " unless-device" } data-act="keep" { (icon!("phone")) "Keep on this device" }
            button class={ (item) " unless-device" } data-act="keep-5" { (icon!("phone")) "Keep this and the next 4 on this device" }
            button class={ (item) " if-device" } data-act="drop" { (icon!("phone-fill")) "Remove from this device" }
            button class={ (item) " unless-saved" } data-act="download" { (icon!("cloud-download")) "Download to the server" }
            button class={ (item) " if-saved" } data-act="delete" { (icon!("trash3")) "Delete from the server" }
            button class=(item) data-act="read-before" { (icon!("check2")) "Mark all earlier chapters as read" }
            a id="chapter-source" class=(item) target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) "Open on the source's site" }
        }
    })
}
