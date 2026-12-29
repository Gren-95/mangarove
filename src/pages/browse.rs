//! Browsing and searching sources, their filters, and source updates.
use crate::app::*;
use crate::browse::{Listed, Request, Shown};
use crate::extensions::{Extension, titles_of};
use crate::filter_ui::{self, Switch};
use crate::library::encode;
use crate::searches::{self, Saved};
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::{browse, extensions, filters, library};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::{collections::HashMap, sync::Arc, time::Duration};

/// Saved searches for a page. Never holds it up: on trouble there are none.
async fn saved_searches(app: &App) -> Vec<Saved> {
    tokio::time::timeout(Duration::from_millis(1500), searches::list_kept(&app.api)).await.ok().and_then(Result::ok).unwrap_or_default()
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum SearchChange {
    /// `query`: the address's query, with the search and the filters.
    Save {
        source: String,
        name: String,
        query: String,
    },
    Remove {
        id: u64,
    },
}

pub async fn change_searches(State(app): Shared, headers: HeaderMap, Json(body): Json<SearchChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match body {
        SearchChange::Save { source, name, query } => {
            let parameters: HashMap<String, String> =
                form_urlencoded::parse(query.trim_start_matches('?').as_bytes()).into_owned().collect();
            let chosen = filters::from_query(&parameters);
            let named = match chosen.is_empty() {
                true => Ok(vec![]),
                false => app.filters_of(&source).await.map(|list| filters::named(&list, &chosen)),
            };
            match named {
                Ok(named) => {
                    let search = Saved {
                        id: 0,
                        name,
                        source,
                        q: parameters.get("q").map(|q| q.trim().to_string()).unwrap_or_default(),
                        filters: named,
                    };
                    searches::edit(&app.api, |all| searches::add(all, search)).await.map(drop)
                }
                Err(cause) => Err(cause),
            }
        }
        SearchChange::Remove { id } => {
            searches::edit(&app.api, |all| {
                all.retain(|s| s.id != id);
                Ok(())
            })
            .await
        }
    };
    outcome(result)
}

/// Opens a saved search, with its filters found again in the source's list as it is now.
pub async fn open_search(State(app): Shared, Path(id): Path<u64>) -> Result<axum::response::Redirect, Failure> {
    let all = searches::list(&app.api).await?;
    let Some(search) = all.into_iter().find(|s| s.id == id) else { return Ok(axum::response::Redirect::to("/browse")) };
    let (chosen, lost) = match search.filters.is_empty() {
        true => Default::default(),
        false => filters::find_again(&app.filters_of(&search.source).await?, &search.filters),
    };
    let mut query = form_urlencoded::Serializer::new(String::new());
    if !search.q.is_empty() {
        query.append_pair("q", &search.q);
    }
    for (name, value) in &chosen {
        query.append_pair(name, value);
    }
    if !lost.is_empty() {
        query.append_pair("lost", &lost.join(", "));
    }
    let query = query.finish();
    Ok(axum::response::Redirect::to(&format!("/browse/{}{}{query}", encode(&search.source), if query.is_empty() { "" } else { "?" })))
}

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/browse", get(browse_home))
        .route("/browse/extensions", get(extension_panel))
        .route("/api/extensions", post(change_extensions))
        .route("/browse/latest", get(latest))
        .route("/browse/{source}", get(browse_source))
        .route("/browse/{source}/latest", get(latest_part))
        .route("/browse/{source}/part", get(browse_part))
        .route("/browse/{source}/results", get(browse_results))
        .route("/api/browse/hide", post(hide_title))
        .route("/api/browse/hide-source", post(hide_source))
        .route("/browse/{source}/filters", get(browse_filters))
        .route("/source-icon/{source}", get(source_icon))
        .route("/api/sources/check", post(check_sources))
        .route("/api/sources/status", get(sources_status))
        .route("/api/searches", post(change_searches))
        .route("/search/{id}", get(open_search))
}

#[derive(Deserialize)]
pub struct Search {
    #[serde(default)]
    pub q: String,
    /// Browse: leave out sources that do not answer.
    #[serde(default, deserialize_with = "library::flag")]
    pub answering: bool,
    /// Moving: the choice is for the list of titles being moved, not a move right away.
    #[serde(default, deserialize_with = "library::flag")]
    pub list: bool,
    /// Show everything the source returned, not only exact matches.
    #[serde(default, deserialize_with = "library::flag")]
    pub loose: bool,
}

/// Sources with a row of their latest titles on Browse itself.
const LATEST_ON_BROWSE: usize = 3;

pub async fn browse_home(State(app): Shared, settings: Settings, Query(search): Query<Search>) -> Result<Response, Failure> {
    let (sources, panel, saved) = tokio::join!(app.source_list(), extension_panel_html(&app), saved_searches(&app));
    let sources = sources?;
    // A taste of what is new: a few sources, never those only for adults or left out by hand.
    let mut fresh = Vec::new();
    if search.q.trim().is_empty() {
        fresh.extend(
            sources
                .iter()
                .filter(|s| {
                    s.supports_latest
                        && !s.is_mature()
                        && !is_left_out(&app, s)
                        && app.source_status.of(&s.id).health != crate::status::Health::Failing
                })
                .take(LATEST_ON_BROWSE)
                .cloned(),
        );
    }
    let latest = latest_rows(&app, &settings, &fresh).await?;
    Ok(browse_page(&app, &sources, &latest, &search, panel, &saved, &app.frame(settings).await).into_response())
}

/// The latest titles of every source that lists them, a row for each. A row is asked of its source
/// when it is scrolled to (web/browse.js), so a visit does not ask every source; what was asked just
/// now is there at once. Sources that do not answer are left out until they do.
pub async fn latest(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let mut sources = app.source_list().await?;
    sources.retain(|s| s.supports_latest && app.source_status.of(&s.id).health != crate::status::Health::Failing);
    let rows = latest_rows(&app, &settings, &sources).await?;
    Ok(latest_page(&app, &rows, &app.frame(settings).await).into_response())
}

/// A row of the latest for each of these sources, filled in when what it lists is known already.
async fn latest_rows<'a>(
    app: &App,
    settings: &Settings,
    sources: &'a [SourceInfo],
) -> Result<Vec<(&'a SourceInfo, Option<Html>)>, Failure> {
    let cards = app.privacy(settings).await.cards(app.cards().await?);
    let known = known_names(app, &cards).await;
    Ok(sources
        .iter()
        .map(|source| {
            // Not there at once when it may be left out on this device, so its covers never flash by.
            let listing = app.results.peek_fresh(&Request::latest(&source.id)).filter(|_| !source.is_mature() && !is_left_out(app, source));
            (source, listing.map(|l| latest_row(app, source, Ok(&browse::show(&l.mangas, None, &[], &cards, &known)))))
        })
        .collect())
}

/// One source's row of the latest titles.
pub async fn latest_part(State(app): Shared, settings: Settings, Path(id): Path<String>) -> Result<Response, Failure> {
    let source = app.source(&id).await?;
    let listing = app.results.get(&app.api, Request::latest(&id)).await;
    if let Err(cause) = &listing {
        eprintln!("source {}: {cause}", source.display_name);
    }
    let cards = app.privacy(&settings).await.cards(app.cards().await?);
    let known = known_names(&app, &cards).await;
    let shown = listing.as_ref().map(|l| browse::show(&l.mangas, None, &[], &cards, &known));
    Ok(latest_row(&app, &source, shown.as_ref().map_err(|cause| cause.as_str())).into_response())
}

/// Left out of Latest titles by hand.
fn is_left_out(app: &App, source: &SourceInfo) -> bool {
    source.id.parse().is_ok_and(|id| app.hidden_sources.has(id))
}

fn latest_heading(app: &App, source: &SourceInfo) -> Html {
    html! {
        div class="mt-6 flex items-center border-b border-line pb-1" {
        h2 class="min-w-0 flex-1" {
            a href={ "/browse/" (source.id) "?listed=latest" } class="flex min-h-11 items-center gap-3 font-bold hover:text-highlight" {
                (source_icon_img(source)) span class="truncate" { (source.display_name) }
                span class="text-muted *:size-4" { (icon!("chevron-right")) }
                (source_dot(&app.source_status.of(&source.id)))
            }
        }
        // Leaving a source out is for the page of all of them.
        button type="button" class={ (BUTTON) " text-muted in-[#latest]:hidden" } data-hide-source=(source.id) data-title=(source.display_name) aria-pressed=(is_left_out(app, source))
            aria-label=(tr!("browse-hide-source", source = &source.display_name)) title=(tr!("browse-hide-source", source = &source.display_name)) { (icon!("eye-slash")) }
        }
    }
}

fn latest_row(app: &App, source: &SourceInfo, shown: Result<&Shown, &str>) -> Html {
    html! {
        (latest_heading(app, source))
        @match shown {
            Ok(shown) if shown.titles.is_empty() => p class="py-4 text-sm text-muted" { (tr!("browse-nothing-here")) },
            Ok(shown) => ul class="row-covers" { @for (title, is_owned) in &shown.titles { (found(title, *is_owned, shown, None, &app.hidden)) } },
            Err(cause) => p class="py-4 text-sm text-muted" { (crate::failure::said(cause)) },
        }
    }
}

fn latest_sections(app: &App, rows: &[(&SourceInfo, Option<Html>)]) -> Html {
    html! {
        @for (source, row) in rows {
            section data-mature[source.is_mature()] data-hidden[is_left_out(app, source)] data-latest=[row.is_none().then(|| format!("/browse/{}/latest", source.id))] {
                @match row {
                    Some(row) => { (row) }
                    // As tall as the row that comes, so nothing moves.
                    None => { (latest_heading(app, source)) p class="min-h-60 py-4 text-sm text-muted sm:min-h-72 2xl:min-h-96" { (spinner()) " " (tr!("browse-asking", source = &source.display_name)) } }
                }
            }
        }
    }
}

fn latest_page(app: &App, rows: &[(&SourceInfo, Option<Html>)], frame: &Frame) -> Html {
    layout(
        &tr!("browse-latest-titles"),
        Place::Browse,
        frame,
        &Default::default(),
        &["browse.js"],
        html! {
            main class="px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                div class="flex items-center gap-3 pb-3" {
                    (back("/browse", &tr!("browse-back")))
                    h1 class=(HEADING) { (tr!("browse-latest-titles")) }
                }
                @if rows.is_empty() { (empty(icon!("stars"), &tr!("browse-latest-none"), None)) } @else {
                    // Sources only for adults can be left out; others one by one, on their row.
                    (result_filters(rows.iter().any(|(s, _)| s.is_mature()), None))
                }
                (latest_sections(app, rows))
            }
        },
    )
}

pub struct ExtensionPanel {
    html: Html,
    /// How many updates wait, and how many extensions no longer get any.
    updates: usize,
    obsolete: usize,
}

/// Source updates and extensions that no longer get any. Never holds Browse up: on trouble it is left out.
pub async fn extension_panel_html(app: &App) -> Option<ExtensionPanel> {
    let (installed, cards) = tokio::try_join!(app.api.extensions(), app.cards()).ok()?;
    let html =
        extension_list(&installed, &cards, &app.source_updates.states(), app.source_updates.last_look(), app.source_updates.is_busy());
    let count = |f: fn(&Extension) -> bool| installed.iter().filter(|e| f(e)).count();
    Some(ExtensionPanel { html, updates: count(|e| e.has_update), obsolete: count(|e| e.is_obsolete) })
}

pub async fn extension_panel(State(app): Shared) -> Response {
    extension_panel_html(&app).await.map(|panel| panel.html).unwrap_or_default().into_response()
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum ExtensionChange {
    /// Ask the stores for new versions.
    Look,
    /// Update these, or every one that has an update.
    Update { ids: Option<Vec<String>> },
}

pub async fn change_extensions(State(app): Shared, headers: HeaderMap, Json(body): Json<ExtensionChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match body {
        ExtensionChange::Look => outcome(app.source_updates.look(&app).await),
        ExtensionChange::Update { ids } => {
            let installed = match app.api.extensions().await {
                Ok(installed) => installed,
                Err(cause) => return outcome(Err(cause)),
            };
            // Only extensions that are installed and have an update; anything else is ignored.
            let wanted: Vec<String> = installed
                .into_iter()
                .filter(|e| e.has_update && ids.as_ref().is_none_or(|ids| ids.contains(&e.pkg_name)))
                .map(|e| e.pkg_name)
                .collect();
            if !wanted.is_empty() {
                extensions::Updates::start(app.clone(), wanted);
            }
            StatusCode::NO_CONTENT.into_response()
        }
    }
}

#[derive(Deserialize)]
pub struct BrowseQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    listed: browse::Listed,
    page: Option<u32>,
    #[serde(default, deserialize_with = "library::flag")]
    loose: bool,
    /// Filters of a saved search that the source no longer has.
    lost: Option<String>,
}

#[derive(Deserialize)]
pub struct PartQuery {
    #[serde(default)]
    q: String,
    #[serde(default, deserialize_with = "library::flag")]
    loose: bool,
    #[serde(rename = "move")]
    moving: Option<i64>,
    #[serde(default, deserialize_with = "library::flag")]
    list: bool,
}

pub async fn browse_source(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<String>,
    Query(query): Query<BrowseQuery>,
    Query(parameters): Query<HashMap<String, String>>,
) -> Result<Response, Failure> {
    let source = app.source(&id).await?;
    let request = source_request(id, &query, &parameters);
    let saved: Vec<Saved> = saved_searches(&app).await.into_iter().filter(|s| s.source == source.id).collect();
    // Results known already show at once (old ones are fetched again in the background); others
    // fill in when the source answers, so a slow source never holds the page up.
    let results = match app.results.peek(&request) {
        Some(listing) => {
            app.results.ask_later(&app.api, request.clone());
            Some(results_part(&app, &settings, &request, Ok(listing), query.loose).await?)
        }
        None => None,
    };
    let page = source_page(
        &source,
        &app.source_status.of(&source.id),
        &request,
        results,
        query.loose,
        &saved,
        query.lost.as_deref(),
        &app.frame(settings).await,
    );
    Ok(page.into_response())
}

fn source_request(id: String, query: &BrowseQuery, parameters: &HashMap<String, String>) -> browse::Request {
    browse::Request {
        source: id,
        listed: query.listed,
        search: query.q.trim().into(),
        filters: filters::from_query(parameters),
        page: query.page.unwrap_or(1).max(1),
    }
}

/// A source's results alone, for its page to fill in (web/browse.js).
pub async fn browse_results(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<String>,
    Query(query): Query<BrowseQuery>,
    Query(parameters): Query<HashMap<String, String>>,
) -> Result<Response, Failure> {
    let source = app.source(&id).await?;
    let request = source_request(id, &query, &parameters);
    let listing = app.results.get(&app.api, request.clone()).await;
    if let Err(cause) = &listing {
        eprintln!("source {}: {cause}", source.display_name);
    }
    Ok(results_part(&app, &settings, &request, listing, query.loose).await?.into_response())
}

/// The titles of a page of results and the way to the pages around it. The page after it is
/// asked of the source already, so Next opens at once.
async fn results_part(
    app: &Arc<App>,
    settings: &Settings,
    request: &browse::Request,
    listing: Result<Listing, String>,
    is_loose: bool,
) -> Result<Html, Failure> {
    if let Ok(listing) = &listing
        && listing.has_next_page
    {
        app.results.ask_later(&app.api, browse::Request { page: request.page + 1, ..request.clone() });
    }
    // Titles out of sight are not marked as in the library either.
    let cards = app.privacy(settings).await.cards(app.cards().await?);
    let exact = (!is_loose && !request.search.is_empty()).then_some(request.search.as_str());
    let also = other_names(app, &cards, exact.unwrap_or("")).await;
    let known = known_names(app, &cards).await;
    let shown = listing.as_ref().map(|l| browse::show(&l.mangas, exact, &also, &cards, &known)).unwrap_or_default();
    Ok(results_html(request, listing.as_ref().map(|l| (l, &shown)).map_err(String::as_str), is_loose, &app.hidden))
}

/// Other names of the title looked for, from AniList, when a title of the library is linked
/// there; only titles one may see, and only while AniList is switched on.
async fn other_names(app: &App, cards: &[Card], search: &str) -> Vec<String> {
    if search.is_empty() || !app.automation.config().await.anilist {
        return Vec::new();
    }
    app.anilist.other_names(cards, search)
}

/// Other names to look for when moving a title of `cards`: its own and its names on AniList, at
/// most a few, and none that was looked for already. None when `text` is something else that
/// was typed.
pub async fn names_to_move(app: &App, cards: &[Card], old: i64, text: &str) -> Vec<String> {
    let Some(card) = cards.iter().find(|c| c.id == old) else { return Vec::new() };
    let anilist = if app.automation.config().await.anilist { app.anilist.names_of(&card.meta) } else { Vec::new() };
    let names: Vec<String> = [card.title.clone()].into_iter().chain(anilist).collect();
    let typed = crate::search::key(text);
    if !names.iter().any(|name| crate::search::key(name) == typed) {
        return Vec::new();
    }
    let mut seen = std::collections::HashSet::from([typed]);
    names.into_iter().filter(|name| seen.insert(crate::search::key(name))).take(MOVE_NAMES).collect()
}

/// Other names a move looks for in each source, after its own found nothing.
pub const MOVE_NAMES: usize = 3;

pub async fn browse_part(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<String>,
    Query(search): Query<PartQuery>,
) -> Result<Response, Failure> {
    let (source, mut text) = (app.source(&id).await?, search.q.trim().to_string());
    let request = |text: &str| browse::Request {
        source: id.clone(),
        listed: browse::Listed::Popular,
        search: text.to_string(),
        filters: Default::default(),
        page: 1,
    };
    let mut listing = app.results.get(&app.api, request(&text)).await?;
    let cards = app.privacy(&settings).await.cards(app.cards().await?);
    let exact = (!search.loose).then_some(text.as_str());
    let also = other_names(&app, &cards, exact.unwrap_or("")).await;
    let none = std::collections::HashSet::new();
    let none_exact = browse::show(&listing.mangas, exact, &also, &cards, &none).titles.is_empty();
    // A title being moved may be listed under another of its names: each is asked in turn, until one is found.
    if let (Some(old), true, false) = (search.moving, none_exact, search.loose) {
        for name in names_to_move(&app, &cards, old, &text).await {
            let Ok(found) = app.results.get(&app.api, request(&name)).await else { continue };
            if !browse::show(&found.mangas, Some(&name), &[], &cards, &none).titles.is_empty() {
                (text, listing) = (name, found);
                break;
            }
        }
    }
    let exact = (!search.loose).then_some(text.as_str());
    let also = if exact == Some(search.q.trim()) { also } else { Vec::new() };
    let known = known_names(&app, &cards).await;
    let shown = browse::show(&listing.mangas, exact, &also, &cards, &known);
    let html = search_part(
        &source,
        &app.source_status.of(&source.id),
        &text,
        search.loose,
        &shown,
        search.moving.map(|old| (old, search.list)),
        &app.hidden,
    );
    Ok(([("x-hidden", shown.hidden.to_string())], html).into_response())
}

pub async fn browse_filters(
    State(app): Shared,
    Path(id): Path<String>,
    Query(parameters): Query<HashMap<String, String>>,
) -> Result<Response, Failure> {
    let list = app.filters_of(&id).await?;
    Ok(filters::form(&list, &filters::from_query(&parameters)).into_response())
}

#[derive(Deserialize)]
pub struct SourceCheck {
    /// One source, or all of them.
    source: Option<String>,
}

/// Asks every source, or one, now whether it answers. Runs in the background.
pub async fn check_sources(State(app): Shared, headers: HeaderMap, Json(body): Json<SourceCheck>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    crate::status::Statuses::start(app.clone(), body.source.filter(|s| !s.is_empty()));
    StatusCode::NO_CONTENT.into_response()
}

/// "1" while sources are being asked, so the page knows when to show the result.
pub async fn sources_status(State(app): Shared) -> &'static str {
    if app.source_status.is_running() { "1" } else { "0" }
}

pub async fn source_icon(State(app): Shared, Path(id): Path<String>) -> Response {
    match app.api.source_icon(&id).await {
        Ok((mime, bytes)) => picture(&mime, PAGE_CACHE, bytes.into()),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

pub fn search_box(action: &str, label: &str, value: &str) -> Html {
    html! {
        form action=(action) role="search" class="flex min-w-0 flex-1 basis-64 gap-2" {
            input name="q" type="search" required autocomplete="off" aria-label=(label) placeholder=(label) value=(value) class={ (FIELD) " flex-1" } data-recent="browse";
            button class=(PRIMARY) aria-label=(tr!("browse-search")) { (icon!("search")) }
        }
    }
}

/// What the results show, kept on the device: the results already there are filtered at once
/// (web/browse.js). `has_mature`: whether some of the sources are only for adults.
fn result_switches(has_mature: bool) -> Vec<Switch> {
    let hidden = |name: String| tr!("common-filter-hidden", name = name);
    let mut switches = vec![
        Switch {
            key: "owned",
            name: tr!("browse-show"),
            hint: String::new(),
            options: vec![
                ("all", tr!("browse-show-all"), String::new()),
                ("yes", tr!("browse-show-owned"), tr!("browse-show-owned")),
                ("no", tr!("browse-show-not-owned"), tr!("browse-show-not-owned")),
            ],
        },
        Switch {
            key: "hide-dupes",
            name: tr!("browse-dupes"),
            hint: tr!("browse-dupes-hint"),
            options: vec![
                ("off", tr!("common-filter-show"), String::new()),
                ("on", tr!("common-filter-hide"), hidden(tr!("browse-dupes"))),
            ],
        },
        // Titles hidden by hand, shown again to unhide them.
        Switch {
            key: "show-hidden",
            name: tr!("browse-hidden-titles"),
            hint: String::new(),
            options: vec![
                ("off", tr!("common-filter-hide"), String::new()),
                ("on", tr!("common-filter-show"), tr!("browse-hidden-titles")),
            ],
        },
    ];
    if has_mature {
        switches.push(mature_switch());
    }
    switches
}

/// Leaves out sources that are only for adults: in Latest titles, a search of all sources and the
/// list on Browse, all by the same choice.
fn mature_switch() -> Switch {
    Switch {
        key: "hide-mature",
        name: tr!("browse-mature"),
        hint: tr!("browse-mature-hint"),
        options: vec![
            ("off", tr!("common-filter-show"), String::new()),
            ("on", tr!("common-filter-hide"), tr!("common-filter-hidden", name = tr!("browse-mature"))),
        ],
    }
}

/// How many sources there are, also once those only for adults are left out.
fn source_count(sources: &[SourceInfo]) -> Html {
    let others = sources.iter().filter(|s| !s.is_mature()).count();
    html! {
        span class="in-data-[hide-mature=on]:hidden" { (fold_count(sources.len())) }
        span class="hidden in-data-[hide-mature=on]:inline" { (fold_count(others)) }
    }
}

/// The bar above results, and its panel. `own`: how many of the source's own filters are on, and
/// their form, which goes under the others.
fn result_filters(has_mature: bool, own: Option<(usize, Html)>) -> Html {
    let switches = result_switches(has_mature);
    html! {
        div class="flex flex-wrap items-center gap-2" {
            (filter_ui::filter_button(own.as_ref().map_or(0, |(count, _)| *count)))
            (filter_ui::switch_chips(&switches))
        }
        (filter_ui::panel("filters", &tr!("common-filters"), None, html! {
            @for switch in &switches { (filter_ui::switch_row(switch)) }
            @if let Some((_, form)) = own { (form) }
        }))
    }
}

/// Names of the library's titles, AniList's other names included, to mark results one has already.
async fn known_names(app: &App, cards: &[Card]) -> std::collections::HashSet<String> {
    browse::library_names(cards, &crate::pages::duplicates::anilist_names(app, cards).await)
}

#[derive(Deserialize)]
pub struct HideTitle {
    id: i64,
    #[serde(default)]
    title: String,
    hidden: bool,
}

/// Hides a title from browsing, or shows it again.
pub async fn hide_title(State(app): Shared, headers: axum::http::HeaderMap, axum::Json(body): axum::Json<HideTitle>) -> Response {
    if !is_own_request(&headers) {
        return axum::http::StatusCode::BAD_REQUEST.into_response();
    }
    outcome(app.hidden.set(body.id, &body.title, body.hidden))
}

#[derive(Deserialize)]
pub struct HideSource {
    /// As text: longer than a number in a script can be.
    id: String,
    title: String,
    hidden: bool,
}

/// Leaves a source out of Latest titles, or takes it back in.
pub async fn hide_source(State(app): Shared, headers: axum::http::HeaderMap, axum::Json(body): axum::Json<HideSource>) -> Response {
    match body.id.parse() {
        Ok(id) if is_own_request(&headers) => outcome(app.hidden_sources.set(id, &body.title, body.hidden)),
        _ => axum::http::StatusCode::BAD_REQUEST.into_response(),
    }
}

/// The list of sources, or a search through all of them.
fn browse_page(
    app: &App,
    sources: &[SourceInfo],
    latest: &[(&SourceInfo, Option<Html>)],
    asked: &Search,
    panel: Option<ExtensionPanel>,
    saved: &[Saved],
    frame: &Frame,
) -> Html {
    use crate::status::Health;
    let (status, answering_only, search, is_loose) = (&app.source_status, asked.answering, asked.q.trim(), asked.loose);
    let failing = sources.iter().filter(|s| status.of(&s.id).health == Health::Failing).count();
    let shown: Vec<&SourceInfo> = sources.iter().filter(|s| !answering_only || status.of(&s.id).health != Health::Failing).collect();
    layout(
        &tr!("browse-title"),
        Place::Browse,
        frame,
        &Default::default(),
        &["browse.js", "sources.js"],
        html! {
            main class="px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                // On one line, with the search under it on phones.
                div class="flex flex-wrap items-center gap-x-6 gap-y-2" {
                    h1 class=(HEADING) { (tr!("browse-title")) }
                    div class="flex min-w-0 max-md:order-last max-md:basis-full md:max-w-xl md:flex-1" { (search_box("/browse", &tr!("browse-search-all"), search)) }
                    a class={ (BUTTON) " ml-auto" } href="/sources" title=(tr!("browse-manage-hint")) { (icon!("sliders")) (tr!("browse-manage")) }
                }
                @if search.is_empty() {
                    @if !saved.is_empty() {
                        section class="mt-6" aria-labelledby="saved-title" {
                            h2 id="saved-title" class="text-sm font-semibold" { (tr!("browse-saved")) }
                            (saved_list(saved, |id| sources.iter().find(|s| s.id == id).map(|s| s.display_name.as_str())))
                        }
                    }
                    @if sources.is_empty() {
                        @if let Some(panel) = &panel { section id="extensions" class="mt-6 max-w-2xl" aria-live="polite" { (panel.html) } }
                        section id="no-sources" class="mt-6 max-w-md" {
                            h2 class="text-lg font-bold" { (tr!("browse-no-sources")) }
                            p class="mt-2 text-muted" { (tr!("browse-no-sources-text")) }
                            a class={ (PRIMARY) " mt-4" } href="/sources?add=1" { (icon!("plus-lg")) (tr!("sources-add")) }
                        }
                    }
                    // The latest titles take the room, with the sources in a column beside them. On
                    // phones the sources are one line above, until opened.
                    @let has_mature = sources.iter().any(SourceInfo::is_mature);
                    @let has_latest = sources.iter().any(|s| s.supports_latest);
                    div class={ "mt-6" @if has_latest { " lg:grid lg:grid-cols-[minmax(0,1fr)_17rem] lg:items-start lg:gap-x-10 2xl:grid-cols-[minmax(0,1fr)_20rem]" } } {
                        @if !sources.is_empty() {
                            @let (updates, obsolete) = panel.as_ref().map_or((0, 0), |p| (p.updates, p.obsolete));
                            // What needs a look, which opens the panel with the checks. On phones the line above says it.
                            @let needs = |text: String, class: &str| html! {
                                button type="button" class={ "flex min-h-11 w-full items-center gap-2 text-left text-sm hover:text-fg max-md:hidden " (class) } data-open="source-checks" { (icon!("info-circle")) (text) }
                            };
                            section id="sources" class="lg:order-last" aria-label=(tr!("sources-title")) {
                                (Fold {
                                    key: "sources",
                                    symbol: icon!("globe2"),
                                    name: &tr!("sources-title"),
                                    note: html! {
                                        (source_count(sources))
                                        @if updates > 0 { span class="block text-sm text-highlight" { (tr!("browse-updates", count = updates)) } }
                                        @if obsolete > 0 { span class="block text-sm text-highlight" { (tr!("browse-obsolete", count = obsolete)) } }
                                        @if failing > 0 { span class="block text-sm text-muted" { (tr!("browse-not-answering", count = failing)) } }
                                    },
                                    everywhere: false,
                                    is_open: frame.settings.is_unfolded("sources"),
                                }
                                .around(html! {
                                    div class="flex min-h-11 items-center" {
                                        h2 class="text-xl font-bold tracking-tight max-md:hidden" { (tr!("sources-title")) span class="font-normal" { (source_count(sources)) } }
                                        button type="button" class={ (BUTTON) " max-md:-ml-3 md:-mr-3 md:ml-auto" } data-open="source-checks" aria-haspopup="dialog" title=(tr!("browse-checks")) { (icon!("three-dots")) span class="md:sr-only" { (tr!("browse-checks")) } }
                                    }
                                    @if updates > 0 { (needs(tr!("browse-updates", count = updates), "text-highlight")) }
                                    @if obsolete > 0 { (needs(tr!("browse-obsolete", count = obsolete), "text-highlight")) }
                                    @if failing > 0 { (needs(tr!("browse-not-answering", count = failing), "text-muted")) }
                                    @if answering_only { (filter_ui::chips(&[filter_ui::Chip { label: tr!("browse-only-answering"), address: "/browse".into() }])) }
                                    @if has_mature { (filter_ui::switch_chips(&[mature_switch()])) }
                                    // The lines between are the list showing through.
                                    ul class={ "mt-2 grid gap-px overflow-hidden rounded-xl border border-line bg-line sm:grid-cols-2" @if has_latest { " lg:grid-cols-1" } } {
                                        @for source in &shown {
                                            li class={ "bg-surface sm:last:odd:col-span-full" @if source.is_mature() { " in-data-[hide-mature=on]:hidden" } } {
                                                a href={ "/browse/" (source.id) } class="flex min-h-13 items-center gap-3 px-3 -outline-offset-2 hover:bg-raised" {
                                                    (source_icon_img(source)) span class="min-w-0 flex-1 truncate" { (source.display_name) } (source_dot(&status.of(&source.id)))
                                                }
                                            }
                                        }
                                    }
                                }))
                            }
                            (filter_ui::panel("source-checks", &tr!("browse-checks"), None, html! {
                                @if has_mature { div class="mb-4" { (filter_ui::switch_row(&mature_switch())) } }
                                div class="flex flex-wrap gap-2" {
                                    a class=(TOGGLE) href=(if answering_only { "/browse".to_string() } else { "/browse?answering=1".to_string() }) data-replace aria-current=[answering_only.then_some("true")] {
                                        @if answering_only { (icon!("check2")) } (tr!("browse-only-answering"))
                                    }
                                    button class=(BUTTON) data-sources-check="" disabled[status.is_running()] { (icon!("arrow-repeat")) @if status.is_running() { (tr!("browse-checking")) } @else { (tr!("browse-check-now")) } }
                                }
                                p class="mt-1 text-sm text-muted" { (tr!("browse-asked-note")) }
                                @if let Some(panel) = &panel { section id="extensions" class="mt-4 border-t border-line pt-2" aria-live="polite" { (panel.html) } }
                            }))
                        }
                        @if has_latest {
                            section id="latest" class="min-w-0 max-lg:mt-8" {
                                h2 { a class="inline-flex min-h-11 items-center gap-2 text-xl font-bold tracking-tight hover:text-highlight" href="/browse/latest" title=(tr!("browse-latest-hint")) {
                                    (tr!("browse-latest-titles")) span class="text-muted *:size-4" { (icon!("chevron-right")) }
                                } }
                                div class="*:first:*:first:mt-1" { (latest_sections(app, latest)) }
                            }
                        }
                    }
                } @else {
                    (exactness(&format!("/browse?q={}", encode(search)), is_loose))
                    p id="search-state" role="status" class="mt-2 flex items-center gap-2 text-sm text-muted" { (spinner()) (tr!("browse-searching", count = sources.len())) }
                    // Filled in by web/app.js, a few sources at a time.
                    div class="mt-2" { (result_filters(sources.iter().any(SourceInfo::is_mature), None)) }
                    div id="search-results" {
                        @for source in sources {
                            section hidden data-mature[source.is_mature()] data-part={ "/browse/" (source.id) "/part?q=" (encode(search)) @if is_loose { "&loose=1" } } {}
                        }
                    }
                }
            }
        },
    )
}

/// Source updates, how they go, and extensions that no longer get any, with the titles that use them.
pub fn extension_list(
    installed: &[Extension],
    cards: &[Card],
    states: &HashMap<String, extensions::State>,
    last_look: Option<i64>,
    is_busy: bool,
) -> Html {
    let updates: Vec<_> = installed.iter().filter(|e| e.has_update || states.contains_key(&e.pkg_name)).collect();
    let obsolete: Vec<_> = installed.iter().filter(|e| e.is_obsolete).collect();
    let can_update = installed
        .iter()
        .any(|e| e.has_update && !matches!(states.get(&e.pkg_name), Some(extensions::State::Waiting | extensions::State::Updating)));
    let looked = last_look.and_then(|s| jiff::Timestamp::from_second(s).ok()).map(|t| crate::i18n::date_at("day-mon-time", t));
    html! {
        div data-busy[is_busy] {
            div class="flex flex-wrap items-center gap-2 text-sm" {
                p class="basis-full" {
                    @if updates.is_empty() { (tr!("browse-up-to-date")) }
                    @else { b { (tr!("browse-updates", count = updates.len())) } }
                    span class="text-muted" { " " @if let Some(at) = &looked { (tr!("browse-looked", when = at)) } @else { (tr!("browse-not-looked")) } }
                }
                button class=(BUTTON) data-extensions="look" disabled[is_busy] title=(tr!("browse-look-hint")) { (icon!("arrow-repeat")) (tr!("browse-look-now")) }
                @if can_update { button class=(PRIMARY) data-extensions="update" disabled[is_busy] { (icon!("cloud-download")) (tr!("browse-update-all")) } }
            }
            @if !updates.is_empty() {
                ul class="mt-1 text-sm" {
                    @for extension in &updates {
                        li class="flex min-h-11 items-center gap-3 border-b border-line px-1" {
                            span class="min-w-0 flex-1 truncate" { (extension.name) span class="text-muted" { " " (extension.version_name) } }
                            @match states.get(&extension.pkg_name) {
                                Some(extensions::State::Waiting) => span class="text-muted" { (tr!("browse-update-waiting")) },
                                Some(extensions::State::Updating) => span class="text-highlight" { (tr!("browse-update-running")) },
                                Some(extensions::State::Failed(cause)) => {
                                    span class="truncate text-highlight" title=(cause) { (tr!("browse-update-failed")) }
                                    button class=(BUTTON) data-extensions="update" data-pkg=(extension.pkg_name) disabled[is_busy] { (icon!("arrow-clockwise")) (tr!("browse-try-again")) }
                                },
                                None => span class="text-muted" { (tr!("browse-update-available")) },
                            }
                        }
                    }
                }
            }
            @if !obsolete.is_empty() {
                details class="mt-3 text-sm" {
                    summary class="cursor-pointer py-2 text-highlight" { (tr!("browse-obsolete", count = obsolete.len())) }
                    p class="pb-2 text-muted" { (tr!("browse-obsolete-text")) }
                    @for extension in &obsolete {
                        h3 class="mt-2 flex items-center gap-2 font-semibold" {
                            span class="flex-1" { (extension.name) }
                            @if !titles_of(cards, &extension.pkg_name).is_empty() {
                                a class=(BUTTON) href={ "/move?extension=" (extension.pkg_name) } { (icon!("shuffle")) (tr!("browse-move-all")) }
                            }
                        }
                        ul {
                            @for card in titles_of(cards, &extension.pkg_name) {
                                li class="flex items-center" {
                                    a href={ "/m/" (card.id) } class="flex-1 truncate py-2" { (card.title) }
                                    a class=(BUTTON) href={ "/m/" (card.id) "/move" } { (icon!("shuffle")) (tr!("browse-move")) }
                                }
                            }
                            @if titles_of(cards, &extension.pkg_name).is_empty() { li class="py-1 text-muted" { (tr!("browse-obsolete-unused")) } }
                        }
                    }
                }
            }
        }
    }
}

/// Switches between exact and all results of the same search.
pub fn exactness(address: &str, is_loose: bool) -> Html {
    html! {
        nav class="-ml-1 mt-3 flex gap-1" aria-label=(tr!("browse-matches")) {
            a class=(CHIP) href=(address) data-replace aria-current=[(!is_loose).then_some("true")] { (tr!("browse-exact")) }
            a class=(CHIP) href={ (address) "&loose=1" } data-replace aria-current=[is_loose.then_some("true")] { (tr!("browse-all-results")) }
        }
    }
}

pub fn source_icon_img(source: &SourceInfo) -> Html {
    html! { img src={ "/source-icon/" (source.id) } alt="" width="32" height="32" loading="lazy" class="size-8 shrink-0 rounded"; }
}

/// What one source found, for the search through all of them.
/// `moving` is the title that is looking for a new source, if any.
pub fn search_part(
    source: &SourceInfo,
    status: &crate::status::Status,
    search: &str,
    is_loose: bool,
    shown: &Shown,
    moving: Option<(i64, bool)>,
    hidden: &crate::hidden::Hidden,
) -> Html {
    html! {
        @if !shown.titles.is_empty() {
            h2 class="mt-8 border-b border-line pb-1" {
                a href={ "/browse/" (source.id) "?q=" (encode(search)) @if is_loose { "&loose=1" } } class="flex min-h-11 items-center gap-3 font-bold hover:text-highlight" {
                    (source_icon_img(source)) span class="flex-1 truncate" { (source.display_name) } (source_dot(status)) (icon!("chevron-right"))
                }
            }
            ul class="row-covers" { @for (title, is_owned) in &shown.titles { (found(title, *is_owned, shown, moving, hidden)) } }
        }
    }
}

/// `moving`: the title looking for a new source, and whether the choice is for the move list.
/// `is_other_name`: found under another name of the title looked for, which AniList knows.
/// A title in the results. Browsing (not moving) marks the ones one has from another source and
/// the ones hidden by hand, and offers to hide it; web/browse.js and the stylesheet act on that.
pub fn found(title: &Found, is_owned: bool, shown: &Shown, moving: Option<(i64, bool)>, hidden: &crate::hidden::Hidden) -> Html {
    let address = moving.map_or_else(
        || format!("/m/{}", title.id),
        |(old, list)| format!("/m/{old}/move/{}{}", title.id, if list { "?list=1" } else { "" }),
    );
    let is_browsing = moving.is_none();
    let is_elsewhere = is_browsing && shown.elsewhere.contains(&title.id);
    // A title hidden and later added (moved to, say) is in the library: shown, like the others.
    let is_hidden = is_browsing && !is_owned && hidden.has(title.id);
    html! {
        li class="card" data-owned[is_owned] data-elsewhere[is_elsewhere] data-hidden[is_hidden] {
            a href=(address) class="block" title=(title.title) {
                div class="cover" { img src={ "/cover/" (title.id) } alt="" width="320" height="480" decoding="async" loading="lazy" class=[is_owned.then_some("opacity-50")]; }
                p class="mt-2 line-clamp-2 text-sm leading-snug" { (title.title) }
                @if is_owned { p class="text-xs text-muted" { (tr!("browse-in-library")) } }
                @if is_elsewhere { p class="text-xs text-muted" { (tr!("browse-elsewhere")) } }
                @if shown.other_name.contains(&title.id) { p class="text-xs text-muted" data-other-name { (tr!("browse-other-name")) } }
            }
            @if is_browsing && !is_owned {
                button type="button" class="card-hide" data-hide=(title.id) data-title=(title.title) aria-pressed=(is_hidden)
                    aria-label=(tr!("browse-hide-title", title = title.title.as_str())) title=(tr!("browse-hide")) {
                    (icon!("eye-slash"))
                }
            }
        }
    }
}

/// One source. `listing` is None when the source did not answer.
/// Saved searches, each opened with one tap and removed with its cross.
pub fn saved_list<'a>(saved: &[Saved], source_name: impl Fn(&str) -> Option<&'a str>) -> Html {
    html! {
        ul id="saved-searches" class="mt-2 flex flex-wrap gap-2" {
            @for search in saved {
                li class="inline-flex items-center rounded-full bg-surface" {
                    a class="inline-flex min-h-10 items-center gap-2 pl-4 pr-1 text-sm hover:text-highlight" href={ "/search/" (search.id) } {
                        (icon!("search")) (search.name)
                        @if let Some(name) = source_name(&search.source) { span class="text-xs text-muted" { (name) } }
                    }
                    button class="inline-flex size-10 items-center justify-center rounded-full text-muted hover:text-fg" data-search-remove=(search.id)
                        aria-label=(tr!("browse-saved-remove", name = &search.name)) title=(tr!("browse-remove")) { (icon!("x-lg")) }
                }
            }
        }
    }
}

/// Where a page of a source's results comes from alone, for the source's page to add it.
fn results_address(request: &Request, page: u32) -> String {
    let home = format!("/browse/{}", request.source);
    request.address(page).replacen(&home, &format!("{home}/results"), 1)
}

/// A page of a source's results, or what to do when the source did not answer.
fn results_html(request: &Request, listing: Result<(&Listing, &Shown), &str>, is_loose: bool, hidden: &crate::hidden::Hidden) -> Html {
    let is_search = !request.search.is_empty() || !request.filters.is_empty();
    let kept = if is_loose { "&loose=1" } else { "" };
    html! {
            @match listing {
                Err(cause) => {
                    div class=(EMPTY) {
                        p class="font-semibold text-fg" { (tr!("common-why-source")) }
                        p class="mb-4 mt-1" { (crate::failure::said(cause)) }
                        button class=(PRIMARY) data-reload { (icon!("arrow-counterclockwise")) (tr!("browse-try-again")) }
                        div class="mt-4" { (crate::failure::details(cause)) }
                    }
                }
                Ok((listing, shown)) => {
                    @if !request.search.is_empty() {
                        div class="-mt-3 pb-4" { (exactness(&request.address(request.page), is_loose)) }
                    }
                    @if shown.titles.is_empty() { p class=(EMPTY) { @if shown.hidden > 0 { (tr!("browse-no-exact-page", count = shown.hidden)) } @else if is_search { (tr!("browse-nothing")) } @else { (tr!("browse-nothing-here")) } } }
                    ul class="grid-covers" { @for (title, is_owned) in &shown.titles { (found(title, *is_owned, shown, None, hidden)) } }
                    // The next page comes in under these when this is scrolled to (web/browse.js); the
                    // link is the way without scripts, and for the keyboard.
                    @if request.page > 1 || listing.has_next_page {
                        nav aria-label=(tr!("browse-pages")) class="more flex items-center justify-center gap-2 pt-8" {
                            @if request.page > 1 { a class=(BUTTON) href={ (request.address(request.page - 1)) (kept) } data-previous { (icon!("chevron-left")) (tr!("browse-previous")) } }
                            @if listing.has_next_page {
                                a class={ (BUTTON) " border border-line" } href={ (request.address(request.page + 1)) (kept) }
                                    data-more=(format!("{}{kept}", results_address(request, request.page + 1))) { (tr!("browse-more")) (icon!("arrow-down")) }
                            }
                        }
                    }
                }
            }
    }
}

pub fn source_page(
    source: &SourceInfo,
    status: &crate::status::Status,
    request: &Request,
    results: Option<Html>,
    is_loose: bool,
    saved: &[Saved],
    lost: Option<&str>,
    frame: &Frame,
) -> Html {
    let is_search = !request.search.is_empty() || !request.filters.is_empty();
    let home = format!("/browse/{}", source.id);
    let kept = if is_loose { "&loose=1" } else { "" };
    let tab = |label: &str, listed: Listed, address: String| {
        html! { a class=(CHIP) href=(address) aria-current=[(!is_search && request.listed == listed).then_some("true")] { (label) } }
    };
    layout(
        &source.display_name,
        Place::Browse,
        frame,
        &Default::default(),
        &["browse.js"],
        html! {
            main class="px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                div class="flex flex-wrap items-center gap-x-6 gap-y-2 pb-4" {
                    // The name alone is the heading; on phones the buttons beside it are icons, so it fits a line.
                    div class="flex w-full min-w-0 items-center gap-2 sm:w-auto sm:gap-3" {
                        (back("/browse", &tr!("browse-back")))
                        h1 class="flex min-w-0 flex-1 items-center gap-3 text-2xl font-bold tracking-tight sm:flex-none" {
                            span class="truncate" { (source.display_name) } (source_dot(status))
                        }
                        button class={ (BUTTON) " text-sm" } data-sources-check=(source.id) title=(tr!("browse-check-hint")) aria-label=(tr!("browse-check")) {
                            (icon!("broadcast")) span class="max-sm:hidden" { (tr!("browse-check")) }
                        }
                        a class={ (BUTTON) " text-sm" } href={ "/move?source=" (source.id) } title=(tr!("browse-move-source-hint")) aria-label=(tr!("browse-move-source")) {
                            (icon!("shuffle")) span class="max-sm:hidden" { (tr!("browse-move-source")) }
                        }
                    }
                    nav class="flex" aria-label=(tr!("browse-lists")) {
                        (tab(&tr!("browse-popular"), Listed::Popular, home.clone()))
                        @if source.supports_latest { (tab(&tr!("browse-latest"), Listed::Latest, format!("{home}?listed=latest"))) }
                    }
                    (search_box(&home, &tr!("browse-search-source", source = &source.display_name), &request.search))
                    @if is_search {
                        button class=(BUTTON) data-search-save=(source.id) data-name=(request.search) title=(tr!("browse-save-search-hint")) { (act(icon!("bookmark-plus"), &tr!("browse-save-search"))) }
                    }
                }
                @if let Some(lost) = lost.filter(|l| !l.is_empty()) {
                    p class="-mt-2 pb-4 text-sm text-highlight" role="status" { (tr!("browse-lost", filters = lost)) }
                }
                @if !saved.is_empty() { div class="-mt-2 pb-4" { (saved_list(saved, |_| None)) } }
                div class="pb-4" {
                    (result_filters(false, Some((request.filters.len(), html! {
                        // Filled in when it opens: asking a source for its filters can take a moment.
                        form id="filter-form" class="mt-4 border-t border-line" action=(home) data-source={ (home) "/filters" } {
                            @if !request.search.is_empty() { input type="hidden" name="q" value=(request.search); }
                            div id="filter-list" { p class="flex items-center gap-2 py-6 text-muted" { (spinner()) (tr!("browse-loading")) } }
                            div class="mt-5 flex justify-between" {
                                a class={ (BUTTON) " -ml-3" } href=(home) { (icon!("x-lg")) (tr!("browse-clear")) }
                                button class=(PRIMARY) { (icon!("funnel")) (tr!("browse-show-results")) }
                            }
                        }
                    }))))
                }
                // The results, or a place for them while the source is asked (web/browse.js).
                div id="results" data-results=[results.is_none().then(|| format!("{}{}", results_address(request, request.page), kept))] aria-live="polite" {
                    @match results {
                        Some(results) => { (results) }
                        None => { p class=(EMPTY) { (spinner()) " " (tr!("browse-asking", source = &source.display_name)) } }
                    }
                }
            }
        },
    )
}
