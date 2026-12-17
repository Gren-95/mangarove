//! HTML for finding new titles.
use crate::browse::{Listed, Request, Shown};
use crate::library::encode;
use crate::extensions::{titles_of, Extension, State};
use crate::suwayomi::{Card, Found, Listing, SourceInfo};
use std::collections::HashMap;
use crate::views::{dialog, layout, Frame, Place, BUTTON, CHIP, EMPTY, FIELD, PRIMARY};
use maud::{html, Markup};

macro_rules! icon {
    ($name:literal) => {
        maud::PreEscaped(include_str!(concat!("../assets/icons/", $name, ".svg")))
    };
}

fn search_box(action: &str, label: &str, value: &str) -> Markup {
    html! {
        form action=(action) role="search" class="flex min-w-0 flex-1 basis-64 gap-2" {
            input name="q" type="search" required autocomplete="off" aria-label=(label) placeholder=(label) value=(value) class={ (FIELD) " flex-1" };
            button class=(PRIMARY) aria-label="Search" { (icon!("search")) }
        }
    }
}

/// The list of sources, or a search through all of them.
pub fn home(sources: &[SourceInfo], panel: Option<Markup>, search: &str, is_loose: bool, frame: &Frame) -> Markup {
    layout("Browse", Place::Browse, frame, &Default::default(), html! {
        main class="max-w-6xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Browse" }
            div class="mt-4 flex max-w-2xl" { (search_box("/browse", "Search all sources", search)) }
            @if search.is_empty() {
                @if let Some(panel) = panel { section id="extensions" class="mt-6 max-w-2xl" aria-live="polite" { (panel) } }
                @if sources.is_empty() { p class=(EMPTY) { "No sources yet. Install or switch on sources in Suwayomi first." } }
                ul class="mt-6 grid gap-2 sm:grid-cols-2 lg:grid-cols-3" {
                    @for source in sources {
                        li {
                            a href={ "/browse/" (source.id) } class="flex min-h-14 items-center gap-3 rounded-md bg-panel px-3 hover:bg-raised" {
                                (source_icon(source)) span class="truncate font-medium" { (source.display_name) }
                            }
                        }
                    }
                }
            } @else {
                (exactness(&format!("/browse?q={}", encode(search)), is_loose))
                p id="search-state" role="status" class="mt-2 text-sm text-mute" { "Searching " (sources.len()) " sources" }
                // Filled in by web/app.js, a few sources at a time.
                div id="search-results" {
                    @for source in sources {
                        section hidden data-part={ "/browse/" (source.id) "/part?q=" (encode(search)) @if is_loose { "&loose=1" } } {}
                    }
                }
            }
        }
    })
}

/// Source updates, how they go, and extensions that no longer get any, with the titles that use them.
pub fn extensions(installed: &[Extension], cards: &[Card], states: &HashMap<String, State>, last_look: Option<i64>, is_busy: bool) -> Markup {
    let updates: Vec<_> = installed.iter().filter(|e| e.has_update || states.contains_key(&e.pkg_name)).collect();
    let obsolete: Vec<_> = installed.iter().filter(|e| e.is_obsolete).collect();
    let can_update = installed.iter().any(|e| e.has_update && !matches!(states.get(&e.pkg_name), Some(State::Waiting | State::Updating)));
    let looked = last_look.and_then(|s| jiff::Timestamp::from_second(s).ok())
        .map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%-d %b, %H:%M").to_string());
    html! {
        div data-busy[is_busy] {
            div class="flex flex-wrap items-center gap-2 rounded-md bg-panel p-3 text-sm" {
                p class="min-w-0 flex-1" {
                    @if updates.is_empty() { "Sources are up to date." }
                    @else { b { (updates.len()) @if updates.len() == 1 { " source update" } @else { " source updates" } } }
                    span class="text-mute" { @if let Some(at) = &looked { " Looked " (at) "." } @else { " Not looked for updates since Mangarove started." } }
                }
                button class=(BUTTON) data-extensions="look" disabled[is_busy] title="Ask the extension stores for new versions" { (icon!("arrow-repeat")) "Look now" }
                @if can_update { button class=(PRIMARY) data-extensions="update" disabled[is_busy] { (icon!("cloud-download")) "Update all" } }
            }
            @if !updates.is_empty() {
                ul class="mt-1 text-sm" {
                    @for extension in &updates {
                        li class="flex min-h-11 items-center gap-3 border-b border-line px-1" {
                            span class="min-w-0 flex-1 truncate" { (extension.name) span class="text-mute" { " " (extension.version_name) } }
                            @match states.get(&extension.pkg_name) {
                                Some(State::Waiting) => span class="text-mute" { "Waiting" },
                                Some(State::Updating) => span class="text-obi" { "Updating…" },
                                Some(State::Failed(cause)) => {
                                    span class="truncate text-obi" title=(cause) { "Failed" }
                                    button class=(BUTTON) data-extensions="update" data-pkg=(extension.pkg_name) disabled[is_busy] { "Try again" }
                                },
                                None => span class="text-mute" { "Update available" },
                            }
                        }
                    }
                }
            }
            @if !obsolete.is_empty() {
                details class="mt-3 text-sm" {
                    summary class="cursor-pointer py-2 text-obi" { (obsolete.len()) @if obsolete.len() == 1 { " extension no longer gets updates" } @else { " extensions no longer get updates" } }
                    p class="pb-2 text-mute" { "When their sites change, these break for good. Move their titles to another source." }
                    @for extension in &obsolete {
                        h3 class="mt-2 font-semibold" { (extension.name) }
                        ul {
                            @for card in titles_of(cards, &extension.pkg_name) {
                                li class="flex items-center" {
                                    a href={ "/m/" (card.id) } class="flex-1 truncate py-2" { (card.title) }
                                    a class=(BUTTON) href={ "/m/" (card.id) "/move" } { (icon!("shuffle")) "Move" }
                                }
                            }
                            @if titles_of(cards, &extension.pkg_name).is_empty() { li class="py-1 text-mute" { "No titles in your library use it." } }
                        }
                    }
                }
            }
        }
    }
}

/// Switches between exact and all results of the same search.
pub fn exactness(address: &str, is_loose: bool) -> Markup {
    html! {
        nav class="-ml-1 mt-3 flex gap-1" aria-label="Matches" {
            a class=(CHIP) href=(address) data-replace aria-current=[(!is_loose).then_some("true")] { "Exact matches" }
            a class=(CHIP) href={ (address) "&loose=1" } data-replace aria-current=[is_loose.then_some("true")] { "All results" }
        }
    }
}

fn source_icon(source: &SourceInfo) -> Markup {
    html! { img src={ "/source-icon/" (source.id) } alt="" width="32" height="32" loading="lazy" class="size-8 shrink-0 rounded"; }
}

/// What one source found, for the search through all of them.
/// `moving` is the title that is looking for a new source, if any.
pub fn part(source: &SourceInfo, search: &str, is_loose: bool, shown: &Shown, moving: Option<i64>) -> Markup {
    html! {
        @if !shown.titles.is_empty() {
            h2 class="mt-8 border-b border-line pb-1" {
                a href={ "/browse/" (source.id) "?q=" (encode(search)) @if is_loose { "&loose=1" } } class="flex min-h-11 items-center gap-3 font-bold hover:text-obi" {
                    (source_icon(source)) span class="flex-1 truncate" { (source.display_name) } (icon!("arrow-right"))
                }
            }
            ul class="row-covers" { @for (title, is_owned) in &shown.titles { (found(title, *is_owned, moving)) } }
        }
    }
}

fn found(title: &Found, is_owned: bool, moving: Option<i64>) -> Markup {
    let address = moving.map_or_else(|| format!("/m/{}", title.id), |old| format!("/m/{old}/move/{}", title.id));
    html! {
        li class="card" {
            a href=(address) class="block" title=(title.title) {
                div class="cover" { img src={ "/cover/" (title.id) } alt="" width="320" height="480" decoding="async" loading="lazy" class=[is_owned.then_some("opacity-50")]; }
                p class="mt-2 line-clamp-2 text-sm leading-snug" { (title.title) }
                @if is_owned { p class="text-xs text-mute" { "In your library" } }
            }
        }
    }
}

/// One source. `listing` is None when the source did not answer.
pub fn source(source: &SourceInfo, request: &Request, listing: Option<(&Listing, &Shown)>, is_loose: bool, frame: &Frame) -> Markup {
    let is_search = !request.search.is_empty() || !request.filters.is_empty();
    let home = format!("/browse/{}", source.id);
    let kept = if is_loose { "&loose=1" } else { "" };
    let tab = |label: &str, listed: Listed, address: String| {
        html! { a class=(CHIP) href=(address) aria-current=[(!is_search && request.listed == listed).then_some("true")] { (label) } }
    };
    layout(&source.display_name, Place::Browse, frame, &Default::default(), html! {
        main class="px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            a class={ (BUTTON) " -ml-3" } href="/browse" data-back { (icon!("arrow-left")) "Back" }
            div class="flex flex-wrap items-center gap-x-6 gap-y-2 pb-4" {
                h1 class="text-2xl font-bold tracking-tight" { (source.display_name) }
                nav class="flex" aria-label="Lists" {
                    (tab("Popular", Listed::Popular, home.clone()))
                    @if source.supports_latest { (tab("Latest", Listed::Latest, format!("{home}?listed=latest"))) }
                }
                (search_box(&home, &format!("Search {}", source.display_name), &request.search))
                button class={ (BUTTON) " border border-line" @if !request.filters.is_empty() { " border-obi!" } } data-open="filters" {
                    (icon!("funnel")) "Filters" @if !request.filters.is_empty() { " (" (request.filters.len()) ")" }
                }
            }
            @match listing {
                None => {
                    div class=(EMPTY) {
                        p class="mb-4" { "This source did not answer. It may be down, or blocking automatic visits." }
                        button class=(PRIMARY) data-reload { (icon!("arrow-counterclockwise")) "Try again" }
                    }
                }
                Some((listing, shown)) => {
                    @if !request.search.is_empty() {
                        div class="-mt-3 pb-4" { (exactness(&request.address(request.page), is_loose)) }
                    }
                    @if shown.titles.is_empty() { p class=(EMPTY) { @if shown.hidden > 0 { "No exact match on this page. " (shown.hidden) " looser results are under All results." } @else if is_search { "Nothing found. Try fewer words." } @else { "This source has nothing to show here." } } }
                    ul class="grid-covers" { @for (title, is_owned) in &shown.titles { (found(title, *is_owned, None)) } }
                    @if request.page > 1 || listing.has_next_page {
                        nav aria-label="Pages" class="flex items-center justify-center gap-2 pt-8" {
                            @if request.page > 1 { a class=(BUTTON) href={ (request.address(request.page - 1)) (kept) } { (icon!("arrow-left")) "Previous" } }
                            span class="px-2 text-sm tabular-nums text-mute" { "Page " (request.page) }
                            @if listing.has_next_page { a class=(BUTTON) href={ (request.address(request.page + 1)) (kept) } { "Next" (icon!("arrow-right")) } }
                        }
                    }
                }
            }
        }
        (dialog("filters", "Filters", html! {
            // Filled in when it opens: asking a source for its filters can take a moment.
            form id="filter-form" action=(home) data-source={ (home) "/filters" } {
                @if !request.search.is_empty() { input type="hidden" name="q" value=(request.search); }
                div id="filter-list" { p class="py-6 text-mute" { "Loading" } }
                div class="mt-5 flex justify-between" {
                    a class={ (BUTTON) " -ml-3" } href=(home) { "Clear" }
                    button class=(PRIMARY) { "Show results" }
                }
            }
        }))
    })
}
