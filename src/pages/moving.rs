//! Moving a title to another source.
use crate::app::*;
use crate::library::encode;
use crate::migrate::Plan;
use crate::pages::browse::{Search, exactness};
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::{migrate, suwayomi};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/m/{id}/move", get(move_search))
        .route("/m/{id}/move/{target}", get(move_confirm))
        .route("/api/move", post(move_manga))
        .route("/move", get(move_many))
        .route("/moves", get(moves_page))
        .route("/moves/list", get(moves_list))
        .route("/api/moves", post(start_moves))
        .route("/api/moves/item", post(change_move))
        .route("/api/moves/all", post(change_moves))
}

pub async fn move_search(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<i64>,
    Query(search): Query<Search>,
) -> Result<Response, Failure> {
    if let Some(page) = app.hidden(&settings, id).await {
        return Ok(page);
    }
    let (manga, mut sources) = tokio::try_join!(app.api.manga(id), app.source_list())?;
    if let Some(current) = &manga.source {
        sources.retain(|source| source.display_name != current.display_name);
    }
    let text = if search.q.trim().is_empty() { manga.title.clone() } else { search.q.trim().into() };
    let cards = app.privacy(&settings).await.cards(app.cards().await.unwrap_or_default());
    let others = if search.loose { Vec::new() } else { crate::pages::browse::names_to_move(&app, &cards, id, &text).await };
    Ok(move_search_page(&manga, &text, search.loose, search.list, &sources, &others, &app.frame(settings).await).into_response())
}

/// Both titles, with the chapters of the new one loaded when `ask`, from its source.
pub async fn move_pair(app: &App, old: i64, new: i64, ask: bool) -> Result<(suwayomi::Manga, suwayomi::Manga), String> {
    if old == new {
        return Err(tr!("moving-to-itself"));
    }
    let (from, mut to) = tokio::try_join!(app.api.manga(old), app.api.manga(new))?;
    if ask && to.chapters.nodes.is_empty() {
        // Without chapters the page explains that this one cannot be used.
        match app.api.refresh(new).await {
            Ok(()) => to = app.api.manga(new).await?,
            Err(cause) => eprintln!("chapters of {new}: {cause}"),
        }
    }
    Ok((from, to))
}

pub async fn move_confirm(
    State(app): Shared,
    settings: Settings,
    Path((old, new)): Path<(i64, i64)>,
    Query(search): Query<Search>,
) -> Result<Response, Failure> {
    // Neither side may be out of sight: the page names both.
    for id in [old, new] {
        if let Some(page) = app.hidden(&settings, id).await {
            return Ok(page);
        }
    }
    // The new title's chapters come from its source: asked in the background, as for a title's page.
    let fresh = app.api.manga(new).await?;
    if fresh.chapters.nodes.is_empty() {
        let task = match app.work.about(crate::work::Kind::Refresh, new) {
            Some(task) if task.is_running() => Some(task.id),
            Some(_) => None,
            None => Some(crate::work::Work::start(&app, crate::work::Kind::Refresh, vec![new], fresh.title.clone())),
        };
        if let Some(task) = task {
            let source = fresh.source.as_ref().map_or_else(String::new, |s| s.display_name.clone());
            let text = tr!("work-wait-chapters", source = source);
            return Ok(crate::pages::work::waiting_page(
                &tr!("moving-title"),
                Place::Manga,
                &app.frame(settings).await,
                task,
                &text,
                Some(new),
            )
            .into_response());
        }
    }
    let (from, to) = move_pair(&app, old, new, false).await?;
    let plan = migrate::plan(&from.chapters.nodes, &to.chapters.nodes);
    Ok(move_confirm_page(&from, &to, &plan, search.list, &app.frame(settings).await).into_response())
}

#[derive(Deserialize)]
pub struct MoveBody {
    from: i64,
    to: i64,
}

pub async fn move_manga(State(app): Shared, settings: Settings, headers: HeaderMap, Json(body): Json<MoveBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let privacy = app.privacy(&settings).await;
    if privacy.hides(body.from) || privacy.hides(body.to) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let result = match move_pair(&app, body.from, body.to, true).await {
        Ok((_, to)) if to.chapters.nodes.is_empty() => Err(tr!("moving-no-chapters-short")),
        Ok((from, to)) => migrate::run(&app.api, &from, &to).await,
        Err(cause) => Err(cause),
    };
    app.forget();
    app.updates.forget();
    outcome(result)
}

/// Choosing the new source for a title. `others`: its other names, looked for in a source where
/// this one finds nothing.
pub fn move_search_page(
    manga: &Manga,
    search: &str,
    is_loose: bool,
    list: bool,
    sources: &[SourceInfo],
    others: &[String],
    frame: &Frame,
) -> Html {
    let path = format!("/m/{}/move", manga.id);
    layout(
        &tr!("moving-title"),
        Place::Manga,
        frame,
        &Default::default(),
        &["browse.js"],
        html! {
            main class="max-w-6xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                div class="flex items-center gap-3" {
                    (back(&format!("/m/{}", manga.id), &tr!("browse-back")))
                    h1 class={ (HEADING) " text-balance" } { (tr!("moving-heading", title = &manga.title)) }
                }
                p class="mt-2 max-w-prose text-sm text-muted" { (tr!("moving-text")) }
                form action=(path) role="search" class="mt-4 flex max-w-2xl gap-2" {
                    input name="q" type="search" required autocomplete="off" aria-label=(tr!("moving-look-for")) value=(search) class={ (FIELD) " flex-1" };
                    button class=(PRIMARY) aria-label=(tr!("browse-search")) { (icon!("search")) }
                }
                (exactness(&format!("{path}?q={}", encode(search)), is_loose))
                @if !others.is_empty() {
                    p id="other-names" class="mt-1 text-sm text-muted" { (tr!("moving-other-names", names = others.join(", "))) }
                }
                p id="search-state" role="status" class="mt-2 flex items-center gap-2 text-sm text-muted" { (spinner()) (tr!("browse-searching", count = sources.len())) }
                div id="search-results" {
                    @for source in sources { section hidden data-part={ "/browse/" (source.id) "/part?q=" (encode(search)) "&move=" (manga.id) @if is_loose { "&loose=1" } @if list { "&list=1" } } {} }
                }
            }
        },
    )
}

/// The last look before a title is moved.
pub fn move_confirm_page(old: &Manga, new: &Manga, plan: &Plan, list: bool, frame: &Frame) -> Html {
    let side = |manga: &Manga, label: &str| {
        html! {
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="group block" {
                    div class="cover max-w-44" { img src={ "/cover/" (manga.id) } alt="" width="320" height="480"; }
                    p class="mt-3 text-sm text-muted" { (label) }
                    p class="font-semibold leading-snug group-hover:text-highlight" { (manga.title) }
                }
                p class="text-sm text-muted" { (manga.source.as_ref().map_or_else(|| tr!("moving-not-installed"), |s| s.display_name.clone())) }
                p class="text-sm text-muted" { (tr!("moving-chapters", count = manga.chapters.nodes.len())) }
                // To read about it before deciding; Back leads here again.
                a class={ (BUTTON) " -ml-3" } href={ "/m/" (manga.id) } { (icon!("book")) (tr!("moving-open")) }
            }
        }
    };
    let was_read = old.chapters.nodes.iter().filter(|c| c.is_read).count();
    layout(
        &tr!("moving-title"),
        Place::Manga,
        frame,
        &Default::default(),
        &["moving.js"],
        html! {
            main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                div class="flex items-center gap-3" {
                    (back(&format!("/m/{}/move", old.id), &tr!("browse-back")))
                    h1 class=(HEADING) { (tr!("moving-confirm")) }
                }
                div class="mt-5 flex gap-6" { (side(old, &tr!("moving-from"))) (side(new, &tr!("moving-to"))) }
                ul class="mt-6 space-y-2 text-sm" {
                    li { (tr!("moving-plan-read", count = plan.read.len(), read = was_read)) }
                    @if !plan.started.is_empty() { li { (tr!("moving-plan-started", count = plan.started.len())) } }
                    @if !plan.bookmarked.is_empty() { li { (tr!("moving-plan-bookmarks", count = plan.bookmarked.len())) } }
                    li { (tr!("moving-plan-leaves")) }
                }
                @if new.chapters.nodes.is_empty() { p class="mt-6 text-sm text-highlight" { (tr!("moving-no-chapters")) } }
                div class="mt-6 flex flex-wrap items-center gap-2" {
                    @if new.chapters.nodes.is_empty() {} @else if list {
                        button class=(PRIMARY) data-list-choose=(new.id) data-old=(old.id) { (icon!("check2")) (tr!("moving-use-in-list")) }
                    } @else {
                        button class=(PRIMARY) data-move-from=(old.id) data-move-to=(new.id) { (icon!("shuffle")) (tr!("moving-move")) }
                    }
                    a id="move-cancel" class={ (BUTTON) " border border-line" } href=(if list { "/moves".to_string() } else { format!("/m/{}", old.id) }) { (icon!("x-lg")) (tr!("common-cancel")) }
                }
            }
        },
    )
}

/* ---- many titles at once ---- */

#[derive(Deserialize)]
pub struct Which {
    /// Comma separated title ids.
    #[serde(default)]
    titles: String,
    /// Every title in the library from this source.
    #[serde(default)]
    source: String,
    /// Every title in the library whose source comes from this extension.
    #[serde(default)]
    extension: String,
}

/// Choosing the sources to look in, for the titles given.
pub async fn move_many(State(app): Shared, settings: Settings, Query(which): Query<Which>) -> Result<Response, Failure> {
    if app.moves.job().await.is_some_and(|j| j.is_busy()) {
        return Ok(Redirect::to("/moves").into_response());
    }
    let cards = app.privacy(&settings).await.cards(app.cards().await?);
    let ids: Vec<i64> = which.titles.split(',').filter_map(|t| t.trim().parse().ok()).collect();
    let chosen: Vec<&Card> = cards
        .iter()
        .filter(|c| {
            ids.contains(&c.id)
                || (!which.source.is_empty() && c.source.as_ref().is_some_and(|s| s.id == which.source))
                || (!which.extension.is_empty() && crate::extensions::pkg_of(c) == Some(which.extension.as_str()))
        })
        .collect();
    let own: Vec<&str> = chosen.iter().filter_map(|c| c.source.as_ref().map(|s| s.display_name.as_str())).collect();
    let sources: Vec<SourceInfo> = app.source_list().await?.into_iter().filter(|s| !own.contains(&s.display_name.as_str())).collect();
    Ok(move_many_page(&chosen, &sources, &app.frame(settings).await).into_response())
}

pub fn move_many_page(titles: &[&Card], sources: &[SourceInfo], frame: &Frame) -> Html {
    layout(
        &tr!("moving-many-title"),
        Place::Manga,
        frame,
        &Default::default(),
        &["moving.js"],
        html! {
            main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                h1 class=(HEADING) { (tr!("moving-many-heading", count = titles.len())) }
                @if titles.is_empty() {
                    p class=(EMPTY) { (tr!("moving-many-none")) }
                } @else {
                    p class="mt-2 text-sm text-muted" {
                        @let first = titles.iter().take(5).map(|c| c.title.as_str()).collect::<Vec<_>>().join(", ");
                        @if titles.len() > 5 { (tr!("moving-titles-and-more", titles = first, count = titles.len() - 5)) } @else { (first) }
                    }
                    form id="move-start" data-titles=(titles.iter().map(|c| c.id.to_string()).collect::<Vec<_>>().join(",")) {
                        h2 class="mt-6 font-semibold" { (tr!("moving-sources-order")) }
                        p class="text-sm text-muted" { (tr!("moving-sources-order-text")) }
                        ol id="move-sources" class="mt-3" {
                            @for (i, source) in sources.iter().enumerate() {
                                li class="flex items-center gap-1 border-b border-line" data-source=(source.id) {
                                    label class="flex min-h-11 flex-1 cursor-pointer items-center gap-3 text-sm" {
                                        input type="checkbox" class="size-5 accent-brand" checked[i < 5] autocomplete="off";
                                        (source.display_name)
                                    }
                                    button type="button" class=(BUTTON) data-step="-1" aria-label=(tr!("moving-source-up", source = &source.display_name)) { (icon!("arrow-up")) }
                                    button type="button" class=(BUTTON) data-step="1" aria-label=(tr!("moving-source-down", source = &source.display_name)) { (icon!("arrow-down")) }
                                }
                            }
                        }
                        button class={ (PRIMARY) " mt-6" } { (icon!("search")) (tr!("moving-look")) }
                    }
                }
            }
        },
    )
}

#[derive(Deserialize)]
pub struct StartMoves {
    titles: Vec<i64>,
    sources: Vec<String>,
}

pub async fn start_moves(State(app): Shared, headers: HeaderMap, Json(body): Json<StartMoves>) -> Response {
    if !is_own_request(&headers) || body.titles.is_empty() || body.sources.is_empty() || body.titles.len() > 2000 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if app.moves.job().await.is_some_and(|j| j.is_busy()) {
        return StatusCode::CONFLICT.into_response();
    }
    let mut items = Vec::new();
    for id in &body.titles {
        match app.api.manga(*id).await {
            Ok(manga) => items.push(crate::moves::item(&manga)),
            Err(cause) => return outcome(Err(cause)),
        }
    }
    app.moves.edit(|job| *job = Some(crate::moves::Job { sources: body.sources, items })).await;
    crate::moves::Moves::wake(app.clone());
    StatusCode::NO_CONTENT.into_response()
}

pub async fn moves_page(State(app): Shared, settings: Settings) -> Response {
    let job = visible_job(&app, &settings).await;
    layout(
        &tr!("moving-list-title"),
        Place::Manga,
        &app.frame(settings).await,
        &Default::default(),
        &["moving.js"],
        html! {
            main class="max-w-4xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                h1 class=(HEADING) { (tr!("moving-list-title")) }
                div id="moves" data-poll="/moves/list" aria-live="polite" { (moves_html(job.as_ref())) }
            }
        },
    )
    .into_response()
}

pub async fn moves_list(State(app): Shared, settings: Settings) -> Html {
    moves_html(visible_job(&app, &settings).await.as_ref())
}

/// The job of moving many titles, without titles out of sight.
async fn visible_job(app: &App, settings: &Settings) -> Option<crate::moves::Job> {
    let mut job = app.moves.job().await?;
    let privacy = app.privacy(settings).await;
    job.items.retain(|item| !privacy.hides(item.old));
    Some(job)
}

fn moves_html(job: Option<&crate::moves::Job>) -> Html {
    use crate::moves::State as S;
    let Some(job) = job else { return html! { p class=(EMPTY) { (tr!("moving-list-empty")) } } };
    let count = |f: &dyn Fn(&S) -> bool| job.items.iter().filter(|i| f(&i.state)).count();
    let looking = count(&|s| matches!(s, S::Waiting | S::Looking));
    let sure = job.items.iter().filter(|i| i.is_sure()).count();
    let moved = count(&|s| *s == S::Moved);
    html! {
        div data-busy[job.is_busy()] class="mt-2 flex flex-wrap items-center gap-3 text-sm text-muted" {
            p class="min-w-0 flex-1" {
                (tr!("moving-list-count", count = job.items.len())) " "
                @if looking > 0 { (tr!("moving-list-looking", count = looking)) " " }
                (tr!("moving-list-summary", moved = moved, check = count(&|s| *s == S::Found), missing = count(&|s| matches!(s, S::NotFound(_))),
                    failed = count(&|s| matches!(s, S::Failed(_))), skipped = count(&|s| *s == S::Skipped)))
            }
            @if sure > 0 { button class=(PRIMARY) data-moves-all="accept_sure" { (icon!("check2-all")) (tr!("moving-accept-sure", count = sure)) } }
            @if job.items.iter().any(|i| i.is_pending()) { button class={ (BUTTON) " border border-line" } data-moves-all="stop" { (icon!("x-lg")) (tr!("moving-stop")) } }
            @if !job.is_busy() { button class=(BUTTON) data-moves-all="clear" { (icon!("x-lg")) (tr!("moving-clear")) } }
        }
        ul class="mt-4" {
            @for item in &job.items {
                li class="border-b border-line py-3" data-old=(item.old) {
                    div class="flex flex-wrap items-start gap-x-6 gap-y-2" {
                        div class="min-w-0 flex-1 basis-56" {
                            a class="font-semibold hover:text-highlight" href={ "/m/" (item.old) } { (item.title) }
                            p class="text-sm text-muted" { (tr!("moving-item", source = &item.source, chapters = item.chapters, read = item.read)) }
                        }
                        div class="min-w-0 flex-1 basis-56 text-sm" {
                            @match (&item.state, item.candidates.first()) {
                                (S::Waiting | S::Looking, _) => { p class="text-muted" { (tr!("moving-looking")) } },
                                (S::NotFound(why), _) => { p class="text-highlight" { (why) } },
                                (S::Failed(why), _) => { p class="text-highlight" { (tr!("moving-did-not-move", why = why)) } },
                                (S::Skipped, _) => { p class="text-muted" { (tr!("moving-skipped")) } },
                                (state, Some(c)) => {
                                    p class="flex items-center gap-1" { span class="text-muted" { (icon!("arrow-return-right")) } a class="font-semibold hover:text-highlight" href={ "/m/" (c.id) } { (c.title) } }
                                    p class="text-muted" {
                                        @match &c.author {
                                            Some(author) => { (tr!("moving-candidate-author", source = &c.source, chapters = c.chapters, author = author)) },
                                            None => { (tr!("moving-candidate", source = &c.source, chapters = c.chapters)) },
                                        }
                                        @if !c.exact { span class="text-highlight" { ". " (tr!("moving-similar")) } }
                                        @if c.missing > 0 { span class="text-highlight" { ". " (tr!("moving-missing", count = c.missing)) } }
                                        @if item.candidates.len() > 1 { ". " (tr!("moving-other-matches", count = item.candidates.len() - 1)) }
                                    }
                                    @match state { S::Accepted | S::Moving => { p class="text-highlight" { (tr!("moving-moving")) } }, S::Moved => { p class="text-highlight" { (tr!("moving-moved")) } }, _ => {} }
                                },
                                (_, None) => { p class="text-muted" { (tr!("moving-no-match")) } },
                            }
                        }
                    }
                    @if item.can_be_skipped() {
                        div class="mt-1 flex flex-wrap gap-1" {
                            @if item.state == S::Found { button class={ (BUTTON) " border border-brand" } data-move-item="accept" { (icon!("check2")) (tr!("moving-accept")) } }
                            @if let (S::Found, Some(c)) = (&item.state, item.candidates.first()) { a class=(BUTTON) href={ "/m/" (c.id) } { (icon!("book")) (tr!("moving-open")) } }
                            @if matches!(item.state, S::Found | S::NotFound(_) | S::Failed(_)) {
                                a class=(BUTTON) href={ "/m/" (item.old) "/move?list=1" } { (icon!("search")) @if item.state == S::Found { (tr!("moving-choose-another")) } @else { (tr!("moving-by-hand")) } }
                            }
                            button class=(BUTTON) data-move-item="skip" { (icon!("skip-forward")) (tr!("moving-skip")) }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Deserialize)]
pub struct MoveItem {
    old: i64,
    /// accept, skip, or choose (with `new`).
    action: String,
    new: Option<i64>,
}

pub async fn change_move(State(app): Shared, headers: HeaderMap, Json(body): Json<MoveItem>) -> Response {
    use crate::moves::{Candidate, State as S};
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    // A title picked by hand: looked at like the found ones, then accepted.
    let chosen = match (body.action.as_str(), body.new) {
        ("choose", Some(new)) => match tokio::try_join!(app.api.manga(body.old), app.api.manga(new)) {
            Ok((old, new)) => Some(Candidate {
                id: new.id,
                title: new.title.clone(),
                source: new.source.as_ref().map_or(String::new(), |s| s.display_name.clone()),
                author: new.author.clone(),
                chapters: new.chapters.nodes.len(),
                exact: crate::search::key(&new.title) == crate::search::key(&old.title),
                missing: crate::moves::missing(&old.chapters.nodes, &new.chapters.nodes),
            }),
            Err(cause) => return outcome(Err(cause)),
        },
        _ => None,
    };
    let changed = app
        .moves
        .edit(|job| {
            let Some(item) = job.as_mut().and_then(|j| j.items.iter_mut().find(|i| i.old == body.old)) else { return false };
            match body.action.as_str() {
                "accept" if item.state == S::Found => item.state = S::Accepted,
                "skip" if item.can_be_skipped() => item.state = S::Skipped,
                "choose" => {
                    let Some(chosen) = chosen else { return false };
                    item.candidates.retain(|c| c.id != chosen.id);
                    item.candidates.insert(0, chosen);
                    item.state = S::Accepted;
                }
                _ => return false,
            }
            true
        })
        .await;
    if !changed {
        return StatusCode::BAD_REQUEST.into_response();
    }
    crate::moves::Moves::wake(app.clone());
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
pub struct MovesAll {
    /// accept_sure: every exact match that keeps every chapter; stop: leave out what is still to be
    /// looked for or moved; clear: forget a finished list.
    op: String,
}

pub async fn change_moves(State(app): Shared, headers: HeaderMap, Json(body): Json<MovesAll>) -> Response {
    use crate::moves::State as S;
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    app.moves
        .edit(|job| match body.op.as_str() {
            "accept_sure" => {
                for item in job.iter_mut().flat_map(|j| j.items.iter_mut()).filter(|i| i.is_sure()) {
                    item.state = S::Accepted;
                }
            }
            "stop" => {
                for item in job.iter_mut().flat_map(|j| j.items.iter_mut()).filter(|i| i.is_pending()) {
                    item.state = S::Skipped;
                }
            }
            "clear" if !job.as_ref().is_some_and(|j| j.is_busy()) => *job = None,
            _ => {}
        })
        .await;
    crate::moves::Moves::wake(app.clone());
    StatusCode::NO_CONTENT.into_response()
}
