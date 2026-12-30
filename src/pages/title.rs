//! The page of a title: details, tags, the chapter list, and changes to them.
use crate::app::*;
use crate::chapters::ChapterView;
use crate::groups::{self, Groups};
use crate::library::View;
use crate::locked::Locked;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::{chapters, library, suwayomi, tags};
use axum::{
    Json, Router,
    extract::{Path, RawQuery, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::{collections::HashMap, sync::Arc, time::Duration};

mod about;
mod view;
use about::*;
use view::{TitlePage, title_page};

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

/// Marks a title as a favourite, or takes the mark away (`favourites`).
pub async fn set_favourite(app: &App, id: i64, on: bool) -> Result<(), String> {
    let result = if on {
        app.api.set_manga_meta(id, crate::favourites::META, "1").await
    } else {
        app.api.delete_manga_meta(id, crate::favourites::META).await
    };
    app.edit_library(&result, |cards| {
        if let Some(card) = cards.iter_mut().find(|c| c.id == id) {
            card.set_meta(crate::favourites::META, on.then_some("1"));
        }
    });
    result
}

/// Keeps a note of one's own on a title, or removes it when empty.
pub async fn set_note(State(app): Shared, headers: HeaderMap, Json(body): Json<Note>) -> Response {
    let note = body.note.trim();
    if !is_own_request(&headers) || note.chars().count() > NOTE_MOST {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = if note.is_empty() {
        app.api.delete_manga_meta(body.id, NOTE_META).await
    } else {
        app.api.set_manga_meta(body.id, NOTE_META, note).await
    };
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
    if !is_own_request(&headers)
        || body.groups.order.len() + body.groups.hidden.len() > 200
        || names.clone().any(|n| n.chars().count() > 200)
    {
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

/// Opens a chapter on its source's site; the title's page there when the chapter has none.
pub async fn chapter_at_source(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    if let Some(page) = app.hidden(&settings, app.api.manga_id_of(id).await?).await {
        return Ok(page);
    }
    Ok(match app.api.chapter_url(id).await? {
        Some(url) => Redirect::to(&url).into_response(),
        None => {
            let frame = app.frame(settings).await;
            layout(
                &tr!("title-not-on-web"),
                Place::Manga,
                &frame,
                &View::default(),
                &[],
                html! {
                    main class="max-w-xl px-3 pt-6 sm:px-6" {
                        h1 class="text-xl font-bold" { (tr!("title-no-web-page")) }
                        p class="mt-2 text-muted" { (tr!("title-no-web-address")) }
                        a class={ (BUTTON) " mt-4 -ml-3" } href={ "/r/" (id) } { (icon!("chevron-left")) (tr!("title-back-to-chapter")) }
                    }
                },
            )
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

pub async fn manga(State(app): Shared, settings: Settings, Path(id): Path<i64>, RawQuery(query): RawQuery) -> Result<Response, Failure> {
    app.settle().await;
    if let Some(page) = app.hidden(&settings, id).await {
        return Ok(page);
    }
    let (manga, categories) = tokio::try_join!(app.api.manga(id), app.category_list())?;
    // A title fresh from the results only has a name so far: its source is asked in the
    // background, and the page shows at once and fills in when it answers. Once that was tried,
    // the page shows what there is.
    if !manga.in_library && (!manga.initialized || manga.chapters.nodes.is_empty()) {
        let task = match app.work.about(crate::work::Kind::Refresh, id) {
            Some(task) if task.is_running() => Some(task.id),
            Some(_) => None,
            None => Some(crate::work::Work::start(&app, crate::work::Kind::Refresh, vec![id], manga.title.clone())),
        };
        if let Some(task) = task {
            let source = manga.source.as_ref().map_or_else(String::new, |s| s.display_name.clone());
            let text = tr!("work-wait-details", source = source);
            return Ok(crate::pages::work::waiting_page(&manga.title, Place::Manga, &app.frame(settings).await, task, &text, Some(id))
                .into_response());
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
    let source_tags = source_tag_links(&app, &manga);
    // The page list of the chapter Continue opens, asked of its source now, so the reader need
    // not wait for it when Continue is pressed.
    {
        let list = &manga.chapters.nodes;
        if let Some(chapter) = Groups::for_title(&manga).first_unread(list).map(|i| &list[i]) {
            app.pages.warm_count(chapter.id);
        }
    }
    // Before a title is added: whether it seems to be in the library already.
    let same: Vec<(i64, String, String)> = if manga.in_library {
        Vec::new()
    } else {
        let cards = app.privacy(&settings).await.cards(app.cards().await.unwrap_or_default());
        let anilist = crate::pages::duplicates::anilist_names(&app, &cards).await;
        crate::duplicates::likely(&crate::pages::duplicates::items(&cards, &anilist), id, &manga.title, manga.author.as_deref())
            .into_iter()
            .filter_map(|(other, _)| cards.iter().find(|c| c.id == other))
            .map(|c| {
                (c.id, c.title.clone(), if c.source.is_some() { c.source_name().to_string() } else { tr!("title-source-not-installed") })
            })
            .collect()
    };
    let plan = app.calendar.locked().clone();
    let next =
        plan.as_ref().and_then(|plan| plan.estimates.get(&id).map(|e| crate::pages::calendar::next_line(e, plan.today.unwrap_or(e.next))));
    let has_anilist = app.automation.config().await.anilist;
    // Only what is kept: AniList never holds the page up. Missing or old names are fetched in the background.
    let from_anilist = crate::anilist::linked_id(&manga.meta).filter(|_| has_anilist).and_then(|anilist| {
        app.anilist.want(anilist);
        app.anilist.kept_info(anilist)
    });
    let status = manga.source.as_ref().map(|s| app.source_status.of(&s.id)).unwrap_or_default();
    let has_updates = app.automation.config().await.mangaupdates;
    let privacy = app.privacy(&settings).await;
    let finished = crate::pages::finished::offer(&manga, &categories, &privacy);
    let categories = privacy.categories(categories); // hidden ones are not named
    Ok(title_page(&TitlePage {
        manga: &manga,
        categories: &categories,
        view: &view,
        source_tags: &source_tags,
        source_status: &status,
        expected: next.as_deref(),
        has_discussion: has_anilist,
        has_updates,
        from_anilist: from_anilist.as_ref(),
        same: &same,
        finished: finished.as_deref(),
        frame: &app.frame(settings).await,
    })
    .into_response())
}

/// For each tag of a title, the address that looks for it in the same source, when the source
/// has a matching filter. Best effort: a slow source never holds the page up.
/// How long a source whose filters did not come is left alone before it is asked again.
const FILTERS_AGAIN: Duration = Duration::from_secs(600);

/// Tags that lead to the source's own search. The source's filters are never waited for: some
/// sources fetch them from their site, slowly or not at all. They are asked in the background,
/// and the tags become links on a later visit.
pub fn source_tag_links(app: &Arc<App>, manga: &suwayomi::Manga) -> HashMap<String, String> {
    let Some(source) = manga.source.as_ref().filter(|s| !s.id.is_empty() && !manga.genre.is_empty()) else { return HashMap::new() };
    let known = app.filters.locked().get(&source.id).cloned();
    let Some(filters) = known else {
        let is_due = {
            let mut asked = app.filters_asked.locked();
            let is_due = asked.get(&source.id).is_none_or(|at| at.elapsed() > FILTERS_AGAIN);
            if is_due {
                asked.insert(source.id.clone(), std::time::Instant::now());
            }
            is_due
        };
        if is_due {
            let (app, id) = (app.clone(), source.id.clone());
            tokio::spawn(async move {
                match app.api.filters(&id).await {
                    Ok(list) => {
                        app.filters.locked().insert(id, list);
                    }
                    Err(cause) => eprintln!("filters of source {id}: {cause}"),
                }
            });
        }
        return HashMap::new();
    };
    manga
        .genre
        .iter()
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
    Favourite,
    Unfavourite,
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
        MangaAction::Add => add_to_library(&app, body.id).await,
        MangaAction::Remove => {
            let result = app.api.set_in_library(body.id, false).await;
            app.edit_library(&result, |cards| cards.retain(|c| c.id != body.id));
            result
        }
        MangaAction::Refresh => app.api.refresh(body.id).await,
        MangaAction::Favourite => set_favourite(&app, body.id, true).await,
        MangaAction::Unfavourite => set_favourite(&app, body.id, false).await,
    };
    match body.action {
        MangaAction::Refresh => {
            app.forget();
            app.updates.forget();
        }
        MangaAction::Add | MangaAction::Remove => app.renew_updates(),
        // A favourite changes no chapter, so the updates are kept.
        MangaAction::Favourite | MangaAction::Unfavourite => {}
    }
    outcome(result)
}

async fn add_to_library(app: &App, id: i64) -> Result<(), String> {
    let result = app.api.set_in_library(id, true).await;
    // Only this title is asked for; without an answer the whole library is, on the next page.
    match app.api.manga(id).await {
        Ok(manga) if result.is_ok() => app.edit_library(&result, |cards| {
            cards.retain(|c| c.id != id);
            cards.push(suwayomi::Card::of(&manga));
        }),
        _ => app.library.forget(),
    }
    result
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
