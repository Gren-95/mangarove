//! The library: titles by category, search, filters and tags.
use crate::app::*;
use crate::filter_ui::{self, Chip, Choice};
use crate::library::{Sort, View};
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::{library, settings, tags};
use axum::{
    Router,
    extract::{Query, RawQuery, State},
    http::header,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::{Html, html};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/", get(home)).route("/api/titles", post(crate::batch::change_titles))
}

pub async fn home(
    State(app): Shared,
    settings: Settings,
    RawQuery(query): RawQuery,
    Query(view): Query<View>,
) -> Result<Response, Failure> {
    app.settle().await;
    // Before anything is read, as in `App::frame`.
    let changes = app.changes();
    let (cards, categories) = tokio::try_join!(app.cards(), app.category_list())?;
    let privacy = app.privacy(&settings).await;
    let (cards, categories) = (privacy.cards(cards), privacy.categories(categories));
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
    let mut frame = shelve(&cards, categories, settings);
    let queue = app.queue_known().await;
    frame.downloads = queue.unwrap_or_default();
    frame.work = app.work_lines(&privacy, queue.map(|q| q.0));
    frame.privacy = privacy;
    frame.changes = changes;
    let menus = Menus {
        // Counted among what is shown now, so each number is what choosing that tag gives.
        tags: tags::choices(cards.iter().filter(|card| view.admits(card))),
        statuses: library::choices(&cards, &View { status: String::new(), ..view.clone() }, |card| library::status(&card.status)),
        sources: library::choices(&cards, &View { source: String::new(), ..view.clone() }, Card::source_name),
        duplicates: crate::duplicates::groups(
            &crate::pages::duplicates::items(&cards, &crate::pages::duplicates::anilist_names(&app, &cards).await),
            &crate::pages::duplicates::dismissed(&app).await,
        )
        .len(),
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
    pub statuses: Vec<(String, usize)>,
    pub sources: Vec<(&'a str, usize)>,
    /// Tags that give results with the other filters.
    pub tags: Vec<crate::tags::Choice>,
    /// Groups of titles that are probably the same.
    pub duplicates: usize,
}

/// The filters that are on.
fn filters_on(view: &View) -> Vec<Chip> {
    let mut on = Vec::new();
    if view.favourite_filter() {
        on.push(Chip::of(&tr!("library-favourites"), true, view.with(|v| v.favourite = false)));
    }
    if view.unread || view.read {
        on.push(Chip::of(&tr!("library-unread"), view.unread, view.with(|v| (v.unread, v.read) = (false, false))));
    }
    if view.unstarted {
        on.push(Chip::of(&tr!("library-not-started"), true, view.with(|v| v.unstarted = false)));
    }
    if view.downloaded {
        on.push(Chip::of(&tr!("library-downloaded"), true, view.with(|v| v.downloaded = false)));
    }
    if !view.status.is_empty() {
        on.push(Chip::of(&view.status, true, view.with(|v| v.status.clear())));
    }
    if !view.source.is_empty() {
        on.push(Chip::of(&view.source, true, view.with(|v| v.source.clear())));
    }
    on.extend(crate::tags::parse(&view.tag).iter().map(|(tag, keep)| Chip::of(tag, *keep, view.with_tag(tag, None))));
    on
}

/// The panels behind Filters and the order.
fn filter_panels(menus: &Menus, view: &View) -> Html {
    let statuses: Vec<(&str, usize)> = menus.statuses.iter().map(|(value, count)| (value.as_str(), *count)).collect();
    let chosen_tags = crate::tags::parse(&view.tag);
    let state = view.unread.then_some(true).or(view.read.then_some(false));
    html! {
        (filter_ui::panel("filters", &tr!("common-filters"), view.is_filtered().then(|| view.with(View::clear_filters)), html! {
            (filter_ui::any_only_hide(&tr!("library-unread"), state, |state| view.with(|v| (v.unread, v.read) = (state == Some(true), state == Some(false)))))
            @if crate::favourites::is_on() {
                (filter_ui::any_only(&tr!("library-favourites"), view.favourite, |on| view.with(|v| v.favourite = on)))
            }
            (filter_ui::any_only(&tr!("library-not-started"), view.unstarted, |on| view.with(|v| v.unstarted = on)))
            (filter_ui::any_only(&tr!("library-downloaded"), view.downloaded, |on| view.with(|v| v.downloaded = on)))
            (filter_ui::one_of(&tr!("library-status"), &view.status, &statuses, |value| view.with(|v| v.status = value.into())))
            (filter_ui::one_of(&tr!("library-source"), &view.source, &menus.sources, |value| view.with(|v| v.source = value.into())))
            @if !menus.tags.is_empty() || !chosen_tags.is_empty() {
                // Often a hundred of them, so they wait under their name.
                details id="tags" class="group mt-3 border-t border-line" open[!chosen_tags.is_empty()] {
                    summary class="flex min-h-12 cursor-pointer list-none items-center justify-between text-sm font-medium" { (tr!("library-tags")) span class="transition-transform group-open:rotate-180" { (icon!("chevron-down")) } }
                    p class="text-xs text-muted" { (tr!("library-tags-hint")) }
                    div class="mt-3 flex flex-wrap gap-2" {
                        // A chosen tag stays on offer even when other filters leave no title with it.
                        @for (tag, _) in chosen_tags.iter().filter(|(t, _)| !menus.tags.iter().any(|c| c.key == *t)) {
                            (tag_chip(tag, tag, None, view))
                        }
                        @for choice in &menus.tags { (tag_chip(&choice.key, &choice.label, Some(choice.count), view)) }
                    }
                }
            }
        }))
        (filter_ui::panel("order", &tr!("library-sort-by"), None, html! {
            (filter_ui::row(&tr!("library-sort-by"), &Sort::ALL.map(|(sort, _)| Choice::new(sort.choice(), sort == view.sort, view.with(|v| v.sort = sort)))))
        }))
    }
}

pub fn library_page(cards: &[Card], menus: &Menus, frame: &Frame, view: &View) -> Html {
    let (category, sort) = (view.category, view.sort);
    let has_match = cards.iter().any(|card| view.matches(card));
    let name = frame.tabs.iter().find(|(_, c)| Some(c.id) == category).map_or_else(|| tr!("library-title"), |(_, c)| c.name.clone());
    layout(
        &name,
        Place::Library,
        frame,
        view,
        &["library.js"],
        html! {
            header class="z-5 bg-canvas px-3 pt-3 sm:px-6 md:sticky md:top-0 md:pt-5" {
                div class="flex flex-wrap items-center gap-x-6 gap-y-2 pb-2" {
                    h1 class="hidden text-2xl font-bold tracking-tight md:block" { (name) }
                    div class="relative flex-1 basis-56" {
                        span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-muted" { (icon!("search")) }
                        input id="filter" type="search" placeholder=(tr!("library-search", count = cards.len())) aria-label=(tr!("library-search-label"))
                            autocomplete="off" value=(view.search) class={ (FIELD) " w-full pl-10" } data-recent="library";
                    }
                    nav class="-mx-1 flex overflow-x-auto basis-full md:hidden" aria-label=(tr!("library-categories")) {
                        a href=(view.with(|v| v.category = None)) aria-current=[category.is_none().then_some("true")] class=(CHIP) { (tr!("library-all")) }
                        @for (count, shelf) in &frame.tabs {
                            a href=(view.with(|v| v.category = Some(shelf.id))) aria-current=[(category == Some(shelf.id)).then_some("true")] class=(CHIP) {
                                @if let Some(icon) = shelf_icon(shelf) { (icon) } (shelf.name) span class="text-xs tabular-nums" { (count) }
                            }
                        }
                        a href="/settings#categories" class=(CHIP) aria-label=(tr!("library-edit-categories")) { (icon!("pencil")) }
                    }
                    @let on = filters_on(view);
                    div class="flex basis-full flex-wrap items-center gap-2 pb-1" {
                        (filter_ui::filter_button(on.len()))
                        (filter_ui::order_button(&sort.choice()))
                        button id="select-start" class={ (BUTTON) " ml-auto" } title=(tr!("library-select-hint")) { (icon!("check2-circle")) (tr!("library-select")) }
                        (filter_ui::chips(&on))
                    }
                }
            }
            main class="p-3 sm:px-6 sm:pb-12" {
                @if menus.duplicates > 0 && !view.is_filtered() && category.is_none() {
                    p id="duplicates-note" class="mb-3 text-sm text-muted" {
                        a class="inline-flex min-h-6 items-center gap-2 underline hover:text-fg" href="/duplicates" {
                            (icon!("files")) " " (tr!("library-duplicates", count = menus.duplicates))
                        }
                    }
                }
                // Favourites first, under their own heading, when there are others too; the filter
                // shows them alone.
                @let (favourites, others): (Vec<&Card>, Vec<&Card>) = cards.iter().partition(|card| card.is_favourite());
                @let split = !favourites.is_empty() && !others.is_empty();
                ul id="cards" class="grid-covers" {
                    @if split {
                        li class="shelf-head" data-head="fav" { (icon!("star-fill")) (tr!("library-favourites")) }
                        @for (i, card) in favourites.iter().enumerate() { (card_item(card, i, view, Some("fav"))) }
                        li class="shelf-head" data-head="rest" { (tr!("library-other-titles")) }
                        @for (i, card) in others.iter().enumerate() { (card_item(card, favourites.len() + i, view, Some("rest"))) }
                    } @else {
                        @for (i, card) in cards.iter().enumerate() { (card_item(card, i, view, None)) }
                    }
                }
                (filter_panels(menus, view))
                // Choosing several titles: web/library.js shows this bar and does the work.
                div id="selection" hidden role="toolbar" aria-label=(tr!("library-selected")) {
                    span id="selection-count" class="px-2 text-sm font-semibold tabular-nums" aria-live="polite" {}
                    button class=(BUTTON) data-select="all" title=(tr!("library-select-all")) { (act(icon!("check2-circle"), &tr!("library-all-shown"))) }
                    button class=(BUTTON) data-select="categories" data-needs title=(tr!("library-categories")) { (act(icon!("collection"), &tr!("library-categories"))) }
                    @if crate::favourites::is_on() {
                        button class=(BUTTON) data-select="favourite" data-needs title=(tr!("library-favourite-hint")) { (act(icon!("star-fill"), &tr!("library-favourite"))) }
                        button class=(BUTTON) data-select="unfavourite" data-needs title=(tr!("library-unfavourite-hint")) { (act(icon!("star"), &tr!("library-unfavourite"))) }
                    }
                    button class=(BUTTON) data-select="read" data-needs title=(tr!("library-mark-read-hint")) { (act(icon!("check2"), &tr!("library-mark-read"))) }
                    button class=(BUTTON) data-select="unread" data-needs title=(tr!("library-mark-unread-hint")) { (act(icon!("arrow-counterclockwise"), &tr!("library-mark-unread"))) }
                    button class=(BUTTON) data-select="download" data-needs title=(tr!("library-download-hint")) { (act(icon!("cloud-download"), &tr!("library-download"))) }
                    button class=(BUTTON) data-select="delete_downloads" data-needs title=(tr!("library-delete-downloads-hint")) { (act(icon!("trash3"), &tr!("library-delete-downloads"))) }
                    button class=(BUTTON) data-select="refresh" data-needs title=(tr!("library-refresh-hint")) { (act(icon!("arrow-repeat"), &tr!("library-refresh"))) }
                    button class=(BUTTON) data-select="move" data-needs title=(tr!("library-move-hint")) { (act(icon!("shuffle"), &tr!("library-move"))) }
                    button class=(BUTTON) data-select="compare" data-needs title=(tr!("library-compare-hint")) { (act(icon!("layout-split"), &tr!("library-compare"))) }
                    button class=(BUTTON) data-select="remove" data-needs title=(tr!("library-remove-hint")) { (act(icon!("x-lg"), &tr!("library-remove"))) }
                    button class={ (PRIMARY) " ml-auto" } data-select="done" { (icon!("check2")) (tr!("library-done")) }
                }
                (dialog("select-categories", &tr!("library-categories"), html! {
                    p class="text-sm text-muted" { (tr!("library-categories-hint")) }
                    div class="mt-3" {
                        @for (_, shelf) in frame.tabs.iter().filter(|(_, c)| c.id != crate::suwayomi::DEFAULT_CATEGORY) {
                            label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                                input type="checkbox" class="size-5 accent-brand" data-category=(shelf.id) autocomplete="off";
                                (shelf.name)
                            }
                        }
                    }
                }))
                (dialog("select-download", &tr!("library-download"), html! {
                    p class="text-sm text-muted" { (tr!("library-download-text")) }
                    form id="select-download-form" class="mt-4" method="dialog" {
                        div class="choices" {
                            @for (value, label) in [("5", tr!("library-next-5")), ("10", tr!("library-next-10")), ("0", tr!("library-all-unread"))] {
                                label { input type="radio" name="limit" value=(value) checked[value == "5"] autocomplete="off"; span { (label) } }
                            }
                        }
                        button class={ (PRIMARY) " mt-4 w-full" } { (icon!("cloud-download")) (tr!("library-download")) }
                    }
                }))
                @if frame.total == 0 {
                    // A first start: where titles come from.
                    section id="welcome" class="mx-auto max-w-md py-10" {
                        h2 class="text-xl font-bold" { (tr!("library-empty")) }
                        p class="mt-2 text-muted" { (tr!("library-empty-text")) }
                        div class="mt-4 flex flex-wrap gap-2" {
                            a class=(PRIMARY) href="/browse" { (icon!("compass")) (tr!("library-find")) }
                        }
                        p class="mt-4 text-sm text-muted" { (tr!("library-restore")) }
                    }
                } @else {
                    p id="none" hidden[has_match] class=(EMPTY) {
                        @if view.is_filtered() { (tr!("library-none-filtered")) } @else { (tr!("library-none")) }
                    }
                }
            }
        },
    )
}

/// A title in a grid of covers, with its unread count and, for a favourite, a star. `group` sorts
/// it under a heading of the library, which hides when the search leaves none of its titles.
pub fn card_item(card: &Card, i: usize, view: &View, group: Option<&str>) -> Html {
    html! {
        li class="card" data-id=(card.id) data-cats=(card.categories.nodes.iter().map(|c| c.id.to_string()).collect::<Vec<_>>().join(","))
            data-title=(crate::search::key(&card.title)) data-note=[card.note().map(crate::search::key)] data-group=[group] hidden[!view.matches(card)] {
            a href={ "/m/" (card.id) } class="block" title=(card.title) {
                div class="cover" {
                    img src={ "/cover/" (card.id) } alt="" width="320" height="480" decoding="async" loading=[(i >= 18).then_some("lazy")];
                    (obi(card.unread_count))
                    @if card.is_favourite() {
                        span class="fav-mark" { (icon!("star-fill")) span class="sr-only" { (tr!("library-favourite")) } }
                    }
                }
                p class="mt-2 line-clamp-2 text-sm leading-snug" { (card.title) }
                @if card.download_count > 0 { p class="text-xs text-muted" { (tr!("library-download-count", count = card.download_count)) } }
            }
        }
    }
}

pub fn tag_chip(key: &str, label: &str, count: Option<usize>, view: &View) -> Html {
    let state = view.tag_state(key);
    html! {
        a class={ "inline-flex min-h-10 items-center gap-2 rounded-full border px-3 text-sm " @match state {
                Some(true) => "border-brand bg-brand font-semibold text-on-brand", // not text
                Some(false) => "border-dashed border-fg text-fg", // not text
                None => "border-line text-muted hover:text-fg", // not text
            } } href=(view.cycled_tag(key)) data-replace aria-current=[state.map(|_| "true")] {
            @match state { Some(true) => { (icon!("check2")) (label) }, Some(false) => { (icon!("eye-slash")) (tr!("common-filter-hidden", name = label)) }, None => { (label) } }
            @if let Some(count) = count { span class="text-xs tabular-nums" { (count) } }
        }
    }
}
