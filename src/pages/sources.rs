//! Finding, adding and managing sources: the extensions that hold them, the repositories those
//! come from, and the settings of each source. Everything here is kept in Suwayomi.
use crate::app::*;
use crate::extensions::{self, Kept, Language, PER_PAGE, Wanted};
use crate::library::encode;
use crate::locked::Locked;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::{collections::HashMap, sync::Arc};

/// Remembers on this device whether extensions with a content warning are left out.
const WARN_COOKIE: &str = "mangarove_sourcewarn";
/// Suwayomi's own page can limit Browse to these languages (a JSON list; empty: all).
const BROWSE_LANGUAGES: &str = "webUI_browseLanguages";
/// The list to add from is asked for again after this long.
const LOOK_AFTER: i64 = 6 * 3600;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/sources", get(installed_page))
        .route("/sources/add", get(add_page))
        .route("/sources/repos", get(repos_page))
        .route("/sources/s/{id}", get(settings_page))
        .route("/extension-icon/{pkg}", get(extension_icon))
        .route("/api/sources/install", post(install))
        .route("/api/sources/languages", post(choose_languages))
        .route("/api/sources/enable", post(enable))
        .route("/api/sources/remove", post(remove))
        .route("/api/sources/preference", post(change_preference))
        .route("/api/sources/repos", post(change_repos))
}

/// A refusal with its reason, which the page shows as it is.
fn refuse(status: StatusCode, reason: impl Into<String>) -> Response {
    let mut reason: String = reason.into();
    eprintln!("sources: {reason}");
    // Suwayomi can answer with a whole Java stack.
    if reason.chars().count() > 300 {
        reason = reason.chars().take(300).collect::<String>() + "…";
    }
    (status, [(header::CONTENT_TYPE, "text/plain; charset=utf-8")], reason).into_response()
}

/// Lists, filters and results can all change with an extension.
fn forget_sources(app: &App) {
    app.sources.forget();
    app.filters.locked().clear();
    app.results.clear();
    app.forget();
}

async fn languages_in_use(app: &App, installed: &[SourceOf]) -> Vec<String> {
    let chosen = app.sources.get(&app.api, |api| async move { api.sources().await }).await.map(|(_, l)| l).unwrap_or_default();
    extensions::languages_in_use(installed, &chosen)
}

/// When Suwayomi's own page limits Browse to some languages, a source chosen here belongs in it,
/// or it would not show up.
async fn show_languages(app: &App, languages: &[String]) {
    let Ok(Some(text)) = app.api.global_meta(BROWSE_LANGUAGES).await else { return };
    let Ok(mut chosen) = serde_json::from_str::<Vec<String>>(&text) else { return };
    let before = chosen.len();
    if before == 0 {
        return;
    }
    for language in languages {
        if !chosen.contains(language) {
            chosen.push(language.clone());
        }
    }
    if chosen.len() > before
        && let Err(cause) = app.api.set_global_meta(BROWSE_LANGUAGES, &serde_json::to_string(&chosen).unwrap_or_default()).await
    {
        eprintln!("browse languages: {cause}");
    }
}

/// A value for an address's query; package names stay readable.
fn query_value(text: &str) -> String {
    form_urlencoded::byte_serialize(text.as_bytes()).collect()
}

fn manage_address(pkg: &str) -> String {
    format!("/sources?open={}#ext-{pkg}", query_value(pkg))
}

/* ---- installed ---- */

#[derive(Deserialize)]
pub struct InstalledQuery {
    /// The extension to show unfolded.
    #[serde(default)]
    open: String,
}

pub async fn installed_page(State(app): Shared, settings: Settings, Query(query): Query<InstalledQuery>) -> Result<Response, Failure> {
    let (offered, sources, cards) = tokio::try_join!(app.api.offered(), app.api.installed_sources(), app.cards())?;
    // Only for the names of repositories: without them their addresses are shown.
    let stores = app.api.stores().await.unwrap_or_default();
    let installed: Vec<&Offered> = offered.iter().filter(|e| e.is_installed).collect();
    Ok(installed_view(&installed, &sources, &stores, &cards, &query.open, &app.frame(settings).await).into_response())
}

fn tabs(current: &str) -> Html {
    html! {
        nav class="-ml-1 mt-3 flex gap-1 overflow-x-auto" aria-label=(tr!("sources-title")) {
            @for (key, label, address) in [("installed", tr!("sources-tab-installed"), "/sources"), ("add", tr!("sources-add"), "/sources/add"), ("repos", tr!("sources-repos"), "/sources/repos")] {
                a class=(CHIP) href=(address) aria-current=[(key == current).then_some("page")] { (label) }
            }
        }
    }
}

fn heading(current: &str) -> Html {
    html! {
        a class={ (BUTTON) " -ml-3" } href="/browse" data-back { (icon!("arrow-left")) (tr!("browse-title")) }
        h1 class="text-2xl font-bold tracking-tight" { (tr!("sources-title")) }
        (tabs(current))
    }
}

fn extension_icon_img(pkg: &str) -> Html {
    html! { img src={ "/extension-icon/" (encode(pkg)) } alt="" width="32" height="32" loading="lazy" class="size-8 shrink-0 rounded"; }
}

/// Where an extension came from: the repository's name, or its address.
fn origin(extension: &Offered, stores: &[Store]) -> Option<String> {
    let address = extension.store_index_url.as_deref().filter(|a| !a.is_empty())?;
    Some(
        stores
            .iter()
            .find(|s| s.index_url == address)
            .map(|s| s.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| extensions::repo_label(address)),
    )
}

fn titles_text(count: usize) -> String {
    tr!("sources-titles", count = count)
}

pub fn installed_view(installed: &[&Offered], sources: &[SourceOf], stores: &[Store], cards: &[Card], open: &str, frame: &Frame) -> Html {
    let titles_of_source = |id: &str| cards.iter().filter(|c| c.source.as_ref().is_some_and(|s| s.id == id)).count();
    let mut shown: Vec<(&Offered, usize)> = installed.iter().map(|e| (*e, extensions::titles_of(cards, &e.pkg_name).len())).collect();
    shown.sort_by_cached_key(|(e, titles)| (std::cmp::Reverse(*titles), e.name.to_lowercase()));
    layout(
        &tr!("sources-title"),
        Place::Browse,
        frame,
        &Default::default(),
        &["extensions.js"],
        html! {
            main class="max-w-3xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                (heading("installed"))
                @if shown.is_empty() {
                    div class=(EMPTY) {
                        p class="mb-4" { (tr!("sources-no-extensions")) }
                        a class=(PRIMARY) href="/sources/add" { (icon!("plus-lg")) (tr!("sources-add")) }
                    }
                } @else {
                    p class="mt-3 text-sm text-muted" { (tr!("sources-installed-text")) }
                    ul id="installed" class="mt-2" {
                        @for (extension, titles) in &shown {
                            @let own: Vec<&SourceOf> = sources.iter().filter(|s| s.pkg() == Some(extension.pkg_name.as_str())).collect();
                            li id={ "ext-" (extension.pkg_name) } data-pkg=(extension.pkg_name) class="border-b border-line py-3" {
                                div class="flex items-center gap-3" {
                                    (extension_icon_img(&extension.pkg_name))
                                    div class="min-w-0 flex-1" {
                                        p class="truncate font-medium" { (extension.name) span class="text-sm font-normal text-muted" { " " (extension.version_name) } }
                                        p class="text-xs text-muted" {
                                            (extensions::language_name(&extension.lang)) " · " (titles_text(*titles))
                                            @if let Some(from) = origin(extension, stores) { " · " (tr!("sources-from", repo = from)) }
                                        }
                                        @if extension.is_obsolete { p class="text-xs text-highlight" { (tr!("sources-obsolete")) } }
                                    }
                                }
                                details class="mt-1 pl-11" open[open == extension.pkg_name] {
                                    summary class="flex min-h-11 cursor-pointer items-center text-sm text-muted hover:text-fg" {
                                        (tr!("sources-own", count = own.len()))
                                    }
                                    ul {
                                        @for source in &own {
                                            li class="flex min-h-11 flex-wrap items-center gap-x-2" data-source=(source.info.id) {
                                                label class="flex min-h-11 min-w-0 flex-1 basis-48 cursor-pointer items-center gap-3" {
                                                    input type="checkbox" class="size-5 accent-brand" autocomplete="off" data-source-enable=(source.info.id) checked[source.info.is_enabled()]
                                                        aria-label=(tr!("sources-switch-on", source = &source.info.display_name));
                                                    span class="min-w-0 truncate" {
                                                        (source.info.display_name)
                                                        span class="text-sm text-muted" { " " (extensions::language_name(&source.info.lang)) }
                                                    }
                                                    @let count = titles_of_source(&source.info.id);
                                                    @if count > 0 && own.len() > 1 { span class="text-xs text-muted" { (count) } }
                                                }
                                                @if source.is_configurable {
                                                    a class=(BUTTON) href={ "/sources/s/" (source.info.id) } { (icon!("sliders")) (tr!("sources-settings")) }
                                                }
                                                @if source.info.is_enabled() {
                                                    a class=(BUTTON) href={ "/browse/" (source.info.id) } { (icon!("compass")) (tr!("sources-browse")) }
                                                }
                                            }
                                        }
                                    }
                                    div class="mt-1" {
                                        button class=(BUTTON) data-ext-remove="" data-titles=(titles) data-name=(extension.name) { (icon!("trash3")) (tr!("sources-remove")) }
                                    }
                                    div data-remove-warning hidden role="alert" class="mt-2 rounded-md bg-surface p-3 text-sm" {
                                        p { (tr_html!("sources-remove-warning", titles = html! { b { (tr!("sources-titles-short", count = *titles)) } }; extension = &extension.name)) }
                                        div class="mt-3 flex flex-wrap gap-2" {
                                            a class=(PRIMARY) href={ "/move?extension=" (query_value(&extension.pkg_name)) } { (icon!("shuffle")) (tr!("sources-move-first")) }
                                            button class=(BUTTON) data-ext-remove-anyway="" { (icon!("trash3")) (tr!("sources-remove-anyway")) }
                                            button class=(BUTTON) data-remove-cancel="" { (icon!("x-lg")) (tr!("sources-cancel")) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

/* ---- adding ---- */

#[derive(Deserialize, Default)]
pub struct AddQuery {
    #[serde(default)]
    q: String,
    /// Empty: the languages in use; "all"; or one code.
    #[serde(default)]
    lang: String,
    /// Empty, "installed" or "not".
    #[serde(default)]
    show: String,
    /// "hide" or "show" extensions with a content warning; remembered.
    warn: Option<String>,
    page: Option<usize>,
}

impl AddQuery {
    fn wanted(&self, hide_warned: bool) -> Wanted {
        Wanted {
            search: self.q.trim().to_string(),
            language: match self.lang.as_str() {
                "" => Language::InUse,
                "all" => Language::All,
                code => Language::One(code.to_string()),
            },
            kept: match self.show.as_str() {
                "installed" => Kept::Installed,
                "not" => Kept::NotInstalled,
                _ => Kept::Either,
            },
            hide_warned,
        }
    }

    /// This list with some of its choices changed.
    fn address(&self, hide_warned: bool, page: usize) -> String {
        let mut query = form_urlencoded::Serializer::new(String::new());
        for (name, value) in [("q", self.q.trim()), ("lang", &self.lang), ("show", &self.show)] {
            if !value.is_empty() {
                query.append_pair(name, value);
            }
        }
        query.append_pair("warn", if hide_warned { "hide" } else { "show" });
        if page > 1 {
            query.append_pair("page", &page.to_string());
        }
        format!("/sources/add?{}", query.finish())
    }
}

fn remembered_warn(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|c| c.trim().strip_prefix(&format!("{WARN_COOKIE}=")).map(str::to_string))
}

pub async fn add_page(
    State(app): Shared,
    settings: Settings,
    headers: HeaderMap,
    Query(query): Query<AddQuery>,
) -> Result<Response, Failure> {
    let warn = query.warn.clone().or_else(|| remembered_warn(&headers)).unwrap_or_default();
    let hide_warned = warn == "hide";
    let stores = app.api.stores().await?;
    let frame = app.frame(settings).await;
    if stores.is_empty() {
        return Ok(add_view(&query, None, &frame).into_response());
    }
    // Suwayomi only knows what the repositories offer once it has asked them.
    let now = jiff::Timestamp::now().as_second();
    // Asked in the background: the page shows at once and fills in when they answer.
    let look_failed = match app.source_updates.last_look().is_none_or(|at| now - at > LOOK_AFTER) {
        false => None,
        true => {
            let last = app.work.shown().into_iter().rev().find(|t| t.kind == crate::work::Kind::Look);
            match last {
                Some(task) if task.is_running() => return Ok(look_page(&frame, task.id).into_response()),
                Some(task) => task.failed.first().cloned(),
                None => {
                    return Ok(
                        look_page(&frame, crate::work::Work::start(&app, crate::work::Kind::Look, vec![], String::new())).into_response()
                    );
                }
            }
        }
    };
    let (offered, installed) = tokio::try_join!(app.api.offered(), app.api.installed_sources())?;
    let in_use = languages_in_use(&app, &installed).await;
    let list = AddList { offered: &offered, stores: &stores, in_use: &in_use, hide_warned, look_failed: look_failed.as_deref() };
    let page = add_view(&query, Some(list), &frame);
    let cookie = format!("{WARN_COOKIE}={}; Path=/; Max-Age=31536000; SameSite=Lax", if hide_warned { "hide" } else { "show" });
    Ok(([(header::SET_COOKIE, cookie)], page).into_response())
}

fn look_page(frame: &Frame, task: u64) -> maud::Html {
    crate::pages::work::waiting_page(&tr!("sources-add"), Place::Browse, frame, task, &tr!("work-looking"), None)
}

/// What the list to add from is made of; None when there is no repository yet.
pub struct AddList<'a> {
    pub offered: &'a [Offered],
    pub stores: &'a [Store],
    pub in_use: &'a [String],
    pub hide_warned: bool,
    pub look_failed: Option<&'a str>,
}

fn add_view(query: &AddQuery, list: Option<AddList>, frame: &Frame) -> Html {
    layout(
        &tr!("sources-add"),
        Place::Browse,
        frame,
        &Default::default(),
        &["extensions.js"],
        html! {
            main class="max-w-3xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                (heading("add"))
                @match list {
                    None => {
                        section id="no-repos" class="mt-6 max-w-md" {
                            h2 class="text-lg font-bold" { (tr!("sources-need-repo")) }
                            p class="mt-2 text-muted" { (tr!("sources-need-repo-text")) }
                            a class={ (PRIMARY) " mt-4" } href="/sources/repos" { (icon!("plus-lg")) (tr!("sources-add-repo")) }
                        }
                    }
                    Some(list) => { (offered_list(query, &list)) }
                }
            }
        },
    )
}

fn offered_list(query: &AddQuery, list: &AddList) -> Html {
    let wanted = query.wanted(list.hide_warned);
    let found = extensions::find(list.offered, &wanted, list.in_use);
    let left_out = match list.hide_warned {
        true => extensions::find(list.offered, &Wanted { hide_warned: false, ..wanted.clone() }, list.in_use).len() - found.len(),
        false => 0,
    };
    let pages = found.len().div_ceil(PER_PAGE).max(1);
    let page = query.page.unwrap_or(1).clamp(1, pages);
    let in_use_names: Vec<String> = list.in_use.iter().map(|l| extensions::language_name(l)).collect();
    html! {
        form id="find-sources" action="/sources/add" role="search" class="mt-4 flex flex-wrap gap-2" {
            input name="q" type="search" autocomplete="off" aria-label=(tr!("sources-search")) placeholder=(tr!("sources-search")) value=(query.q) class={ (FIELD) " min-w-0 flex-1 basis-56" };
            select name="lang" class=(MENU) aria-label=(tr!("sources-language")) autocomplete="off" {
                option value="" selected[query.lang.is_empty()] {
                    @if in_use_names.is_empty() { (tr!("sources-languages-in-use")) } @else { (tr!("sources-languages-in-use-list", languages = in_use_names.join(", "))) }
                }
                option value="all" selected[query.lang == "all"] { (tr!("sources-all-languages")) }
                @for (code, count) in extensions::languages(list.offered) {
                    option value=(code) selected[query.lang == code] { (extensions::language_name(&code)) " (" (count) ")" }
                }
            }
            select name="show" class=(MENU) aria-label=(tr!("sources-show-either")) autocomplete="off" {
                option value="" selected[query.show.is_empty()] { (tr!("sources-show-either")) }
                option value="installed" selected[query.show == "installed"] { (tr!("sources-show-installed")) }
                option value="not" selected[query.show == "not"] { (tr!("sources-show-not-installed")) }
            }
            input type="hidden" name="warn" value=(if list.hide_warned { "hide" } else { "show" });
            button class=(PRIMARY) aria-label=(tr!("browse-search")) { (icon!("search")) }
        }
        div class="mt-3 flex flex-wrap items-center gap-2 text-sm text-muted" {
            p id="found-count" role="status" class="min-w-0 flex-1 basis-48" {
                @if left_out > 0 { (tr!("sources-found-left-out", count = found.len(), left = left_out)) } @else { (tr!("sources-found", count = found.len())) }
            }
            (toggle(icon!("eye-slash"), &tr!("sources-hide-warned"), list.hide_warned, query.address(!list.hide_warned, 1)))
        }
        @if let Some(cause) = list.look_failed {
            p class="mt-2 text-sm text-highlight" role="status" { (tr!("sources-look-failed", cause = crate::failure::short(cause))) }
        }
        @if found.is_empty() {
            p class=(EMPTY) {
                @if list.offered.is_empty() { (tr!("sources-nothing-offered")) }
                @else { (tr!("sources-nothing-fits")) }
            }
        }
        ul id="offered" class="mt-2" {
            @for extension in found.iter().skip((page - 1) * PER_PAGE).take(PER_PAGE) {
                (offered_row(extension, list.stores))
            }
        }
        @if pages > 1 {
            nav aria-label=(tr!("browse-pages")) class="flex items-center justify-center gap-2 pt-6" {
                @if page > 1 { a class=(BUTTON) href=(query.address(list.hide_warned, page - 1)) { (icon!("arrow-left")) (tr!("browse-previous")) } }
                span class="px-2 text-sm tabular-nums text-muted" { (tr!("sources-page", page = page, pages = pages)) }
                @if page < pages { a class=(BUTTON) href=(query.address(list.hide_warned, page + 1)) { (tr!("browse-next")) (icon!("arrow-right")) } }
            }
        }
    }
}

fn offered_row(extension: &Offered, stores: &[Store]) -> Html {
    html! {
        li class="flex flex-wrap items-center gap-x-3 gap-y-1 border-b border-line py-2" data-pkg=(extension.pkg_name) {
            (extension_icon_img(&extension.pkg_name))
            div class="min-w-0 flex-1 basis-40" {
                p class="font-medium" {
                    (extension.name)
                    @if extension.is_warned() {
                        span class="ml-2 inline-block rounded bg-raised px-1.5 text-xs font-normal text-highlight"
                            title=(if extension.content_warning == "NSFW" { tr!("sources-warning-adults") } else { tr!("sources-warning-some-adults") }) { (tr!("sources-warning")) }
                    }
                }
                p class="text-xs text-muted" {
                    (extensions::language_name(&extension.lang)) " · " (extension.version_name)
                    @if let Some(from) = origin(extension, stores) { " · " (tr!("sources-from", repo = from)) }
                }
            }
            div class="ext-action flex items-center gap-2" {
                @if extension.is_installed {
                    span class="text-sm text-muted" { (tr!("sources-installed")) }
                    a class=(BUTTON) href=(manage_address(&extension.pkg_name)) { (icon!("gear")) (tr!("sources-manage")) }
                } @else {
                    button class=(PRIMARY) data-ext-install=(extension.pkg_name) { (icon!("cloud-download")) span { (tr!("sources-install")) } }
                }
            }
            div class="ext-result basis-full" hidden aria-live="polite" {}
        }
    }
}

#[derive(Deserialize)]
pub struct Install {
    pkg: String,
}

/// Installs one extension. Answers with what comes next: a choice of languages when it holds
/// sources in many, else the ways to open it.
pub async fn install(State(app): Shared, headers: HeaderMap, Json(body): Json<Install>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    // The languages in use before this extension adds its own.
    let before = match app.api.installed_sources().await {
        Ok(sources) => sources,
        Err(cause) => return refuse(StatusCode::BAD_GATEWAY, cause),
    };
    let in_use = languages_in_use(&app, &before).await;
    if let Err(cause) = app.api.install_extension(&body.pkg).await {
        return refuse(StatusCode::BAD_GATEWAY, tr!("sources-install-failed", cause = crate::failure::short(&cause)));
    }
    forget_sources(&app);
    let after = match app.api.installed_sources().await {
        Ok(sources) => sources,
        Err(cause) => return refuse(StatusCode::BAD_GATEWAY, tr!("sources-install-unread", cause = crate::failure::short(&cause))),
    };
    let new: Vec<&SourceOf> = after.iter().filter(|s| s.pkg() == Some(body.pkg.as_str())).collect();
    if new.len() < 2 {
        if let Some(source) = new.first() {
            show_languages(&app, std::slice::from_ref(&source.info.lang)).await;
        }
        return ready(&body.pkg, new.first().copied()).into_response();
    }
    // Only the languages in use stay on until a choice is made, instead of all of them.
    let on = extensions::first_choice(&new, &in_use);
    for source in &new {
        if !on.contains(&source.info.id.as_str())
            && let Err(cause) = app.api.set_source_enabled(&source.info.id, false).await
        {
            eprintln!("switching off {}: {cause}", source.info.id);
        }
    }
    forget_sources(&app);
    languages_form(&body.pkg, &new, &on).into_response()
}

fn languages_form(pkg: &str, sources: &[&SourceOf], on: &[&str]) -> Html {
    html! {
        form data-languages=(pkg) class="mt-2 rounded-md bg-surface p-3 text-sm" {
            p class="font-semibold" { (tr!("sources-languages-question", count = sources.len())) }
            div class="mt-2 grid gap-x-4 sm:grid-cols-2" {
                @for source in sources {
                    label class="flex min-h-11 cursor-pointer items-center gap-3" {
                        input type="checkbox" name="source" value=(source.info.id) checked[on.contains(&source.info.id.as_str())] class="size-5 accent-brand" autocomplete="off";
                        span { (extensions::language_name(&source.info.lang)) span class="text-muted" { " " (source.info.display_name) } }
                    }
                }
            }
            p class="mt-1 text-xs text-muted" { (tr!("sources-languages-others")) }
            p role="alert" hidden class="mt-2 text-highlight" {}
            button class={ (PRIMARY) " mt-3" } { (icon!("check2")) (tr!("sources-switch-on-chosen")) }
        }
    }
}

/// The ways to open a new extension.
fn ready(pkg: &str, source: Option<&SourceOf>) -> Html {
    html! {
        div data-ready=(pkg) class="mt-2 flex flex-wrap items-center gap-2 rounded-md bg-surface p-3 text-sm" {
            p class="flex flex-1 basis-32 items-center gap-2 font-semibold" { (icon!("check2")) (tr!("sources-installed")) }
            @if let Some(source) = source {
                a class=(PRIMARY) href={ "/browse/" (source.info.id) } { (icon!("fire")) (tr!("sources-browse-popular")) }
            }
            a class=(BUTTON) href=(manage_address(pkg)) { (icon!("arrow-right")) (tr!("sources-open")) }
        }
    }
}

#[derive(Deserialize)]
pub struct Languages {
    pkg: String,
    /// The sources to switch on; the extension's others are switched off.
    on: Vec<String>,
}

pub async fn choose_languages(State(app): Shared, headers: HeaderMap, Json(body): Json<Languages>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if body.on.is_empty() {
        return refuse(StatusCode::BAD_REQUEST, tr!("sources-choose-language"));
    }
    let sources = match app.api.installed_sources().await {
        Ok(sources) => sources,
        Err(cause) => return refuse(StatusCode::BAD_GATEWAY, cause),
    };
    let own: Vec<&SourceOf> = sources.iter().filter(|s| s.pkg() == Some(body.pkg.as_str())).collect();
    for source in &own {
        let wanted = body.on.contains(&source.info.id);
        if source.info.is_enabled() != wanted
            && let Err(cause) = app.api.set_source_enabled(&source.info.id, wanted).await
        {
            return refuse(StatusCode::BAD_GATEWAY, tr!("sources-failed", cause = crate::failure::short(&cause)));
        }
    }
    let chosen: Vec<&SourceOf> = own.iter().copied().filter(|s| body.on.contains(&s.info.id)).collect();
    show_languages(&app, &chosen.iter().map(|s| s.info.lang.clone()).collect::<Vec<_>>()).await;
    forget_sources(&app);
    ready(&body.pkg, chosen.first().copied()).into_response()
}

/* ---- managing ---- */

#[derive(Deserialize)]
pub struct Enable {
    source: String,
    on: bool,
}

pub async fn enable(State(app): Shared, headers: HeaderMap, Json(body): Json<Enable>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match app.api.set_source_enabled(&body.source, body.on).await {
        Ok(()) => {
            app.sources.forget();
            StatusCode::NO_CONTENT.into_response()
        }
        Err(cause) => refuse(StatusCode::BAD_GATEWAY, tr!("sources-failed", cause = crate::failure::short(&cause))),
    }
}

#[derive(Deserialize)]
pub struct Remove {
    pkg: String,
    /// Remove it even though titles use it.
    #[serde(default)]
    force: bool,
}

pub async fn remove(State(app): Shared, headers: HeaderMap, Json(body): Json<Remove>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let cards = match app.cards().await {
        Ok(cards) => cards,
        Err(cause) => return refuse(StatusCode::BAD_GATEWAY, cause),
    };
    let titles = extensions::titles_of(&cards, &body.pkg).len();
    if titles > 0 && !body.force {
        return refuse(StatusCode::CONFLICT, tr!("sources-in-use", count = titles));
    }
    match app.api.uninstall_extension(&body.pkg).await {
        Ok(()) => {
            forget_sources(&app);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(cause) => refuse(StatusCode::BAD_GATEWAY, tr!("sources-remove-failed", cause = crate::failure::short(&cause))),
    }
}

/* ---- the settings of a source ---- */

pub async fn settings_page(State(app): Shared, settings: Settings, Path(id): Path<String>) -> Result<Response, Failure> {
    let configured = app.api.configured(&id).await?;
    Ok(settings_view(&configured, &app.frame(settings).await).into_response())
}

pub fn settings_view(configured: &Configured, frame: &Frame) -> Html {
    let source = &configured.source;
    let back = source.pkg().map_or("/sources".to_string(), manage_address);
    let shown: Vec<(usize, &Preference)> =
        configured.preferences.iter().enumerate().filter(|(_, p)| p.visible && !matches!(p.kind, PreferenceKind::Other)).collect();
    layout(
        &source.info.display_name,
        Place::Browse,
        frame,
        &Default::default(),
        &["extensions.js"],
        html! {
            main class="max-w-xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                a class={ (BUTTON) " -ml-3" } href=(back) data-back { (icon!("arrow-left")) (tr!("sources-title")) }
                h1 class="text-2xl font-bold tracking-tight" {
                    (source.info.display_name) span class="text-base font-normal text-muted" { " " (extensions::language_name(&source.info.lang)) }
                }
                p class="mt-1 text-sm text-muted" { (tr!("sources-settings-text")) }
                @if shown.is_empty() {
                    p class=(EMPTY) { (tr!("sources-no-settings")) }
                } @else {
                    form id="source-settings" data-source=(source.info.id) class="mt-5 grid gap-6" {
                        @for (position, preference) in &shown { (preference_field(*position, preference)) }
                    }
                    p id="settings-state" role="status" class="mt-4 min-h-5 text-sm text-muted" {}
                }
            }
        },
    )
}

fn preference_field(position: usize, preference: &Preference) -> Html {
    let title = preference.title.clone().unwrap_or_default();
    let summary = html! { @if let Some(text) = preference.summary.as_deref().filter(|s| !s.is_empty()) { span class="text-xs text-muted" { (text) } } };
    let disabled = !preference.enabled;
    html! {
        @match &preference.kind {
            PreferenceKind::Switch { on, default } | PreferenceKind::CheckBox { on, default } => {
                div data-position=(position) data-kind=(if matches!(preference.kind, PreferenceKind::Switch { .. }) { "switch" } else { "checkbox" }) {
                    label class="flex cursor-pointer items-start gap-3" {
                        input type="checkbox" class="mt-0.5 size-5 shrink-0 accent-brand" autocomplete="off" checked[on.or(*default).unwrap_or(false)] disabled[disabled];
                        span class="grid" { span class="font-medium" { (title) } (summary) }
                    }
                }
            }
            PreferenceKind::Text { value, default } => {
                div data-position=(position) data-kind="text" {
                    label class="grid gap-1" {
                        span class="font-medium" { (title) }
                        input type="text" class={ (FIELD) " w-full" } autocomplete="off" value=(value.clone().or(default.clone()).unwrap_or_default()) disabled[disabled];
                        (summary)
                    }
                }
            }
            PreferenceKind::List { value, default, entries, values } => {
                @let current = value.clone().or(default.clone()).unwrap_or_default();
                div data-position=(position) data-kind="list" {
                    label class="grid gap-1" {
                        span class="font-medium" { (title) }
                        select class={ (MENU) " w-full" } autocomplete="off" disabled[disabled] {
                            @for (entry, value) in entries.iter().zip(values) { option value=(value) selected[*value == current] { (entry) } }
                        }
                        (summary)
                    }
                }
            }
            PreferenceKind::Multi { chosen, default, entries, values } => {
                @let current = chosen.clone().or(default.clone()).unwrap_or_default();
                fieldset data-position=(position) data-kind="multi" disabled[disabled] {
                    legend class="font-medium" { (title) }
                    (summary)
                    div class="mt-1 grid gap-x-4 sm:grid-cols-2" {
                        @for (entry, value) in entries.iter().zip(values) {
                            label class="flex min-h-11 cursor-pointer items-center gap-3" {
                                input type="checkbox" class="size-5 accent-brand" autocomplete="off" value=(value) checked[current.contains(value)]; (entry)
                            }
                        }
                    }
                }
            }
            PreferenceKind::Other => {}
        }
    }
}

#[derive(Deserialize)]
pub struct PreferenceChange {
    source: String,
    position: usize,
    kind: String,
    value: serde_json::Value,
}

/// The change as Suwayomi wants it, or None when kind and value do not go together.
fn change_of(kind: &str, value: serde_json::Value) -> Option<Change> {
    Some(match (kind, value) {
        ("switch", serde_json::Value::Bool(on)) => Change::Switch(on),
        ("checkbox", serde_json::Value::Bool(on)) => Change::CheckBox(on),
        ("text", serde_json::Value::String(text)) => Change::Text(text),
        ("list", serde_json::Value::String(value)) => Change::List(value),
        ("multi", serde_json::Value::Array(values)) => {
            Change::Multi(values.into_iter().map(|v| v.as_str().map(str::to_string)).collect::<Option<Vec<_>>>()?)
        }
        _ => return None,
    })
}

pub async fn change_preference(State(app): Shared, headers: HeaderMap, Json(body): Json<PreferenceChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(change) = change_of(&body.kind, body.value) else { return StatusCode::BAD_REQUEST.into_response() };
    match app.api.set_preference(&body.source, body.position, change).await {
        Ok(()) => {
            // What a source lists can depend on its settings.
            app.filters.locked().remove(&body.source);
            app.results.clear();
            StatusCode::NO_CONTENT.into_response()
        }
        Err(cause) => refuse(StatusCode::BAD_GATEWAY, tr!("sources-not-saved", cause = crate::failure::short(&cause))),
    }
}

pub async fn extension_icon(State(app): Shared, Path(pkg): Path<String>) -> Response {
    match app.api.extension_icon(&pkg).await {
        Ok((mime, bytes)) => picture(&mime, PAGE_CACHE, bytes.into()),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/* ---- repositories ---- */

pub async fn repos_page(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (stores, offered) = tokio::try_join!(app.api.stores(), app.api.offered())?;
    let mut installed: HashMap<&str, usize> = HashMap::new();
    for extension in offered.iter().filter(|e| e.is_installed) {
        *installed.entry(extension.store_index_url.as_deref().unwrap_or_default()).or_default() += 1;
    }
    Ok(repos_view(&stores, &installed, &app.frame(settings).await).into_response())
}

fn warning() -> Html {
    html! {
        p { (tr!("sources-repo-warning")) }
        p class="mt-2" { (tr!("sources-repo-no-suggestions")) }
    }
}

pub fn repos_view(stores: &[Store], installed: &HashMap<&str, usize>, frame: &Frame) -> Html {
    layout(
        &tr!("sources-repos"),
        Place::Browse,
        frame,
        &Default::default(),
        &["extensions.js"],
        html! {
            main class="max-w-3xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                (heading("repos"))
                @if stores.is_empty() {
                    section id="repo-warning" class="mt-4 rounded-md bg-surface p-4 text-sm" {
                        h2 class="mb-2 text-base font-bold" { (tr!("sources-repo-before")) }
                        (warning())
                    }
                } @else {
                    ul id="repos" class="mt-3" {
                        @for store in stores {
                            @let count = installed.get(store.index_url.as_str()).copied().unwrap_or(0);
                            li class="flex min-h-14 items-center gap-3 border-b border-line py-2" {
                                div class="min-w-0 flex-1" {
                                    p class="font-medium" { @if store.name.is_empty() { (extensions::repo_label(&store.index_url)) } @else { (store.name) } }
                                    p class="break-all text-xs text-muted" { (store.index_url) }
                                    p class="text-xs text-muted" {
                                        (tr!("sources-repo-used", count = count))
                                    }
                                }
                                button class=(BUTTON) data-repo-remove=(store.index_url) data-installed=(count) title=(tr!("sources-repo-remove-hint")) { (icon!("trash3")) (tr!("sources-remove")) }
                            }
                        }
                    }
                    details class="mt-3 text-sm" {
                        summary class="flex min-h-11 cursor-pointer items-center text-muted hover:text-fg" { (tr!("sources-repo-what")) }
                        div class="pb-2 text-muted" { (warning()) }
                    }
                }
                form id="repo-add" class="mt-6 grid gap-2" {
                    label for="repo-url" class="text-sm font-semibold" { (tr!("sources-repo-add-label")) }
                    div class="flex gap-2" {
                        input id="repo-url" name="url" type="text" inputmode="url" required autocomplete="off" spellcheck="false" placeholder="https://" class={ (FIELD) " min-w-0 flex-1" };
                        button class=(PRIMARY) { (icon!("plus-lg")) span { (tr!("sources-repo-add")) } }
                    }
                    @if stores.is_empty() {
                        label class="flex cursor-pointer items-start gap-3 text-sm" {
                            input type="checkbox" name="understood" required class="mt-0.5 size-5 shrink-0 accent-brand" autocomplete="off";
                            (tr!("sources-repo-understood"))
                        }
                    }
                    p id="repo-error" role="alert" hidden class="text-sm text-highlight" {}
                }
            }
        },
    )
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum RepoChange {
    Add { url: String },
    Remove { url: String },
}

pub async fn change_repos(State(app): Shared, headers: HeaderMap, Json(body): Json<RepoChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match body {
        RepoChange::Add { url } => {
            let address = match extensions::check_address(&url) {
                Ok(address) => address,
                Err(reason) => return refuse(StatusCode::BAD_REQUEST, reason),
            };
            match app.api.stores().await {
                Ok(stores) if stores.iter().any(|s| s.index_url == address) => {
                    return refuse(StatusCode::BAD_REQUEST, tr!("sources-repo-added-already"));
                }
                Ok(_) => {}
                Err(cause) => return refuse(StatusCode::BAD_GATEWAY, cause),
            }
            if let Err(cause) = app.api.add_store(&address).await {
                return refuse(StatusCode::BAD_GATEWAY, tr!("sources-repo-unreadable", cause = crate::failure::short(&cause)));
            }
            // Its extensions show up once Suwayomi has asked for them.
            if let Err(cause) = app.source_updates.look(&app).await {
                eprintln!("after adding {address}: {cause}");
            }
            StatusCode::NO_CONTENT.into_response()
        }
        RepoChange::Remove { url } => match app.api.remove_store(&url).await {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(cause) => refuse(StatusCode::BAD_GATEWAY, tr!("sources-remove-failed", cause = crate::failure::short(&cause))),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_go_with_their_kind() {
        assert!(matches!(change_of("switch", serde_json::json!(true)), Some(Change::Switch(true))));
        assert!(matches!(change_of("list", serde_json::json!("b")), Some(Change::List(v)) if v == "b"));
        assert!(matches!(change_of("multi", serde_json::json!(["a", "b"])), Some(Change::Multi(v)) if v.len() == 2));
        assert!(change_of("switch", serde_json::json!("yes")).is_none());
        assert!(change_of("multi", serde_json::json!([1])).is_none());
        assert!(change_of("other", serde_json::json!(true)).is_none());
    }

    #[test]
    fn the_add_address_keeps_the_choices() {
        let query = AddQuery { q: " kettle ".into(), lang: "es".into(), show: String::new(), warn: None, page: None };
        assert_eq!(query.address(true, 2), "/sources/add?q=kettle&lang=es&warn=hide&page=2");
        assert_eq!(
            query.wanted(false),
            Wanted { search: "kettle".into(), language: Language::One("es".into()), kept: Kept::Either, hide_warned: false }
        );
    }
}
