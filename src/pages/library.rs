//! The library: titles by category, search, filters and tags.
use crate::app::*;
use crate::ui::*;
use crate::{library, settings, tags};
use crate::library::{Sort, View};
use crate::settings::Settings;
use crate::suwayomi::*;
use axum::{
    extract::{Query, RawQuery, State},
    http::header,
    response::{IntoResponse, Redirect, Response},
    routing::get, Router,
};
use maud::{html, Markup};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/", get(home))
}

pub async fn home(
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
    let menus = Menus {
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
    Ok((cookie, library_page(&shown, &menus, &frame, &view)).into_response())
}

/// Values in use in the library.
pub struct Menus<'a> {
    pub statuses: Vec<(&'a str, usize)>,
    pub sources: Vec<(&'a str, usize)>,
    /// Tags that give results with the other filters.
    pub tags: Vec<crate::tags::Choice>,
}

pub fn library_page(cards: &[Card], menus: &Menus, frame: &Frame, view: &View) -> Markup {
    let (category, sort) = (view.category, view.sort);
    let has_match = cards.iter().any(|card| view.matches(&card.title));
    let name = frame.tabs.iter().find(|(_, c)| Some(c.id) == category).map_or("Library", |(_, c)| c.name.as_str());
    layout(name, Place::Library, frame, view, &["library.js"], html! {
        header class="z-5 bg-ink px-3 pt-3 sm:px-6 md:sticky md:top-0 md:pt-5" {
            div class="flex flex-wrap items-center gap-x-6 gap-y-2 pb-2" {
                h1 class="hidden text-2xl font-bold tracking-tight md:block" { (name) }
                div class="relative flex-1 basis-56" {
                    span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-mute" { (icon!("search")) }
                    input id="filter" type="search" placeholder={ "Search " (cards.len()) " titles" } aria-label="Search titles"
                        autocomplete="off" value=(view.search) class={ (FIELD) " w-full pl-10" };
                }
                nav class="-mx-1 flex overflow-x-auto basis-full md:hidden" aria-label="Categories" {
                    a href=(view.with(|v| v.category = None)) aria-current=[category.is_none().then_some("true")] class=(CHIP) { "All" }
                    @for (count, shelf) in &frame.tabs {
                        a href=(view.with(|v| v.category = Some(shelf.id))) aria-current=[(category == Some(shelf.id)).then_some("true")] class=(CHIP) {
                            @if let Some(icon) = shelf_icon(shelf) { (icon) } (shelf.name) span class="text-xs tabular-nums" { (count) }
                        }
                    }
                    a href="/categories" class=(CHIP) aria-label="Edit categories" { (icon!("pencil")) }
                }
                nav class="-mx-1 flex basis-full items-center gap-2 overflow-x-auto px-1 py-1" aria-label="Filters" {
                    (toggle("Unread", view.unread, view.with(|v| v.unread = !v.unread)))
                    (toggle("Not started", view.unstarted, view.with(|v| v.unstarted = !v.unstarted)))
                    (toggle("Downloaded", view.downloaded, view.with(|v| v.downloaded = !v.downloaded)))
                    (menu("Status", &view.status, &menus.statuses, |value| view.with(|v| v.status = value.into())))
                    (menu("Source", &view.source, &menus.sources, |value| view.with(|v| v.source = value.into())))
                    @let chosen_tags = crate::tags::parse(&view.tag);
                    @if !menus.tags.is_empty() || !chosen_tags.is_empty() {
                        button class={ (TOGGLE) @if !chosen_tags.is_empty() { " border-obi! text-paper!" } } data-open="tags" {
                            (icon!("tag")) "Tags" @if !chosen_tags.is_empty() { span class="tabular-nums" { (chosen_tags.len()) } }
                        }
                    }
                    @if view.is_filtered() {
                        a class=(CHIP) href=(view.with(View::clear_filters)) { (icon!("x-lg")) "Clear filters" }
                    }
                    select class={ (MENU) " md:ml-auto" } data-go aria-label="Sort by" autocomplete="off" {
                        @for (value, _, label) in Sort::ALL {
                            option value=(view.with(|v| v.sort = value)) selected[value == sort] { "Sort: " (label) }
                        }
                    }
                }
            }
        }
        main class="p-3 sm:px-6 sm:pb-12" {
            ul id="cards" class="grid-covers" {
                @for (i, card) in cards.iter().enumerate() {
                    li class="card" data-title=(crate::search::key(&card.title)) hidden[!view.matches(&card.title)] {
                        a href={ "/m/" (card.id) } class="block" title=(card.title) {
                            div class="cover" {
                                img src={ "/cover/" (card.id) } alt="" width="320" height="480" decoding="async" loading=[(i >= 18).then_some("lazy")];
                                (obi(card.unread_count))
                            }
                            p class="mt-2 line-clamp-2 text-sm leading-snug" { (card.title) }
                            @if card.download_count > 0 { p class="text-xs text-mute" { (card.download_count) " downloaded" } }
                        }
                    }
                }
            }
            (dialog("tags", "Tags", html! {
                p class="text-sm text-mute" { "Tap once for titles with a tag, again for titles without it." }
                div class="mt-3 flex flex-wrap gap-2" {
                    // A chosen tag stays on offer even when other filters leave no title with it.
                    @for (tag, _) in crate::tags::parse(&view.tag).iter().filter(|(t, _)| !menus.tags.iter().any(|c| c.key == *t)) {
                        (tag_chip(tag, tag, None, view))
                    }
                    @for choice in &menus.tags { (tag_chip(&choice.key, &choice.label, Some(choice.count), view)) }
                }
            }))
            p id="none" hidden[has_match] class=(EMPTY) {
                @if view.is_filtered() { "No titles match these filters." } @else { "No titles match. Try fewer words or another category." }
            }
        }
    })
}

pub fn tag_chip(key: &str, label: &str, count: Option<usize>, view: &View) -> Markup {
    let state = view.tag_state(key);
    html! {
        a class={ (TOGGLE) " min-h-10" @if state == Some(false) { " line-through" } } href=(view.cycled_tag(key)) data-replace aria-current=[state.map(|_| "true")] {
            @match state { Some(true) => { (icon!("check2")) }, Some(false) => { (icon!("x-lg")) }, None => {} }
            (label) @if let Some(count) = count { span class="text-xs tabular-nums opacity-70" { (count) } }
        }
    }
}
