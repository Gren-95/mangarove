mod automation;
mod browse;
mod cached;
mod decode;
mod failure;
mod extensions;
mod chapters;
mod filters;
mod health;
mod library;
mod migrate;
mod pages;
mod prune;
mod saving;
mod quality;
mod search;
mod settings;
mod suwayomi;
mod tags;
mod updates;
mod views;
mod views_browse;
mod views_lists;

use axum::{
    body::Body,
    extract::{Path, Query, RawQuery, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        atomic::{AtomicI64, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use cached::Cached;
use library::View;
use suwayomi::{next_index, previous_index, Card, Category, SourceInfo, Suwayomi, Update, DEFAULT_CATEGORY};
use settings::Settings;
use views::Frame;
use tower_http::{compression::CompressionLayer, set_header::SetResponseHeaderLayer};

const FOREVER: &str = "private, max-age=31536000, immutable";
const PAGE_CACHE: &str = "private, max-age=604800, immutable";
const CSP: &str = "default-src 'none'; script-src 'self'; font-src 'self'; style-src 'self'; img-src 'self' data:; \
                   connect-src 'self'; manifest-src 'self'; worker-src 'self'; base-uri 'none'; frame-ancestors 'none'";

pub struct App {
    pub api: Suwayomi,
    pub pages: pages::Pages,
    pub covers: library::Covers,
    pub library: Cached<Vec<Card>>,
    pub categories: Cached<Vec<Category>>,
    pub updates: Cached<(Vec<Update>, Option<usize>)>,
    pub sources: Cached<(Vec<SourceInfo>, Vec<String>)>,
    pub results: browse::Results,
    pub automation: automation::Automation,
    /// The chapter that last reported progress.
    reading: AtomicI64,
    /// Progress on its way to Suwayomi.
    saving: saving::Saving,
    /// Filters of each source; they only change with its extension.
    pub filters: Mutex<HashMap<String, Vec<suwayomi::Filter>>>,
    /// Extensions being updated, and when updates were last looked for.
    pub source_updates: extensions::Updates,
    /// Address of this site, from `PUBLIC_URL`.
    public_url: String,
}

impl App {
    /// Lets progress that is being saved arrive first, so the page shows it.
    async fn settle(&self) {
        self.saving.settle(saving::LIMIT).await;
    }

    async fn cards(&self) -> Result<Vec<Card>, String> {
        self.library.get(&self.api, |api| async move { api.library().await }).await
    }

    async fn category_list(&self) -> Result<Vec<Category>, String> {
        self.categories.get(&self.api, |api| async move { api.categories().await }).await
    }

    /// Counts for the sidebar. They never hold a page up: known values are used as they are.
    async fn frame(&self, settings: Settings) -> Frame {
        let known = self.library.peek().zip(self.categories.peek());
        let (cards, categories) = match known {
            Some(known) => known,
            None => match tokio::try_join!(self.cards(), self.category_list()) {
                Ok(fetched) => fetched,
                Err(_) => return Frame { settings, ..Frame::default() },
            },
        };
        shelve(&cards, categories, settings)
    }

    fn forget(&self) {
        self.library.forget();
        self.categories.forget();
    }

    /// Fetches the library and the updates again, and waits for them.
    pub async fn refresh_lists(&self) -> Result<(), String> {
        self.library.forget();
        self.updates.forget();
        tokio::try_join!(self.cards(), self.latest_updates()).map(drop)
    }

    async fn latest_updates(&self) -> Result<(Vec<Update>, Option<usize>), String> {
        self.updates.get(&self.api, |api| async move { api.updates(0).await }).await
    }

    async fn source_list(&self) -> Result<Vec<SourceInfo>, String> {
        let fetched = self.sources.get(&self.api, |api| async move { api.sources().await });
        let ((sources, languages), cards) = tokio::try_join!(fetched, self.cards())?;
        Ok(browse::usable(sources, &languages, &cards))
    }

    async fn source(&self, id: &str) -> Result<SourceInfo, String> {
        self.source_list().await?.into_iter().find(|s| s.id == id).ok_or_else(|| "No such source".into())
    }

    /// True once per chapter: progress arrives for every page.
    fn is_new_chapter(&self, id: i64) -> bool {
        self.reading.swap(id, Ordering::Relaxed) != id
    }

    fn mark_updates(&self, ids: &[i64], is_read: bool) {
        self.updates.edit(|(updates, _)| {
            for update in updates.iter_mut().filter(|u| ids.contains(&u.id)) {
                update.is_read = is_read;
            }
        });
    }
}

fn shelve(cards: &[Card], categories: Vec<Category>, settings: Settings) -> Frame {
    let tabs = categories
        .into_iter()
        .map(|c| (cards.iter().filter(|card| card.is_in(c.id)).count(), c))
        .filter(|(count, c)| *count > 0 || c.id != DEFAULT_CATEGORY)
        .collect();
    Frame { total: cards.len(), tabs, settings }
}

type Shared = State<Arc<App>>;

/// An error page for people; the cause goes to the log only.
struct Failure(String);

impl From<String> for Failure {
    fn from(cause: String) -> Self {
        Self(cause)
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        eprintln!("error: {}", self.0);
        // Tells the service worker that Mangarove answered, so this is not taken for "Mangarove is down".
        (StatusCode::BAD_GATEWAY, [("x-mangarove-error", "1")], views::failure()).into_response()
    }
}

#[tokio::main]
async fn main() {
    let setting = |name: &str, default: &str| std::env::var(name).unwrap_or_else(|_| default.into());
    if std::env::args().nth(1).as_deref() == Some("--health") {
        std::process::exit(health::check(&setting("LISTEN", "127.0.0.1:8080")).await);
    }
    let api = Suwayomi::new(setting("SUWAYOMI_URL", "http://127.0.0.1:4567"));
    let data = PathBuf::from(setting("DATA_DIR", "/data"));
    let app = Arc::new(App {
        pages: pages::Pages::new(api.clone()),
        library: Cached::new(),
        categories: Cached::new(),
        updates: Cached::new(),
        sources: Cached::new(),
        results: browse::Results::default(),
        reading: AtomicI64::new(-1),
        saving: saving::Saving::default(),
        automation: automation::Automation::new(
            data.join("automation.json"),
            setting("TELEGRAM_BOT_TOKEN", ""),
            setting("TELEGRAM_CHAT_ID", ""),
            setting("PUBLIC_URL", ""),
        ),
        filters: Mutex::default(),
        covers: library::Covers::new(data.join("covers")),
        public_url: setting("PUBLIC_URL", "").trim_end_matches('/').to_string(),
        source_updates: extensions::Updates::default(),
        api,
    });
    // Ready before the first visit.
    tokio::spawn({
        let app = app.clone();
        async move { tokio::join!(app.frame(Settings::default()), app.latest_updates()) }
    });
    tokio::spawn(automation::Automation::watch(app.clone()));
    let header = |name, value| SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value));
    let router = Router::new()
        .route("/", get(home))
        .route("/m/{id}", get(manga))
        .route("/m/{id}/continue", get(continue_reading))
        .route("/r/{id}", get(reader))
        .route("/part/{id}", get(reader_part))
        .route("/browse", get(browse_home))
        .route("/browse/extensions", get(extension_panel))
        .route("/api/extensions", post(change_extensions))
        .route("/browse/{source}", get(browse_source))
        .route("/browse/{source}/part", get(browse_part))
        .route("/browse/{source}/filters", get(browse_filters))
        .route("/m/{id}/move", get(move_search))
        .route("/m/{id}/move/{target}", get(move_confirm))
        .route("/api/move", post(move_manga))
        .route("/history", get(history))
        .route("/offline", get(offline))
        .route("/sw.js", get(service_worker))
        .route("/automation", get(automation_page))
        .route("/api/automation", post(configure_automation))
        .route("/api/automation/test", post(test_message))
        .route("/bookmarks", get(bookmarks))
        .route("/source-icon/{source}", get(source_icon))
        .route("/api/manga", post(change_manga))
        .route("/about", get(about))
        .route("/updates", get(updates_page))
        .route("/updates/status", get(update_status))
        .route("/categories", get(categories))
        .route("/api/category", post(category))
        .route("/api/check", post(check))
        .route("/downloads", get(downloads))
        .route("/downloads/list", get(download_list))
        .route("/api/prune", post(prune_downloads))
        .route("/img/{manga}/{order}/{page}", get(image))
        .route("/cover/{id}", get(cover))
        .route("/api/progress", post(progress))
        .route("/api/chapters", post(chapters))
        .route("/static/{name}", get(asset))
        .route("/healthz", get(healthz))
        .route("/moved", get(moved))
        .route("/moved/{*path}", get(moved))
        .route("/api/stale", get(stale))
        .layer(header(header::CONTENT_SECURITY_POLICY, CSP))
        .layer(header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(header(header::REFERRER_POLICY, "same-origin"))
        .layer(header(header::CACHE_CONTROL, "private, no-cache"))
        .layer(CompressionLayer::new())
        .with_state(app);

    let stop = async {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("signal");
        tokio::select! { _ = term.recv() => {}, _ = tokio::signal::ctrl_c() => {} }
    };
    let listen = setting("LISTEN", "127.0.0.1:8080");
    if let Some(path) = listen.strip_prefix("unix:") {
        let _ = std::fs::remove_file(path);
        let socket = tokio::net::UnixListener::bind(path).expect("bind socket");
        println!("listening on {listen}");
        axum::serve(socket, router).with_graceful_shutdown(stop).await.expect("serve");
    } else {
        let socket = tokio::net::TcpListener::bind(&listen).await.expect("bind");
        println!("listening on {listen}");
        axum::serve(socket, router).with_graceful_shutdown(stop).await.expect("serve");
    }
}

async fn home(
    State(app): Shared,
    settings: Settings,
    RawQuery(query): RawQuery,
    Query(view): Query<View>,
) -> Result<Response, Failure> {
    app.settle().await;
    let (cards, categories) = tokio::try_join!(app.cards(), app.category_list())?;
    // Only the bare address opens the start page; every link in the app carries a view.
    if query.is_none() {
        let start = match settings.start {
            settings::Start::Place(key) => settings::place(key).map(|(.., path)| path.to_string()),
            settings::Start::Category(id) if categories.iter().any(|c| c.id == id) => {
                Some(settings.library.with(|v| v.category = Some(id)))
            }
            _ => Some(settings.library.address()).filter(|remembered| *remembered != View::default().address()),
        };
        if let Some(address) = start {
            return Ok(Redirect::to(&address).into_response());
        }
    }
    let frame = shelve(&cards, categories, settings);
    let menus = views::Menus {
        // Counted among what is shown now, so each number is what choosing that tag gives.
        tags: tags::choices(cards.iter().filter(|card| view.admits(card))),
        statuses: library::choices(&cards, &View { status: String::new(), ..view.clone() }, |card| library::status(&card.status)),
        sources: library::choices(&cards, &View { source: String::new(), ..view.clone() }, Card::source_name),
    };
    let mut shown: Vec<_> = cards.iter().filter(|card| view.admits(card)).cloned().collect();
    view.sort.apply(&mut shown);
    let cookie = axum::response::AppendHeaders([
        (header::SET_COOKIE, settings::remember(&view)),
        (header::SET_COOKIE, settings::forget_legacy_library()),
    ]);
    Ok((cookie, views::library(&shown, &menus, &frame, &view)).into_response())
}

/// Where the chapter view of a title is remembered, in Suwayomi, so every device shares it.
const CHAPTER_VIEW_META: &str = "mangarove_chapters";

async fn manga(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<i64>,
    RawQuery(query): RawQuery,
) -> Result<Response, Failure> {
    app.settle().await;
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
    Ok(views::manga(&manga, &categories, &view, &source_tags, &app.frame(settings).await).into_response())
}

/// For each tag of a title, the address that looks for it in the same source, when the source
/// has a matching filter. Best effort: a slow source never holds the page up.
async fn source_tag_links(app: &App, manga: &suwayomi::Manga) -> HashMap<String, String> {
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

async fn continue_reading(State(app): Shared, Path(id): Path<i64>) -> Result<Redirect, Failure> {
    app.settle().await;
    let manga = app.api.manga(id).await?;
    let list = &manga.chapters.nodes;
    let target = list.iter().find(|c| !c.is_read).or(list.last());
    Ok(match target {
        Some(chapter) => Redirect::to(&format!("/r/{}", chapter.id)),
        None => Redirect::to(&format!("/m/{id}")),
    })
}

async fn part(app: &Arc<App>, id: i64) -> Result<(suwayomi::Manga, maud::Markup), Failure> {
    let manga = app.api.manga(app.api.manga_id_of(id).await?).await?;
    let list = &manga.chapters.nodes;
    let index = list.iter().position(|c| c.id == id).ok_or("No such chapter".to_string())?;
    let count = app.pages.count(id).await?;
    let sizes = app.pages.sizes(id, count);
    app.pages.warm_from(manga.id, list, index);
    let link = |i: Option<usize>| i.map(|i| list[i].id);
    let html = views::reader_part(
        &manga,
        &list[index],
        &sizes,
        link(previous_index(list, index)),
        link(next_index(list, index)),
    );
    Ok((manga, html))
}

async fn reader(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Response {
    match part(&app, id).await {
        Ok((manga, html)) => views::reader(&manga, html, &app.frame(settings).await).into_response(),
        Err(Failure(cause)) => {
            let explained = explain(&app, id, cause).await;
            (StatusCode::BAD_GATEWAY, [("x-mangarove-error", "1")], views::chapter_failure(&explained)).into_response()
        }
    }
}

/// The next chapter, for the reader. When it does not open, a short explanation in its place.
async fn reader_part(State(app): Shared, Path(id): Path<i64>) -> Response {
    match part(&app, id).await {
        Ok((_, html)) => html.into_response(),
        Err(Failure(cause)) => {
            let explained = explain(&app, id, cause).await;
            (StatusCode::BAD_GATEWAY, [("x-mangarove-error", "1")], views::part_failure(&explained)).into_response()
        }
    }
}

/// What is known about a chapter that did not open.
pub struct Explained {
    pub why: failure::Why,
    pub cause: String,
    pub manga: Option<suwayomi::Manga>,
    /// The chapter after the one that failed.
    pub next: Option<i64>,
    /// The extension of its source, when it has an update that may fix this.
    pub update: Option<extensions::Extension>,
}

async fn explain(app: &App, chapter: i64, cause: String) -> Explained {
    eprintln!("chapter {chapter}: {cause}");
    let why = failure::Why::of(&cause);
    let manga = match why {
        failure::Why::SuwayomiDown => None,
        _ => match app.api.manga_id_of(chapter).await {
            Ok(id) => app.api.manga(id).await.ok(),
            Err(_) => None,
        },
    };
    let next = manga.as_ref().and_then(|manga| {
        let list = &manga.chapters.nodes;
        let index = list.iter().position(|c| c.id == chapter)?;
        next_index(list, index).map(|i| list[i].id)
    });
    let pkg = manga.as_ref().and_then(|m| m.source.as_ref()?.extension.as_ref().map(|e| e.pkg_name.clone()));
    let update = match (pkg, why) {
        (Some(pkg), failure::Why::GoneAtSource | failure::Why::SourceFailed) => {
            app.api.extensions().await.ok().and_then(|all| all.into_iter().find(|e| e.pkg_name == pkg && e.has_update))
        }
        _ => None,
    };
    Explained { why, cause, manga, next, update }
}

#[derive(Deserialize)]
struct UpdatesQuery {
    #[serde(default)]
    from: usize,
    #[serde(default, deserialize_with = "library::flag")]
    unread: bool,
}

async fn updates_page(State(app): Shared, settings: Settings, Query(query): Query<UpdatesQuery>) -> Result<Response, Failure> {
    app.settle().await;
    let feed = async {
        if query.from == 0 {
            app.latest_updates().await
        } else {
            app.api.updates(query.from.min(1_000_000)).await
        }
    };
    let ((mut updates, older), status) = tokio::try_join!(feed, app.api.check())?;
    if query.unread {
        updates.retain(|update| !update.is_read);
    }
    let now = jiff::Zoned::now();
    let days = updates::by_day(updates, now.time_zone(), now.date());
    Ok(views::updates(&days, &status, older, query.unread, &app.frame(settings).await).into_response())
}

async fn update_status(State(app): Shared) -> Result<Response, Failure> {
    let status = app.api.check().await?;
    if status.is_running {
        app.forget();
        app.updates.forget();
    }
    Ok(views::check(&status).into_response())
}

#[derive(Deserialize)]
struct CheckBody {
    run: bool,
}

async fn check(State(app): Shared, headers: HeaderMap, Json(body): Json<CheckBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(if body.run { app.api.start_check().await } else { app.api.stop_check().await })
}

async fn categories(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    Ok(views::categories(&app.api.categories().await?, &app.frame(settings).await).into_response())
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum CategoryChange {
    Create { name: String },
    Rename { id: i64, name: String },
    Move { id: i64, position: i64 },
    Delete { id: i64 },
    Assign { manga: i64, id: i64, on: bool },
    /// An empty name removes the icon.
    Icon { id: i64, icon: String },
}

const MAX_CATEGORY_NAME: usize = 60;

impl CategoryChange {
    fn is_valid(&self) -> bool {
        let is_name = |name: &str| !name.trim().is_empty() && name.chars().count() <= MAX_CATEGORY_NAME;
        match self {
            Self::Create { name } => is_name(name),
            Self::Rename { id, name } => *id != DEFAULT_CATEGORY && is_name(name),
            Self::Move { id, position } => *id != DEFAULT_CATEGORY && *position > 0,
            Self::Delete { id } | Self::Assign { id, .. } => *id != DEFAULT_CATEGORY,
            Self::Icon { id, icon } => *id != DEFAULT_CATEGORY && (icon.is_empty() || views::CATEGORY_ICONS.contains(&icon.as_str())),
        }
    }
}

async fn category(State(app): Shared, headers: HeaderMap, Json(body): Json<CategoryChange>) -> Response {
    if !is_own_request(&headers) || !body.is_valid() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match body {
        CategoryChange::Create { name } => app.api.create_category(name.trim()).await,
        CategoryChange::Rename { id, name } => app.api.rename_category(id, name.trim()).await,
        CategoryChange::Move { id, position } => app.api.move_category(id, position).await,
        CategoryChange::Delete { id } => app.api.delete_category(id).await,
        CategoryChange::Assign { manga, id, on } => app.api.assign_category(manga, id, on).await,
        CategoryChange::Icon { id, icon } => app.api.set_category_icon(id, &icon).await,
    };
    app.forget();
    outcome(result)
}

#[derive(Deserialize)]
struct Search {
    #[serde(default)]
    q: String,
    /// Show everything the source returned, not only exact matches.
    #[serde(default, deserialize_with = "library::flag")]
    loose: bool,
}

async fn browse_home(State(app): Shared, settings: Settings, Query(search): Query<Search>) -> Result<Response, Failure> {
    let (sources, panel) = tokio::join!(app.source_list(), extension_panel_html(&app));
    Ok(views_browse::home(&sources?, panel, search.q.trim(), search.loose, &app.frame(settings).await).into_response())
}

/// Source updates and extensions that no longer get any. Never holds Browse up: on trouble it is left out.
async fn extension_panel_html(app: &App) -> Option<maud::Markup> {
    let (installed, cards) = tokio::try_join!(app.api.extensions(), app.cards()).ok()?;
    Some(views_browse::extensions(&installed, &cards, &app.source_updates.states(), app.source_updates.last_look(), app.source_updates.is_busy()))
}

async fn extension_panel(State(app): Shared) -> Response {
    extension_panel_html(&app).await.unwrap_or_default().into_response()
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum ExtensionChange {
    /// Ask the stores for new versions.
    Look,
    /// Update these, or every one that has an update.
    Update { ids: Option<Vec<String>> },
}

async fn change_extensions(State(app): Shared, headers: HeaderMap, Json(body): Json<ExtensionChange>) -> Response {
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
struct BrowseQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    listed: browse::Listed,
    page: Option<u32>,
    #[serde(default, deserialize_with = "library::flag")]
    loose: bool,
}

#[derive(Deserialize)]
struct PartQuery {
    #[serde(default)]
    q: String,
    #[serde(default, deserialize_with = "library::flag")]
    loose: bool,
    #[serde(rename = "move")]
    moving: Option<i64>,
}

async fn browse_source(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<String>,
    Query(query): Query<BrowseQuery>,
    Query(parameters): Query<HashMap<String, String>>,
) -> Result<Response, Failure> {
    let source = app.source(&id).await?;
    let request = browse::Request {
        source: id,
        listed: query.listed,
        search: query.q.trim().into(),
        filters: filters::from_query(&parameters),
        page: query.page.unwrap_or(1).max(1),
    };
    let listing = app.results.get(&app.api, request.clone()).await;
    if let Err(cause) = &listing {
        eprintln!("source {}: {cause}", source.display_name);
    }
    let cards = app.cards().await?;
    let exact = (!query.loose && !request.search.is_empty()).then_some(request.search.as_str());
    let shown = listing.as_ref().map(|l| browse::show(&l.mangas, exact, &cards)).unwrap_or_default();
    let found = listing.as_ref().ok().map(|l| (l, &shown));
    Ok(views_browse::source(&source, &request, found, query.loose, &app.frame(settings).await).into_response())
}

async fn browse_part(
    State(app): Shared,
    Path(id): Path<String>,
    Query(search): Query<PartQuery>,
) -> Result<Response, Failure> {
    let (source, text) = (app.source(&id).await?, search.q.trim().to_string());
    let request = browse::Request { source: id, listed: browse::Listed::Popular, search: text.clone(), filters: Default::default(), page: 1 };
    let listing = app.results.get(&app.api, request).await?;
    let cards = app.cards().await?;
    let shown = browse::show(&listing.mangas, (!search.loose).then_some(text.as_str()), &cards);
    let html = views_browse::part(&source, &text, search.loose, &shown, search.moving);
    Ok(([("x-hidden", shown.hidden.to_string())], html).into_response())
}

async fn browse_filters(
    State(app): Shared,
    Path(id): Path<String>,
    Query(parameters): Query<HashMap<String, String>>,
) -> Result<Response, Failure> {
    let known = app.filters.lock().unwrap().get(&id).cloned();
    let list = match known {
        Some(list) => list,
        None => {
            let list = app.api.filters(&id).await?;
            app.filters.lock().unwrap().insert(id, list.clone());
            list
        }
    };
    Ok(filters::form(&list, &filters::from_query(&parameters)).into_response())
}

#[derive(Deserialize)]
struct ReadQuery {
    #[serde(default)]
    from: usize,
}

async fn history(State(app): Shared, settings: Settings, Query(query): Query<ReadQuery>) -> Result<Response, Failure> {
    app.settle().await;
    let (chapters, older) = app.api.history(query.from.min(1_000_000)).await?;
    let now = jiff::Zoned::now();
    let days = updates::by_day(chapters, now.time_zone(), now.date());
    Ok(views_lists::history(&days, older, &app.frame(settings).await).into_response())
}

#[derive(Deserialize)]
struct Deep {
    #[serde(default, deserialize_with = "library::flag")]
    deep: bool,
}

/// "ok" while Mangarove answers. With `?deep=1` Suwayomi must answer too: restarting Mangarove
/// does not help when Suwayomi is down, so that is a separate question.
async fn healthz(State(app): Shared, Query(query): Query<Deep>) -> Response {
    if !query.deep {
        return "ok".into_response();
    }
    match tokio::time::timeout(Duration::from_secs(5), app.api.version()).await {
        Ok(Ok(_)) => "ok".into_response(),
        Ok(Err(cause)) => (StatusCode::SERVICE_UNAVAILABLE, format!("Suwayomi: {cause}")).into_response(),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "Suwayomi: no answer within 5 s").into_response(),
    }
}

/// For an old address of the site: the proxy sends page loads here as `/moved/<path>`. Devices
/// first send progress they still hold for the old address, then go on to the same page at
/// `PUBLIC_URL`. Only ever leads there, so it cannot send anyone elsewhere.
async fn moved(State(app): Shared, path: Option<Path<String>>, RawQuery(query): RawQuery) -> Response {
    if app.public_url.is_empty() {
        return Redirect::to("/").into_response();
    }
    let path = path.map(|Path(path)| path).unwrap_or_default();
    let query = query.map(|q| format!("?{q}")).unwrap_or_default();
    views::moved(&format!("{}/{}{query}", app.public_url, path.trim_start_matches('/'))).into_response()
}

async fn offline(State(app): Shared, settings: Settings) -> Response {
    views_lists::device(&app.frame(settings).await).into_response()
}

async fn service_worker() -> Response {
    ([(header::CONTENT_TYPE, "text/javascript")], views::service_worker()).into_response()
}

async fn automation_page(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (config, categories) = (app.automation.config().await, app.category_list().await?);
    let has_telegram = app.automation.has_telegram();
    Ok(views_lists::automation(&config, &categories, has_telegram, &app.frame(settings).await).into_response())
}

async fn configure_automation(State(app): Shared, headers: HeaderMap, Json(config): Json<automation::Config>) -> Response {
    if !is_own_request(&headers) || !config.is_valid() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(app.automation.configure(config).await)
}

async fn test_message(State(app): Shared, headers: HeaderMap) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(app.automation.send("Mangarove can reach you here. New chapters will be listed in this chat.").await)
}

async fn bookmarks(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    app.settle().await;
    let days = updates::by_title(app.api.bookmarks().await?);
    Ok(views_lists::bookmarks(&days, &app.frame(settings).await).into_response())
}

async fn move_search(
    State(app): Shared,
    settings: Settings,
    Path(id): Path<i64>,
    Query(search): Query<Search>,
) -> Result<Response, Failure> {
    let (manga, mut sources) = tokio::try_join!(app.api.manga(id), app.source_list())?;
    if let Some(current) = &manga.source {
        sources.retain(|source| source.display_name != current.display_name);
    }
    let text = if search.q.trim().is_empty() { manga.title.clone() } else { search.q.trim().into() };
    Ok(views_lists::move_search(&manga, &text, search.loose, &sources, &app.frame(settings).await).into_response())
}

/// Both titles, with the chapters of the new one loaded.
async fn move_pair(app: &App, old: i64, new: i64) -> Result<(suwayomi::Manga, suwayomi::Manga), String> {
    if old == new {
        return Err("A title cannot be moved to itself".into());
    }
    let (from, mut to) = tokio::try_join!(app.api.manga(old), app.api.manga(new))?;
    if to.chapters.nodes.is_empty() {
        // Without chapters the page explains that this one cannot be used.
        match app.api.refresh(new).await {
            Ok(()) => to = app.api.manga(new).await?,
            Err(cause) => eprintln!("chapters of {new}: {cause}"),
        }
    }
    Ok((from, to))
}

async fn move_confirm(State(app): Shared, settings: Settings, Path((old, new)): Path<(i64, i64)>) -> Result<Response, Failure> {
    let (from, to) = move_pair(&app, old, new).await?;
    let plan = migrate::plan(&from.chapters.nodes, &to.chapters.nodes);
    Ok(views_lists::move_confirm(&from, &to, &plan, &app.frame(settings).await).into_response())
}

#[derive(Deserialize)]
struct MoveBody {
    from: i64,
    to: i64,
}

async fn move_manga(State(app): Shared, headers: HeaderMap, Json(body): Json<MoveBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match move_pair(&app, body.from, body.to).await {
        Ok((_, to)) if to.chapters.nodes.is_empty() => Err("The new source has no chapters".into()),
        Ok((from, to)) => migrate::run(&app.api, &from, &to).await,
        Err(cause) => Err(cause),
    };
    app.forget();
    app.updates.forget();
    outcome(result)
}

async fn source_icon(State(app): Shared, Path(id): Path<String>) -> Response {
    match app.api.source_icon(&id).await {
        Ok((mime, bytes)) => picture(&mime, PAGE_CACHE, bytes.into()),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum MangaAction {
    Add,
    Remove,
    Refresh,
}

#[derive(Deserialize)]
struct MangaChange {
    id: i64,
    action: MangaAction,
}

async fn change_manga(State(app): Shared, headers: HeaderMap, Json(body): Json<MangaChange>) -> Response {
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

async fn about(State(app): Shared, settings: Settings) -> Response {
    let (version, frame) = tokio::join!(app.api.version(), app.frame(settings));
    views::about_facts(version.as_deref().ok(), &frame).into_response()
}

async fn downloads(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (queue, stored) = tokio::try_join!(app.api.downloads(), app.api.stored())?;
    let shelf = prune::summary(&stored);
    Ok(views::downloads(&queue, &shelf, &app.frame(settings).await).into_response())
}

#[derive(Deserialize)]
struct PruneBody {
    /// One title, or all of them.
    manga: Option<i64>,
    #[serde(default)]
    all: bool,
}

/// Deletes downloaded chapters to free space: the read ones, or all of them.
async fn prune_downloads(State(app): Shared, headers: HeaderMap, Json(body): Json<PruneBody>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match app.api.stored().await {
        Ok(stored) => {
            let ids = prune::chosen(&stored, body.manga, body.all);
            if ids.is_empty() { Ok(()) } else { app.api.delete_downloads(&ids).await }
        }
        Err(cause) => Err(cause),
    };
    app.forget();
    outcome(result)
}

async fn download_list(State(app): Shared) -> Result<Response, Failure> {
    Ok(views::download_list(&app.api.downloads().await?).into_response())
}

#[derive(Deserialize)]
struct ImageQuery {
    /// Chapter id: page URLs use the position, which moves when a source inserts a chapter.
    c: i64,
    #[serde(default)]
    q: quality::Quality,
}

async fn image(
    State(app): Shared,
    Path((manga, order, page)): Path<(i64, i64, usize)>,
    Query(query): Query<ImageQuery>,
) -> Response {
    match app.pages.fetch(query.c, manga, order, page).await {
        Ok((mime, bytes)) => match app.pages.shrink(bytes.clone(), query.q).await {
            Some(small) => picture("image/jpeg", PAGE_CACHE, small.into()),
            None => picture(&mime, PAGE_CACHE, bytes.into()),
        },
        Err(cause) => {
            eprintln!("page {manga}/{order}/{page}: {cause}");
            StatusCode::BAD_GATEWAY.into_response()
        }
    }
}

async fn cover(State(app): Shared, Path(id): Path<i64>) -> Response {
    match app.covers.get(&app.api, id).await {
        Ok((mime, bytes)) => picture(&mime, "private, max-age=86400", bytes.into()),
        Err(cause) => {
            eprintln!("cover {id}: {cause}");
            StatusCode::NOT_FOUND.into_response()
        }
    }
}

fn picture(mime: &str, cache: &'static str, body: Body) -> Response {
    // Sources are untrusted: never serve anything but an image from this origin.
    let mime = if mime.starts_with("image/") && !mime.contains("svg") { mime } else { "application/octet-stream" };
    ([(header::CONTENT_TYPE, mime.to_string()), (header::CACHE_CONTROL, cache.to_string())], body).into_response()
}

/// Other sites cannot send this header, so it stops cross-site requests. Chapters kept on a
/// device before the rename still have scripts that send the old name.
fn is_own_request(headers: &HeaderMap) -> bool {
    headers.contains_key("x-mangarove") || headers.contains_key("x-yomu")
}

fn outcome(result: Result<(), String>) -> Response {
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(cause) => {
            eprintln!("action: {cause}");
            StatusCode::BAD_GATEWAY.into_response()
        }
    }
}

#[derive(Deserialize)]
struct Made {
    /// The `data-made` time of a page, in ms.
    made: u64,
}

/// Whether a page misses progress saved after it was made: "1" or "0". A page asks when it
/// opened right after reading, as the last progress can reach the server after the page did.
async fn stale(State(app): Shared, Query(page): Query<Made>) -> &'static str {
    if app.saving.is_stale(page.made).await { "1" } else { "0" }
}

#[derive(Deserialize)]
struct Progress {
    id: i64,
    page: i64,
    read: bool,
}

async fn progress(State(app): Shared, headers: HeaderMap, Json(body): Json<Progress>) -> Response {
    if !is_own_request(&headers) || body.page < 0 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = {
        let _turn = app.saving.start();
        let result = app.api.save_progress(body.id, body.page, body.read).await;
        app.forget();
        if result.is_ok() {
            app.saving.mark_changed();
        }
        result
    };
    if body.read && result.is_ok() {
        app.mark_updates(&[body.id], true);
    }
    if result.is_ok() && (body.read || app.is_new_chapter(body.id)) {
        tokio::spawn(async move {
            if let Err(cause) = app.automation.reading(&app, body.id, body.read).await {
                eprintln!("automatic downloads: {cause}");
            }
        });
    }
    outcome(result)
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Read,
    Unread,
    Bookmark,
    Unbookmark,
    Download,
    Cancel,
    Delete,
}

#[derive(Deserialize)]
struct Change {
    ids: Vec<i64>,
    action: Action,
}

async fn chapters(State(app): Shared, headers: HeaderMap, Json(body): Json<Change>) -> Response {
    if !is_own_request(&headers) || body.ids.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let ids = &body.ids;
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
    if result.is_ok() {
        app.saving.mark_changed();
    }
    app.forget();
    outcome(result)
}

async fn asset(Path(name): Path<String>) -> Response {
    let binary = match name.as_str() {
        "m-plus-2.woff2" => Some(("font/woff2", views::FONT)),
        "icon-180.png" => Some(("image/png", views::ICON_180)),
        "icon-192.png" => Some(("image/png", views::ICON_192)),
        "icon-512.png" => Some(("image/png", views::ICON_512)),
        _ => None,
    };
    if let Some((mime, bytes)) = binary {
        return ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, FOREVER)], bytes).into_response();
    }
    let (mime, body) = match name.as_str() {
        "app.css" => ("text/css", views::CSS),
        "app.js" => ("text/javascript", views::APP_JS),
        "offline.js" => ("text/javascript", views::OFFLINE_JS),
        "nav.js" => ("text/javascript", views::NAV_JS),
        "reader.js" => ("text/javascript", views::READER_JS),
        "manifest.json" => ("application/manifest+json", views::MANIFEST),
        "icon.svg" => ("image/svg+xml", views::ICON),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, FOREVER)], body).into_response()
}

/// Pause between preloaded pages, to stay polite to the sources.
pub const WARM_PAUSE: Duration = Duration::from_millis(60);
