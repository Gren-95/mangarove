//! All HTML. Tailwind reads the class names from this file.
use crate::library::{self, Sort, View};
use crate::settings::{self, Settings};
use crate::suwayomi::{Card, Category, Chapter, Check, Download, Manga, DEFAULT_CATEGORY};
use crate::updates::Day;
use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::LazyLock,
};

pub const CSS: &str = include_str!("../web/app.css");
pub const APP_JS: &str = include_str!("../web/app.js");
pub const NAV_JS: &str = include_str!("../web/nav.js");
pub const OFFLINE_JS: &str = include_str!("../web/offline.js");
pub const SW_JS: &str = include_str!("../web/sw.js");
pub const ICON_180: &[u8] = include_bytes!("../assets/icon-180.png");
pub const ICON_192: &[u8] = include_bytes!("../assets/icon-192.png");
pub const ICON_512: &[u8] = include_bytes!("../assets/icon-512.png");
pub const READER_JS: &str = include_str!("../web/reader.js");
pub const MANIFEST: &str = include_str!("../web/manifest.json");
pub const FONT: &[u8] = include_bytes!("../assets/fonts/m-plus-2-latin.woff2");
pub const ICON: &str = include_str!("../assets/icons/book-half.svg");

/// Changes with the assets, so browsers can cache them forever.
static VERSION: LazyLock<String> = LazyLock::new(|| {
    let mut hasher = DefaultHasher::new();
    (CSS, APP_JS, NAV_JS, OFFLINE_JS, SW_JS, READER_JS, env!("CARGO_PKG_VERSION")).hash(&mut hasher);
    format!("{:x}", hasher.finish())
});

/// With the version inside, browsers notice a new release.
pub fn service_worker() -> String {
    format!("const VERSION = \"{}\";\n{SW_JS}", *VERSION)
}

macro_rules! icon {
    ($name:literal) => {
        PreEscaped(include_str!(concat!("../assets/icons/", $name, ".svg")))
    };
}

pub const BUTTON: &str = "inline-flex min-h-11 min-w-11 items-center justify-center gap-2 rounded-md px-3 text-sm font-medium \
                      text-paper hover:bg-raised disabled:opacity-40";
pub const PRIMARY: &str = "inline-flex min-h-11 items-center justify-center gap-2 rounded-md bg-obi px-5 text-sm font-bold \
                       text-ink hover:brightness-110";
pub const FIELD: &str = "min-h-11 min-w-0 rounded-md border border-line bg-panel px-3 text-base text-paper placeholder:text-mute";
pub const EMPTY: &str = "py-10 text-mute";

#[derive(PartialEq, Clone, Copy)]
pub enum Place {
    Library,
    Browse,
    Updates,
    History,
    Bookmarks,
    Automation,
    Device,
    Downloads,
    Categories,
    Manga,
}

/// What every page needs around its content: titles per category and this device's settings.
#[derive(Default)]
pub struct Frame {
    pub total: usize,
    pub tabs: Vec<(usize, Category)>,
    pub settings: Settings,
}

fn document(title: &str, script: &str, body_class: &str, settings: &Settings, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" data-quality=(settings.get("quality")) data-width=(settings.get("width")) data-gap=(settings.get("gap"))
            data-ahead=(settings.get("ahead")) data-bars=(settings.get("bars")) data-covers=(settings.get("covers")) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover";
                meta name="theme-color" content="#171a27";
                title { (title) }
                link rel="preload" href="/static/m-plus-2.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href={ "/static/app.css?v=" (*VERSION) };
                link rel="manifest" href="/static/manifest.json" crossorigin="use-credentials";
                link rel="icon" href="/static/icon.svg";
                link rel="apple-touch-icon" href="/static/icon-180.png";
                script defer src={ "/static/nav.js?v=" (*VERSION) } {}
                script defer src={ "/static/offline.js?v=" (*VERSION) } {}
                script defer src={ "/static/" (script) "?v=" (*VERSION) } {}
            }
            body class={ "min-h-dvh bg-ink text-paper antialiased " (body_class) } {
                (body)
                (settings_dialog(settings))
                (about_dialog())
                p id="toast" role="status" hidden {}
            }
        }
    }
}

/// Every page except the reader: a sidebar on wide screens, a bottom bar on phones.
pub fn layout(title: &str, place: Place, frame: &Frame, view: &View, body: Markup) -> Markup {
    let is_here = |target: Place| (place == target).then_some("page");
    let in_library = place == Place::Library;
    // Elsewhere the links lead to the library as it was last looked at.
    let view = if in_library { view } else { &frame.settings.library };
    document(title, "app.js", "pb-20 md:pb-0 md:pl-60", &frame.settings, html! {
        aside class="fixed inset-y-0 left-0 z-10 hidden w-60 flex-col overflow-y-auto bg-panel p-3 md:flex" {
            a href="/" class="flex items-center gap-3 px-3 py-4 text-xl font-extrabold tracking-tight" {
                span class="text-obi" { (icon!("book-half")) } "Yomu"
            }
            nav aria-label="Main" class="text-sm" {
                a class="side-link" href=(view.with(|v| v.category = None)) aria-current=[(in_library && view.category.is_none()).then_some("page")] {
                    (icon!("collection")) span class="flex-1" { "Library" } span class="tabular-nums" { (frame.total) }
                }
                @for (count, shelf) in &frame.tabs {
                    a class="side-link ml-8" href=(view.with(|v| v.category = Some(shelf.id)))
                        aria-current=[(in_library && view.category == Some(shelf.id)).then_some("page")] {
                        span class="flex-1 truncate" { (shelf.name) } span class="tabular-nums" { (count) }
                    }
                }
                a class="side-link mt-4" href="/browse" aria-current=[is_here(Place::Browse)] { (icon!("compass")) "Browse" }
                a class="side-link" href="/updates" aria-current=[is_here(Place::Updates)] { (icon!("bell")) "Updates" }
                a class="side-link" href="/history" aria-current=[is_here(Place::History)] { (icon!("clock-history")) "History" }
                a class="side-link" href="/bookmarks" aria-current=[is_here(Place::Bookmarks)] { (icon!("bookmark")) "Bookmarks" }
                a class="side-link" href="/downloads" aria-current=[is_here(Place::Downloads)] { (icon!("download")) "Downloads" }
                a class="side-link" href="/offline" aria-current=[is_here(Place::Device)] { (icon!("phone")) "On this device" }
                a class="side-link" href="/automation" aria-current=[is_here(Place::Automation)] { (icon!("magic")) "Automation" }
                a class="side-link" href="/categories" aria-current=[is_here(Place::Categories)] { (icon!("pencil")) "Edit categories" }
            }
            div class="mt-auto pt-6 text-sm" {
                button class="side-link w-full" data-open="settings" { (icon!("gear")) "Settings" }
                button class="side-link w-full" data-open="about" { (icon!("info-circle")) "About" }
            }
        }
        (body)
        nav aria-label="Main" class="fixed inset-x-0 bottom-0 z-10 grid grid-cols-5 border-t border-line bg-panel pb-[env(safe-area-inset-bottom)] text-xs md:hidden" {
            (tab("/", "Library", icon!("collection"), is_here(Place::Library)))
            (tab("/browse", "Browse", icon!("compass"), is_here(Place::Browse)))
            (tab("/updates", "Updates", icon!("bell"), is_here(Place::Updates)))
            (tab("/history", "History", icon!("clock-history"), is_here(Place::History)))
            button data-open="more" class=(TAB) { span class="text-base" { (icon!("three-dots")) } "More" }
        }
        // The places that do not fit in the bottom bar.
        (dialog("more", "More", html! {
            nav aria-label="More" class="-mx-2" {
                a class="side-link" href="/bookmarks" { (icon!("bookmark")) "Bookmarks" }
                a class="side-link" href="/offline" { (icon!("phone")) "On this device" }
                a class="side-link" href="/downloads" { (icon!("download")) "Downloads" }
                a class="side-link" href="/automation" { (icon!("magic")) "Automation" }
                a class="side-link" href="/categories" { (icon!("pencil")) "Edit categories" }
                button class="side-link w-full" data-open="settings" { (icon!("gear")) "Settings" }
                button class="side-link w-full" data-open="about" { (icon!("info-circle")) "About" }
            }
        }))
    })
}

const TAB: &str = "flex min-h-14 flex-col items-center justify-center gap-1 text-mute aria-[current]:font-semibold aria-[current]:text-obi";

fn tab(href: &str, label: &str, icon: PreEscaped<&'static str>, current: Option<&str>) -> Markup {
    html! {
        a href=(href) aria-current=[current] class=(TAB) {
            span class="text-base" { (icon) } (label)
        }
    }
}

pub fn dialog(id: &str, title: &str, body: Markup) -> Markup {
    html! {
        dialog id=(id) aria-labelledby={ (id) "-title" } {
            div class="flex items-center justify-between pl-5 pr-2 pt-2" {
                h2 id={ (id) "-title" } class="text-lg font-bold" { (title) }
                button class=(BUTTON) data-close aria-label="Close" { (icon!("x-lg")) }
            }
            div class="px-5 pb-5" { (body) }
        }
    }
}

fn settings_dialog(chosen: &Settings) -> Markup {
    dialog("settings", "Settings", html! {
        p class="text-sm text-mute" { "Saved on this device." }
        form id="settings-form" {
            @for setting in &settings::ALL {
                fieldset class="mt-5" {
                    legend class="mb-2 text-sm font-semibold" { (setting.label) }
                    div class="choices" {
                        @for (value, label) in setting.options {
                            label { input type="radio" name=(setting.key) value=(value) autocomplete="off" checked[chosen.get(setting.key) == *value]; span { (label) } }
                        }
                    }
                }
            }
        }
        div class="mt-6 flex items-center justify-between" {
            button class={ (BUTTON) " -ml-3" } data-open="about" { (icon!("info-circle")) "About" }
            button class=(PRIMARY) data-close { "Done" }
        }
    })
}

const REPOSITORY: &str = "https://github.com/Gren-95/yomu";
const DONATE: &str = "https://paypal.me/gren9559";
const SHORTCUTS: [(&str, &str); 4] =
    [("/", "Search the library"), ("n or →", "Next chapter"), ("p or ←", "Previous chapter"), ("Esc", "Leave the reader")];

fn about_dialog() -> Markup {
    let link = |href: String, label: &str| html! { a class="inline-flex min-h-11 items-center underline decoration-line underline-offset-4 hover:text-obi" href=(href) target="_blank" rel="noopener" { (label) } };
    dialog("about", "About Yomu", html! {
        p class="text-sm text-mute" { "A fast web reader for your Suwayomi library." }
        // Filled in when the dialog opens, so pages do not wait for it.
        dl id="about-facts" class="facts" data-source="/about" { dt { "Yomu" } dd { (env!("CARGO_PKG_VERSION")) } }
        h3 class="mt-5 text-sm font-semibold" { "Keyboard" }
        dl class="facts" { @for (key, action) in SHORTCUTS { dt { (action) } dd { kbd { (key) } } } }
        p class="mt-4 flex flex-wrap gap-x-5 text-sm" {
            (link(REPOSITORY.into(), "Source code"))
            (link(format!("{REPOSITORY}/issues"), "Report a problem"))
            (link(DONATE.into(), "Support Yomu"))
        }
        p class="mt-2 text-xs text-mute" { "Free software under the GPL-3.0 license." }
    })
}

pub fn about_facts(server: Option<&str>, frame: &Frame) -> Markup {
    html! {
        dt { "Yomu" } dd { (env!("CARGO_PKG_VERSION")) }
        dt { "Suwayomi" } dd { (server.unwrap_or("Not answering")) }
        dt { "Library" } dd { (frame.total) @if frame.total == 1 { " title" } @else { " titles" } }
    }
}

pub fn failure() -> Markup {
    document("This page did not load", "app.js", "", &Settings::default(), html! {
        main class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
            h1 class="text-2xl font-bold" { "This page did not load" }
            p class="text-mute" { "Suwayomi or the manga source did not answer. The chapter may also have been removed at its source." }
            div class="flex gap-2" {
                button class=(PRIMARY) data-reload { "Try again" }
                a class=(BUTTON) href="/" { "Go to library" }
            }
        }
    })
}

pub const CHIP: &str = "inline-flex min-h-11 shrink-0 items-center gap-2 rounded-md px-3 text-sm text-mute hover:text-paper \
                    aria-[current]:bg-raised aria-[current]:font-semibold aria-[current]:text-paper";

const MENU: &str = "min-h-11 shrink-0 rounded-md border border-line bg-panel px-2 text-sm text-mute";
const TOGGLE: &str = "inline-flex min-h-11 shrink-0 items-center gap-2 rounded-md border border-line px-3 text-sm text-mute hover:text-paper \
                      aria-[current]:border-obi aria-[current]:bg-obi aria-[current]:font-semibold aria-[current]:text-ink";

/// Values in use in the library.
pub struct Menus<'a> {
    pub statuses: Vec<&'a str>,
    pub sources: Vec<&'a str>,
}

fn toggle(label: &str, is_on: bool, address: String) -> Markup {
    html! {
        a class=(TOGGLE) href=(address) data-replace aria-current=[is_on.then_some("true")] {
            @if is_on { (icon!("check2")) } (label)
        }
    }
}

/// A filter menu. Each option holds the address to open.
fn menu(label: &str, chosen: &str, values: &[&str], address: impl Fn(&str) -> String) -> Markup {
    html! {
        select class={ (MENU) " max-w-48" @if !chosen.is_empty() { " border-obi! text-paper!" } } data-go aria-label=(label) autocomplete="off" {
            option value=(address("")) { (label) ": any" }
            // Another filter can rule the chosen value out; still show what is chosen.
            @if !chosen.is_empty() && !values.contains(&chosen) { option value=(address(chosen)) selected { (chosen) } }
            @for value in values { option value=(address(value)) selected[*value == chosen] { (value) } }
        }
    }
}

pub fn library(cards: &[Card], menus: &Menus, frame: &Frame, view: &View) -> Markup {
    let (category, sort) = (view.category, view.sort);
    let has_match = cards.iter().any(|card| view.matches(&card.title));
    let name = frame.tabs.iter().find(|(_, c)| Some(c.id) == category).map_or("Library", |(_, c)| c.name.as_str());
    layout(name, Place::Library, frame, view, html! {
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
                            (shelf.name) span class="text-xs tabular-nums" { (count) }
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
                        a href={ "/m/" (card.id) } class="block" {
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
            p id="none" hidden[has_match] class=(EMPTY) {
                @if view.is_filtered() { "No titles match these filters." } @else { "No titles match. Try fewer words or another category." }
            }
        }
    })
}

fn obi(unread: i64) -> Markup {
    html! { @if unread > 0 { span class="obi" { b { (unread) } " unread" } } }
}

pub fn manga(manga: &Manga, categories: &[Category], only_unread: bool, frame: &Frame) -> Markup {
    let chapters = &manga.chapters.nodes;
    let unread = chapters.iter().filter(|c| !c.is_read).count();
    let next = chapters.iter().find(|c| !c.is_read);
    let started = chapters.iter().any(|c| c.is_read || c.last_page_read > 0);
    // One group for every chapter says nothing; only name groups when they differ.
    let has_groups = chapters.iter().any(|c| c.scanlator != chapters[0].scanlator);
    layout(&manga.title, Place::Manga, frame, &View::default(), html! {
        main class="max-w-6xl px-3 pb-12 sm:px-6" {
            div class="sticky top-0 z-5 -mx-3 flex items-center bg-ink px-1 py-2 sm:mx-0 sm:px-0 md:static md:pt-5" {
                a class={ (BUTTON) " md:-ml-3" } href="/" data-back { (icon!("arrow-left")) "Back" }
            }
            div class="gap-10 lg:grid lg:grid-cols-[15rem_minmax(0,1fr)]" {
                section class="lg:sticky lg:top-6 lg:self-start" {
                    div class="flex gap-4 lg:block" {
                        div class="cover w-28 shrink-0 self-start sm:w-40 lg:w-full" {
                            img src={ "/cover/" (manga.id) } alt="" width="320" height="480";
                            (obi(unread as i64))
                        }
                        div class="min-w-0 flex-1 lg:mt-5" {
                            h1 class="text-xl font-bold leading-tight tracking-tight text-balance lg:text-2xl" { (manga.title) }
                            @if let Some(author) = manga.author.as_deref().filter(|a| !a.is_empty()) { p class="mt-2 text-sm" { (author) } }
                            p class="mt-1 text-sm text-mute" {
                                (library::status(&manga.status)) @if let Some(source) = &manga.source { " on " (source.display_name) }
                            }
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
                            button class={ (BUTTON) " -ml-3" } data-manga-do="remove" data-confirm="Remove this title from your library?" { (icon!("bookmark-check-fill")) "In library" }
                        } @else {
                            button class={ (BUTTON) " w-full border border-obi" } data-manga-do="add" { (icon!("bookmark-plus")) "Add to library" }
                        }
                        @if manga.source.is_some() {
                            button class=(BUTTON) data-manga-do="refresh" title="Ask the source for new chapters" { (icon!("arrow-repeat")) "Refresh" }
                        }
                        @if manga.in_library { a class=(BUTTON) href={ "/m/" (manga.id) "/move" } { (icon!("shuffle")) "Move" } }
                    }
                    @if manga.in_library && categories.iter().any(|c| c.id != DEFAULT_CATEGORY) {
                        fieldset id="categories" data-manga=(manga.id) class="mt-5" {
                            legend class="text-sm font-semibold" { "Categories" }
                            div class="flex flex-wrap gap-x-5 lg:block" {
                                @for category in categories.iter().filter(|c| c.id != DEFAULT_CATEGORY) {
                                    label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm text-mute has-checked:text-paper" {
                                        input type="checkbox" value=(category.id) autocomplete="off" class="size-5 accent-obi"
                                            checked[manga.categories.nodes.iter().any(|c| c.id == category.id)];
                                        (category.name)
                                    }
                                }
                            }
                        }
                    }
                    @if manga.source.is_none() {
                        p class="mt-3 text-sm text-obi" { "The source of this title is no longer installed, so it gets no new chapters. Use Move to pick another one." }
                    }
                    @if let Some(text) = manga.description.as_deref().filter(|d| !d.is_empty()) {
                        details class="mt-2 text-sm" {
                            summary class="cursor-pointer py-3 font-semibold" { "About" }
                            p class="whitespace-pre-line leading-relaxed text-mute" { (text) }
                            @if !manga.genre.is_empty() { p class="mt-3 leading-relaxed text-mute" { (manga.genre.join(", ")) } }
                        }
                    }
                }
                section class="mt-6 lg:mt-0" {
                    div class="flex flex-wrap items-center gap-1 border-b border-line pb-2" {
                        h2 class="basis-full text-lg font-bold sm:flex-1 sm:basis-0" { (chapters.len()) @if chapters.len() == 1 { " chapter" } @else { " chapters" } }
                        (unread_toggle(&format!("/m/{}", manga.id), only_unread))
                        button class=(BUTTON) data-download-next="5" title="Download the next 5 unread chapters" { (icon!("cloud-download")) "Next 5" }
                        button class=(BUTTON) data-download-next="9999" title="Download all unread chapters" { (icon!("cloud-download")) "All unread" }
                    }
                    @if chapters.is_empty() { p class=(EMPTY) { "The source returned no chapters. Use Refresh to ask again." } }
                    ul id="chapters" class="pt-2" {
                        @for chapter in chapters.iter().rev().filter(|c| !only_unread || !c.is_read) { (chapter_row(chapter, has_groups)) }
                    }
                    @if only_unread && unread == 0 { p class=(EMPTY) { "You have read every chapter." } }
                }
            }
        }
        (chapter_menu())
    })
}

fn unread_toggle(path: &str, is_on: bool) -> Markup {
    toggle("Unread only", is_on, if is_on { path.into() } else { format!("{path}?unread=1") })
}

fn chapter_row(chapter: &Chapter, has_groups: bool) -> Markup {
    html! {
        li class="chapter flex items-center" data-id=(chapter.id) data-name=(chapter.name) data-read[chapter.is_read]
            data-saved[chapter.is_downloaded] data-marked[chapter.is_bookmarked] {
            a href={ "/r/" (chapter.id) } class="min-w-0 flex-1 px-2 py-3" {
                span class="name block truncate font-medium" { (chapter.name) }
                @if !chapter.is_read && chapter.last_page_read > 0 {
                    span class="block text-xs text-obi" { "Stopped at page " (chapter.last_page_read + 1) }
                } @else if let Some(group) = chapter.scanlator.as_deref().filter(|g| has_groups && !g.is_empty()) {
                    span class="block truncate text-xs text-mute" { (group) }
                }
            }
            span class="flex items-center gap-2 px-2 text-mute" {
                span class="if-marked text-obi" title="Bookmarked" { (icon!("bookmark-fill")) }
                span class="if-device" title="On this device" { (icon!("phone-fill")) }
                span class="if-saved" title="On the server" { (icon!("hdd")) }
            }
            button class=(BUTTON) data-toggle="read" aria-label="Toggle read" title="Toggle read" { (icon!("check2")) }
            button class=(BUTTON) data-menu aria-label={ "More for " (chapter.name) } title="More" { (icon!("three-dots")) }
        }
    }
}

/// One menu for all rows; web/app.js points it at the row that opened it.
fn chapter_menu() -> Markup {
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
        }
    })
}

pub fn reader(manga: &Manga, first: Markup, settings: &Settings) -> Markup {
    document(&manga.title, "reader.js", "", settings, html! {
        // Sits in the empty margin of wide screens, so the pages do not move.
        aside id="contents" class="fixed inset-y-0 left-0 z-20 hidden w-60 flex-col bg-panel xl:flex" {
            a class="side-link m-3 mb-0" href={ "/m/" (manga.id) } data-back { (icon!("arrow-left")) span class="truncate" { (manga.title) } }
            nav id="toc" aria-label="Chapters" class="flex-1 overflow-y-auto p-3 text-sm" {
                @for chapter in &manga.chapters.nodes {
                    a class="side-link chapter-link" href={ "/r/" (chapter.id) } data-read[chapter.is_read] { span class="truncate" { (chapter.name) } }
                }
            }
        }
        header id="top" class="bar top-0 border-b xl:pl-62" {
            a class=(BUTTON) href={ "/m/" (manga.id) } data-back aria-label="Back" { (icon!("arrow-left")) }
            div class="min-w-0 flex-1" {
                p class="truncate text-sm font-semibold" { (manga.title) }
                p id="where" class="truncate text-xs text-mute" {}
            }
            button id="mark" class=(BUTTON) aria-label="Bookmark chapter" title="Bookmark chapter" { span class="unless-marked" { (icon!("bookmark")) } span class="if-marked text-obi" { (icon!("bookmark-fill")) } }
            button id="keep" class=(BUTTON) aria-label="Keep on this device" title="Keep on this device" { span class="unless-device" { (icon!("phone")) } span class="if-device text-obi" { (icon!("phone-fill")) } }
            button class=(BUTTON) data-open="settings" aria-label="Settings" title="Settings" { (icon!("gear")) }
        }
        main id="strip" { (first) }
        p id="end" hidden class={ (EMPTY) " pb-24 text-center" } { "That was the latest chapter." }
        div id="stuck" hidden class="p-12 text-center" {
            p class="mb-4 text-mute" { "The next chapter did not load." }
            button id="again" class=(PRIMARY) { (icon!("arrow-counterclockwise")) "Try again" }
        }
        footer id="bottom" class="bar bottom-0 border-t xl:pl-62" {
            a id="prev" class=(BUTTON) aria-label="Previous chapter" { (icon!("arrow-left")) }
            p id="count" class="flex-1 text-center text-sm tabular-nums" {}
            a id="next" class=(BUTTON) aria-label="Next chapter" { (icon!("arrow-right")) }
        }
    })
}

pub fn reader_part(
    manga: &Manga,
    chapter: &Chapter,
    sizes: &[Option<(usize, usize)>],
    previous: Option<i64>,
    next: Option<i64>,
) -> Markup {
    let start = if chapter.is_read { 0 } else { chapter.last_page_read.clamp(0, sizes.len() as i64 - 1) as usize };
    html! {
        section class="part" data-id=(chapter.id) data-name=(chapter.name) data-start=(start)
            data-prev=[previous] data-next=[next] data-read[chapter.is_read] data-saved[chapter.is_downloaded] data-marked[chapter.is_bookmarked] {
            h2 class="pb-6 pt-20 text-center text-sm text-mute" { (chapter.name) }
            @for (page, size) in sizes.iter().enumerate() {
                img class={ "page" @if size.is_none() { " unsized" } } alt={ "Page " (page + 1) } decoding="async"
                    width=[size.map(|s| s.0)] height=[size.map(|s| s.1)]
                    data-src={ "/img/" (manga.id) "/" (chapter.source_order) "/" (page) "?c=" (chapter.id) };
            }
        }
    }
}

pub fn updates(days: &[Day], status: &Check, older: Option<usize>, only_unread: bool, frame: &Frame) -> Markup {
    layout("Updates", Place::Updates, frame, &View::default(), html! {
        main class="max-w-5xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Updates" }
            div id="check" aria-live="polite" class="mt-1" { (check(status)) }
            div class="mt-3" { (unread_toggle("/updates", only_unread)) }
            @if days.is_empty() {
                p class=(EMPTY) { @if only_unread { "No unread chapters here." } @else { "No new chapters yet. Use Check now to look for some." } }
            }
            @for day in days {
                section class="mt-8" {
                    h2 class="border-b border-line pb-2 font-bold" { (day.label) }
                    ul class="gap-x-8 lg:grid lg:grid-cols-2" {
                        @for group in &day.groups { (update_row(group)) }
                    }
                }
            }
            @if let Some(from) = older {
                p class="pt-8 text-center" { a class=(BUTTON) href={ "/updates?from=" (from) @if only_unread { "&unread=1" } } { "Show older" } }
            }
        }
    })
}

const CHAPTERS_PER_UPDATE: usize = 3;

fn update_row(group: &[crate::suwayomi::Update]) -> Markup {
    let manga = &group[0].manga;
    // Newest first in the feed; reading order is oldest first.
    let shown = group.iter().rev().take(CHAPTERS_PER_UPDATE);
    html! {
        li class="flex gap-4 py-3" {
            a href={ "/m/" (manga.id) } tabindex="-1" aria-hidden="true" class="cover w-14 shrink-0 self-start" {
                img src={ "/cover/" (manga.id) } alt="" width="320" height="480" loading="lazy" decoding="async";
            }
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="block truncate font-semibold hover:text-obi" { (manga.title) }
                div class="mt-1 flex flex-wrap gap-2 text-sm" {
                    @for chapter in shown {
                        a href={ "/r/" (chapter.id) } class="chapter-link inline-flex min-h-11 max-w-full items-center rounded-md bg-panel px-3 hover:bg-raised" data-read[chapter.is_read] {
                            span class="truncate" { (chapter.name) }
                            @if chapter.is_read { span class="sr-only" { " (read)" } }
                        }
                    }
                    @if group.len() > CHAPTERS_PER_UPDATE {
                        a href={ "/m/" (manga.id) } class="inline-flex min-h-11 items-center px-2 text-mute hover:text-paper" { (group.len() - CHAPTERS_PER_UPDATE) " more" }
                    }
                }
            }
        }
    }
}

pub fn check(status: &Check) -> Markup {
    let last = status.last.and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok());
    html! {
        div class="flex items-center gap-3" data-running[status.is_running] {
            div class="min-w-0 flex-1 text-sm text-mute" {
                @if status.is_running {
                    p { "Checking " (status.finished) " of " (status.total) }
                    progress class="mt-2 block h-1 w-full" max=(status.total.max(1)) value=(status.finished) {}
                } @else if let Some(last) = last {
                    p { "Last checked " (last.to_zoned(jiff::tz::TimeZone::system()).strftime("%-d %b, %H:%M").to_string()) }
                } @else { p { "Not checked yet" } }
            }
            @if status.is_running {
                button class=(BUTTON) data-check="stop" { (icon!("stop-fill")) "Stop" }
            } @else {
                button class=(BUTTON) data-check="run" { (icon!("arrow-repeat")) "Check now" }
            }
        }
        @if !status.is_running && !status.failed.is_empty() {
            details class="text-sm text-mute" {
                summary class="cursor-pointer py-2" { (status.failed.len()) " titles could not be checked" }
                ul class="pb-2" {
                    @for manga in &status.failed {
                        li class="flex items-center" {
                            a href={ "/m/" (manga.id) } class="flex-1 truncate py-2 text-paper" { (manga.title) }
                            a class=(BUTTON) href={ "/m/" (manga.id) "/move" } { "Move" }
                        }
                    }
                }
            }
        }
    }
}

pub fn categories(categories: &[Category], frame: &Frame) -> Markup {
    let own: Vec<_> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY).collect();
    layout("Categories", Place::Categories, frame, &View::default(), html! {
        main class="max-w-2xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Categories" }
            form id="new-category" class="mt-4 flex gap-2" {
                input name="name" required maxlength="60" autocomplete="off" aria-label="New category" placeholder="New category" class={ (FIELD) " flex-1" };
                button class=(PRIMARY) { (icon!("plus-lg")) "Add" }
            }
            @if own.is_empty() { p class=(EMPTY) { "Add a category to sort your library." } }
            ul class="mt-4" {
                @for (i, category) in own.iter().enumerate() {
                    li class="flex items-center border-b border-line py-1" data-id=(category.id) data-name=(category.name) {
                        span class="min-w-0 flex-1 truncate" { (category.name) }
                        button class=(BUTTON) data-move=(i) disabled[i == 0] aria-label="Move up" { (icon!("arrow-up")) }
                        button class=(BUTTON) data-move=(i + 2) disabled[i + 1 == own.len()] aria-label="Move down" { (icon!("arrow-down")) }
                        button class=(BUTTON) data-rename aria-label="Rename" { (icon!("pencil")) }
                        button class=(BUTTON) data-remove aria-label="Delete" { (icon!("trash3")) }
                    }
                }
            }
        }
    })
}

pub fn downloads(queue: &[Download], frame: &Frame) -> Markup {
    layout("Downloads", Place::Downloads, frame, &View::default(), html! {
        main class="max-w-3xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Downloads" }
            div id="queue" data-poll="/downloads/list" class="mt-4" { (download_list(queue)) }
        }
    })
}

pub fn download_list(queue: &[Download]) -> Markup {
    html! {
        @if queue.is_empty() { p class=(EMPTY) { "Nothing is downloading. Open a title to save chapters to the server." } }
        ul {
            @for item in queue {
                li class="flex items-center gap-3 border-b border-line py-3" data-id=(item.chapter.id) {
                    div class="min-w-0 flex-1" {
                        a class="block truncate font-semibold hover:text-obi" href={ "/m/" (item.manga.id) } { (item.manga.title) }
                        p class="truncate text-sm text-mute" {
                            @if item.state == "ERROR" { "Failed: " } (item.chapter.name)
                        }
                        progress class="mt-2 block h-1 w-full" max="100" value=((item.progress * 100.0).round() as i64) {}
                    }
                    button class=(BUTTON) data-do="cancel" aria-label="Cancel download" { (icon!("x-lg")) }
                }
            }
        }
    }
}
