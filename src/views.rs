//! All HTML. Tailwind reads the class names from this file.
use crate::library::{self, Sort, View};
use crate::chapters::{self, ChapterView};
use crate::prune;
use crate::settings::{self, Settings, Start};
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

/// Different for every page sent, so web/nav.js can tell a copy the browser kept from a new page.
fn made() -> String {
    static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    format!("{}-{}", crate::saving::now_ms(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

/// With the version inside, browsers notice a new release.
pub fn service_worker() -> String {
    format!("const VERSION = \"{}\";\n{SW_JS}", *VERSION)
}

macro_rules! icon {
    ($name:literal) => {
        PreEscaped(include_str!(concat!("../assets/icons/", $name, ".svg")))
    };
}

/// Icons a category can have. Each needs its file in assets/icons.
macro_rules! icon_set {
    ($($name:literal),* $(,)?) => {
        pub const CATEGORY_ICONS: &[&str] = &[$($name),*];
        fn named_icon(name: &str) -> Option<PreEscaped<&'static str>> {
            match name { $($name => Some(icon!($name)),)* _ => None }
        }
    };
}

icon_set!(
    "book", "journal-bookmark", "bookmark", "heart", "star", "stars", "fire", "lightning", "hourglass-split", "check2-circle",
    "pause-circle", "archive", "emoji-smile", "emoji-laughing", "trophy", "flag", "tag", "palette", "rocket", "cup-hot",
    "droplet", "tree", "flower1", "gem", "moon-stars", "music-note-beamed", "controller", "globe2", "eye",
);

/// The icon of a category, if it has one Mangarove knows.
fn shelf_icon(category: &Category) -> Option<PreEscaped<&'static str>> {
    category.icon().and_then(named_icon)
}

/// Icon and text of an action button. With "Icon only" chosen, the text is left to screen
/// readers and the tooltip, so give the button `title` too.
fn act(icon: PreEscaped<&'static str>, label: &str) -> Markup {
    html! { (icon) span class="label" { (label) } }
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

fn document(title: &str, script: &str, body_class: &str, frame: &Frame, body: Markup) -> Markup {
    let settings = &frame.settings;
    html! {
        (DOCTYPE)
        html lang="en" data-quality=(settings.get("quality")) data-width=(settings.get("width")) data-gap=(settings.get("gap"))
            data-ahead=(settings.get("ahead")) data-bars=(settings.get("bars")) data-covers=(settings.get("covers"))
            data-labels=(settings.get("labels")) data-progress=(settings.get("progress")) data-speed=(settings.get("speed"))
            data-autostop=(settings.get("autostop")) data-made=(made()) {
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
                (settings_dialog(frame))
                (sidebar_dialog(settings))
                (about_dialog())
                p id="toast" role="status" hidden {}
            }
        }
    }
}

/// Address, icon and place of each entry in `settings::PLACES`.
fn place_link(key: &str) -> (&'static str, &'static str, PreEscaped<&'static str>, Place) {
    let (_, label, path) = settings::place(key).unwrap_or(settings::PLACES[0]);
    let (icon, place) = match key {
        "browse" => (icon!("compass"), Place::Browse),
        "updates" => (icon!("bell"), Place::Updates),
        "history" => (icon!("clock-history"), Place::History),
        "bookmarks" => (icon!("bookmark"), Place::Bookmarks),
        "downloads" => (icon!("download"), Place::Downloads),
        "device" => (icon!("phone"), Place::Device),
        "automation" => (icon!("magic"), Place::Automation),
        _ => (icon!("pencil"), Place::Categories),
    };
    (label, path, icon, place)
}

/// Places in the phone's bottom bar after Library; the others are under More.
const TABS_ON_PHONES: usize = 3;

/// Every page except the reader: a sidebar on wide screens, a bottom bar on phones.
pub fn layout(title: &str, place: Place, frame: &Frame, view: &View, body: Markup) -> Markup {
    let is_here = |target: Place| (place == target).then_some("page");
    let in_library = place == Place::Library;
    // Elsewhere the links lead to the library as it was last looked at.
    let view = if in_library { view } else { &frame.settings.library };
    let shown: Vec<_> = frame.settings.shown_places().map(place_link).collect();
    let tree_open = frame.settings.tree_open || (in_library && view.category.is_some());
    document(title, "app.js", "pb-20 md:pb-0 md:pl-60", frame, html! {
        aside class="fixed inset-y-0 left-0 z-10 hidden w-60 flex-col overflow-y-auto bg-panel p-3 md:flex" {
            a href=(view.address()) class="flex items-center gap-3 px-3 py-4 text-xl font-extrabold tracking-tight" {
                span class="text-obi" { (icon!("book-half")) } "Mangarove"
            }
            nav aria-label="Main" class="text-sm" {
                div class="flex items-center" {
                    a class="side-link flex-1" href=(view.with(|v| v.category = None)) aria-current=[(in_library && view.category.is_none()).then_some("page")] {
                        (icon!("collection")) span class="flex-1" { "Library" } span class="tabular-nums" { (frame.total) }
                    }
                    @if !frame.tabs.is_empty() {
                        button class="tree-toggle" data-tree aria-controls="shelves" aria-expanded=(tree_open)
                            aria-label="Show categories" title="Show or hide the categories" { (icon!("chevron-down")) }
                    }
                }
                div id="shelves" class="tree" hidden[!tree_open] {
                    @for (count, shelf) in &frame.tabs {
                        a class="side-link" href=(view.with(|v| v.category = Some(shelf.id)))
                            aria-current=[(in_library && view.category == Some(shelf.id)).then_some("page")] {
                            @if let Some(icon) = shelf_icon(shelf) { span class="text-mute" { (icon) } }
                            span class="flex-1 truncate" { (shelf.name) } span class="tabular-nums" { (count) }
                        }
                    }
                }
                div class="mt-4" {
                    @for (label, path, icon, target) in &shown {
                        a class="side-link" href=(path) aria-current=[is_here(*target)] { (icon) (label) }
                    }
                }
            }
            div class="mt-auto pt-6 text-sm" {
                button class="side-link w-full" data-open="settings" { (icon!("gear")) "Settings" }
                button class="side-link w-full" data-open="about" { (icon!("info-circle")) "About" }
            }
        }
        (body)
        nav aria-label="Main" class="fixed inset-x-0 bottom-0 z-10 grid grid-cols-5 border-t border-line bg-panel pb-[env(safe-area-inset-bottom)] text-xs md:hidden" {
            (tab(&view.address(), "Library", icon!("collection"), is_here(Place::Library)))
            @for (label, path, icon, target) in shown.iter().take(TABS_ON_PHONES) {
                (tab(path, label, *icon, is_here(*target)))
            }
            @for _ in shown.len().min(TABS_ON_PHONES)..TABS_ON_PHONES { span {} }
            button data-open="more" class=(TAB) { span class="text-base" { (icon!("three-dots")) } "More" }
        }
        // The places that do not fit in the bottom bar.
        (dialog("more", "More", html! {
            nav aria-label="More" class="-mx-2" {
                @for (label, path, icon, _) in shown.iter().skip(TABS_ON_PHONES) {
                    a class="side-link" href=(path) { (icon) (label) }
                }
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

fn settings_dialog(frame: &Frame) -> Markup {
    let chosen = &frame.settings;
    let start = chosen.start.value();
    dialog("settings", "Settings", html! {
        p class="text-sm text-mute" { "Saved on this device." }
        form id="settings-form" {
            fieldset class="mt-5" {
                legend class="mb-2 text-sm font-semibold" { "Open the app on" }
                select name="start" class={ (FIELD) " w-full" } autocomplete="off" {
                    option value="library" selected[chosen.start == Start::Library] { "Library, as last left" }
                    @for (_, shelf) in &frame.tabs {
                        option value=(Start::Category(shelf.id).value()) selected[start == Start::Category(shelf.id).value()] { "Library: " (shelf.name) }
                    }
                    // A category that is not known here, such as in the reader.
                    @if let Start::Category(id) = chosen.start {
                        @if !frame.tabs.iter().any(|(_, c)| c.id == id) { option value=(start) selected { "A category" } }
                    }
                    @for key in settings::START_PLACES {
                        option value=(key) selected[start == key] { (place_link(key).0) }
                    }
                }
            }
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
        button class={ (BUTTON) " -ml-3 mt-4" } data-open="sidebar-editor" { (icon!("layout-sidebar")) "Change the menu" }
        div class="mt-4 flex items-center justify-between" {
            button class={ (BUTTON) " -ml-3" } data-open="about" { (icon!("info-circle")) "About" }
            button class=(PRIMARY) data-close { "Done" }
        }
    })
}

/// Order and hide the places in the menu. web/nav.js keeps the result in a cookie.
fn sidebar_dialog(settings: &Settings) -> Markup {
    dialog("sidebar-editor", "Menu", html! {
        p class="text-sm text-mute" { "Order the places in the menu, and hide the ones you do not use. On phones the first three are in the bottom bar." }
        ol id="sidebar-order" class="mt-4" {
            @for (key, is_shown) in &settings.sidebar {
                @let (label, _, icon, _) = place_link(key);
                li class="flex items-center gap-1 border-b border-line" data-key=(key) {
                    label class="flex min-h-11 flex-1 cursor-pointer items-center gap-3 text-sm" {
                        input type="checkbox" class="size-5 accent-obi" autocomplete="off" checked[*is_shown];
                        span class="text-mute" { (icon) } (label)
                    }
                    button type="button" class=(BUTTON) data-step="-1" aria-label={ "Move " (label) " up" } { (icon!("arrow-up")) }
                    button type="button" class=(BUTTON) data-step="1" aria-label={ "Move " (label) " down" } { (icon!("arrow-down")) }
                }
            }
        }
        div class="mt-6 flex items-center justify-between" {
            button type="button" class={ (BUTTON) " -ml-3" } id="sidebar-reset" { "Reset" }
            button type="button" class=(PRIMARY) id="sidebar-save" { "Save" }
        }
    })
}

const REPOSITORY: &str = "https://github.com/Gren-95/mangarove";
const DONATE: &str = "https://paypal.me/gren9559";
const SHORTCUTS: [(&str, &str); 6] = [
    ("/", "Search the library"),
    ("n or →", "Next chapter"),
    ("p or ←", "Previous chapter"),
    ("s", "Scroll by itself, or stop"),
    ("- and +", "Slower and faster while it scrolls"),
    ("Esc", "Leave the reader"),
];

fn about_dialog() -> Markup {
    let link = |href: String, label: &str| html! { a class="inline-flex min-h-11 items-center underline decoration-line underline-offset-4 hover:text-obi" href=(href) target="_blank" rel="noopener" { (label) } };
    dialog("about", "About Mangarove", html! {
        p class="text-sm text-mute" { "A fast web reader for your Suwayomi library." }
        // Filled in when the dialog opens, so pages do not wait for it.
        dl id="about-facts" class="facts" data-source="/about" { dt { "Mangarove" } dd { (env!("CARGO_PKG_VERSION")) } }
        h3 class="mt-5 text-sm font-semibold" { "Keyboard" }
        dl class="facts" { @for (key, action) in SHORTCUTS { dt { (action) } dd { kbd { (key) } } } }
        p class="mt-4 flex flex-wrap gap-x-5 text-sm" {
            (link(REPOSITORY.into(), "Source code"))
            (link(format!("{REPOSITORY}/issues"), "Report a problem"))
            (link(DONATE.into(), "Support Mangarove"))
        }
        p class="mt-2 text-xs text-mute" { "Free software under the GPL-3.0 license." }
    })
}

pub fn about_facts(server: Option<&str>, frame: &Frame) -> Markup {
    html! {
        dt { "Mangarove" } dd { (env!("CARGO_PKG_VERSION")) }
        dt { "Suwayomi" } dd { (server.unwrap_or("Not answering")) }
        dt { "Library" } dd { (frame.total) @if frame.total == 1 { " title" } @else { " titles" } }
    }
}

/// A chapter that did not open: why, what the source said, and what helps.
pub fn chapter_failure(explained: &crate::Explained) -> Markup {
    use crate::failure::Why;
    let why = explained.why;
    let title = explained.manga.as_ref();
    document(why.title(), "app.js", "", &Frame::default(), html! {
        main class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
            @if let Some(manga) = title { p class="text-sm text-mute" { (manga.title) } }
            h1 class="text-2xl font-bold" { (why.title()) }
            p class="text-mute" { (why.advice()) }
            @if matches!(why, Why::GoneAtSource | Why::SourceFailed) {
                p class="break-words text-xs text-mute" { "The source said: " (explained.cause) }
            }
            @if let Some(extension) = &explained.update {
                div class="flex flex-wrap items-center gap-3 rounded-md bg-panel p-3 text-sm" {
                    p class="min-w-0 flex-1" { "An update for this source is available. It often fixes this." }
                    button class=(PRIMARY) data-extensions="update" data-pkg=(extension.pkg_name) data-then-reload { (icon!("cloud-download")) "Update" }
                }
            }
            div class="flex flex-wrap gap-2" {
                @match (why, title) {
                    (Why::GoneAtSource, Some(manga)) => {
                        span data-id=(manga.id) {
                            button class=(PRIMARY) data-manga-do="refresh" data-after={ "/m/" (manga.id) } { (icon!("arrow-repeat")) "Refresh the chapter list" }
                        }
                    }
                    (Why::Unknown, Some(manga)) => { a class=(PRIMARY) href={ "/m/" (manga.id) } { "Open the title" } }
                    _ => { button class=(PRIMARY) data-reload { (icon!("arrow-counterclockwise")) "Try again" } }
                }
                @if let Some(next) = explained.next {
                    a class={ (BUTTON) " border border-line" } href={ "/r/" (next) } { "Next chapter" (icon!("arrow-right")) }
                }
                @if let Some(manga) = title.filter(|m| m.in_library && why != Why::SuwayomiDown) {
                    a class=(BUTTON) href={ "/m/" (manga.id) "/move" } { (icon!("shuffle")) "Move to another source" }
                }
                @match title {
                    Some(manga) => { a class=(BUTTON) href={ "/m/" (manga.id) } { (icon!("arrow-left")) "Title" } }
                    None => { a class=(BUTTON) href=(View::default().address()) { "Go to library" } }
                }
            }
        }
    })
}

/// In the reader, where the next chapter should come: the same reasons, short.
pub fn part_failure(explained: &crate::Explained) -> Markup {
    use crate::failure::Why;
    html! {
        p class="mb-1 font-semibold" { (explained.why.title()) }
        p class="mx-auto mb-4 max-w-md text-sm text-mute" { (explained.why.advice()) }
        @if let Some(next) = explained.next.filter(|_| matches!(explained.why, Why::GoneAtSource | Why::Unknown)) {
            p class="mb-4" { a class=(BUTTON) href={ "/r/" (next) } { "Skip to the chapter after it" (icon!("arrow-right")) } }
        }
        @if let Some(manga) = explained.manga.as_ref().filter(|_| explained.why == Why::GoneAtSource) {
            p class="mb-4" { a class=(BUTTON) href={ "/m/" (manga.id) } { "Refresh the chapter list on the title page" } }
        }
    }
}

pub fn failure() -> Markup {
    document("This page did not load", "app.js", "", &Frame::default(), html! {
        main class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
            h1 class="text-2xl font-bold" { "This page did not load" }
            p class="text-mute" { "Suwayomi or the manga source did not answer. The chapter may also have been removed at its source." }
            div class="flex gap-2" {
                button class=(PRIMARY) data-reload { "Try again" }
                a class=(BUTTON) href=(View::default().address()) { "Go to library" }
            }
        }
    })
}

/// The old address of the site: web/offline.js sends what it still holds, then goes on.
pub fn moved(target: &str) -> Markup {
    document("Mangarove has moved", "app.js", "", &Frame::default(), html! {
        main id="moved" data-to=(target) class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
            h1 class="text-2xl font-bold" { "Mangarove has a new address" }
            p class="text-mute" { "Taking you there now. Chapters kept on this device stay at the old address; keep them again there." }
            a class=(PRIMARY) href=(target) { "Go now" }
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
    pub statuses: Vec<(&'a str, usize)>,
    pub sources: Vec<(&'a str, usize)>,
    /// Tags that give results with the other filters.
    pub tags: Vec<crate::tags::Choice>,
}

/// Tags shown on the title page before "Show all".
const TAGS_AT_FIRST: usize = 8;

fn toggle(label: &str, is_on: bool, address: String) -> Markup {
    html! {
        a class=(TOGGLE) href=(address) data-replace aria-current=[is_on.then_some("true")] {
            @if is_on { (icon!("check2")) } (label)
        }
    }
}

/// A filter menu. Each option holds the address to open.
fn menu(label: &str, chosen: &str, values: &[(&str, usize)], address: impl Fn(&str) -> String) -> Markup {
    html! {
        select class={ (MENU) " max-w-48" @if !chosen.is_empty() { " border-obi! text-paper!" } } data-go aria-label=(label) autocomplete="off" {
            option value=(address("")) { (label) ": any" }
            // Another filter can rule the chosen value out; still show what is chosen.
            @if !chosen.is_empty() && !values.iter().any(|(value, _)| *value == chosen) { option value=(address(chosen)) selected { (chosen) } }
            @for (value, count) in values { option value=(address(value)) selected[*value == chosen] { (value) " (" (count) ")" } }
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

fn tag_chip(key: &str, label: &str, count: Option<usize>, view: &View) -> Markup {
    let state = view.tag_state(key);
    html! {
        a class={ (TOGGLE) " min-h-10" @if state == Some(false) { " line-through" } } href=(view.cycled_tag(key)) data-replace aria-current=[state.map(|_| "true")] {
            @match state { Some(true) => { (icon!("check2")) }, Some(false) => { (icon!("x-lg")) }, None => {} }
            (label) @if let Some(count) = count { span class="text-xs tabular-nums opacity-70" { (count) } }
        }
    }
}

fn obi(unread: i64) -> Markup {
    html! { @if unread > 0 { span class="obi" { b { (unread) } " unread" } } }
}

pub fn manga(manga: &Manga, categories: &[Category], view: &ChapterView, source_tags: &std::collections::HashMap<String, String>, frame: &Frame) -> Markup {
    let chapters = &manga.chapters.nodes;
    let unread = chapters.iter().filter(|c| !c.is_read).count();
    let next = chapters.iter().find(|c| !c.is_read);
    let started = chapters.iter().any(|c| c.is_read || c.last_page_read > 0);
    // One group for every chapter says nothing; only name groups when they differ.
    let has_groups = chapters.iter().any(|c| c.scanlator != chapters[0].scanlator);
    // Only links to a web site, never anything a source made up.
    let at_source = manga.real_url.as_deref().filter(|url| url.starts_with("https://") || url.starts_with("http://"));
    let description = manga.description.as_deref().filter(|d| !d.is_empty());
    let about = |text: &str| html! {
        p class="whitespace-pre-line leading-relaxed text-mute" { (text) }
    };
    layout(&manga.title, Place::Manga, frame, &View::default(), html! {
        main class="max-w-7xl px-3 pb-12 sm:px-6" {
            div class="sticky top-0 z-5 -mx-3 flex items-center bg-ink px-1 py-2 sm:mx-0 sm:px-0 md:static md:pt-5" {
                a class={ (BUTTON) " md:-ml-3" } href=(frame.settings.library.address()) data-back title="Back" { (act(icon!("arrow-left"), "Back")) }
            }
            div class="gap-10 lg:grid lg:grid-cols-[20rem_minmax(0,1fr)]" {
                // On large screens this column scrolls by itself, so a long description is
                // always in reach and never waits for the end of the chapter list.
                section class="side-column lg:sticky lg:top-0 lg:max-h-dvh lg:self-start lg:overflow-y-auto lg:pb-6 lg:pr-2" {
                    div class="flex gap-4 lg:block" {
                        div class="cover w-28 shrink-0 self-start sm:w-40 lg:mx-auto lg:w-56" {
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
                    // Visible without opening anything; a tag opens the library with it.
                    div id="tags" class="mt-3 flex flex-wrap gap-1.5 text-sm" {
                        @if manga.genre.is_empty() {
                            p class="text-mute" { "No tags yet." }
                            @if manga.source.is_some() { span data-id=(manga.id) { button class={ (BUTTON) " min-h-8 py-0 text-xs" } data-manga-do="refresh" { "Refresh" } } }
                        }
                        @for (i, tag) in manga.genre.iter().enumerate() {
                            @let key = crate::tags::key(tag);
                            span class="inline-flex items-center rounded-full bg-panel" hidden[i >= TAGS_AT_FIRST] {
                                a class="inline-flex min-h-8 items-center px-3 hover:text-obi" href=(frame.settings.library.with(|v| { v.category = None; v.tag = key.clone(); })) title={ "Titles in your library tagged " (tag) } { (tag) }
                                @if let Some(address) = source_tags.get(&key) {
                                    a class="inline-flex min-h-8 items-center pr-2 text-mute hover:text-obi" href=(address) aria-label={ (tag) " in this source" } title="Look for it in this source" { (icon!("search")) }
                                }
                            }
                        }
                        @if manga.genre.len() > TAGS_AT_FIRST {
                            button class="inline-flex min-h-8 items-center rounded-full px-3 text-mute hover:text-paper" data-all-tags { "Show all " (manga.genre.len()) }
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
                            button class={ (BUTTON) " -ml-3" } data-manga-do="remove" data-confirm="Remove this title from your library?" title="In library" { (act(icon!("bookmark-check-fill"), "In library")) }
                        } @else {
                            button class={ (BUTTON) " w-full border border-obi" } data-manga-do="add" { (icon!("bookmark-plus")) "Add to library" }
                        }
                        @if manga.source.is_some() {
                            button class=(BUTTON) data-manga-do="refresh" title="Ask the source for new chapters" { (act(icon!("arrow-repeat"), "Refresh")) }
                        }
                        @if manga.in_library { a class=(BUTTON) href={ "/m/" (manga.id) "/move" } title="Move to another source" { (act(icon!("shuffle"), "Move")) } }
                        @if let Some(url) = at_source {
                            a class=(BUTTON) href=(url) target="_blank" rel="noopener noreferrer" title="Open on the source's site" { (act(icon!("box-arrow-up-right"), "Source")) }
                        }
                    }
                    @if manga.in_library && categories.iter().any(|c| c.id != DEFAULT_CATEGORY) {
                        fieldset id="categories" data-manga=(manga.id) class="mt-5" {
                            legend class="text-sm font-semibold" { "Categories" }
                            div class="flex flex-wrap gap-x-5" {
                                @for category in categories.iter().filter(|c| c.id != DEFAULT_CATEGORY) {
                                    label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm text-mute has-checked:text-paper" {
                                        input type="checkbox" value=(category.id) autocomplete="off" class="size-5 accent-obi"
                                            checked[manga.categories.nodes.iter().any(|c| c.id == category.id)];
                                        @if let Some(icon) = shelf_icon(category) { (icon) }
                                        (category.name)
                                    }
                                }
                            }
                        }
                    }
                    @if manga.source.is_none() {
                        p class="mt-3 text-sm text-obi" { "The source of this title is no longer installed, so it gets no new chapters. Use Move to pick another one." }
                    }
                    @if let Some(text) = description {
                        // Folded on small screens, where it would push the chapters down; open beside them.
                        details class="mt-2 text-sm lg:hidden" {
                            summary class="cursor-pointer py-3 font-semibold" { "About" }
                            (about(text))
                        }
                        div class="mt-5 hidden text-sm lg:block" {
                            h2 class="pb-2 font-semibold" { "About" }
                            (about(text))
                        }
                    }
                }
                section class="mt-6 lg:mt-0" {
                    @let shown = chapters.iter().filter(|c| view.admits(c)).count();
                    div class="flex flex-wrap items-center gap-1 border-b border-line pb-2" {
                        h2 class="basis-full text-lg font-bold sm:flex-1 sm:basis-0" {
                            (chapters.len()) @if chapters.len() == 1 { " chapter" } @else { " chapters" }
                            @if shown < chapters.len() { span id="chapters-shown" class="text-sm font-normal text-mute" { ", " (shown) " shown" } }
                        }
                        button class=(BUTTON) data-download-next="5" title="Download the next 5 unread chapters" { (act(icon!("cloud-download"), "Next 5")) }
                        button class=(BUTTON) data-download-next="9999" title="Download all unread chapters" { (act(icon!("cloud-download"), "All unread")) }
                    }
                    (chapter_controls(manga.id, view, next.is_some() || started))
                    @if chapters.is_empty() { p class=(EMPTY) { "The source returned no chapters. Use Refresh to ask again." } }
                    // Every chapter is in the list, in reading order in data-order, so "Next 5" and
                    // the chapter menu mean the same whatever is shown.
                    ul id="chapters" class="pt-2" data-device-filter=[view.state(chapters::Flag::Device).map(|keep| if keep { "only" } else { "out" })] {
                        @for index in view.order(chapters) {
                            @let chapter = &chapters[index];
                            (chapter_row(chapter, index, has_groups, !view.admits(chapter), next.is_some_and(|n| n.id == chapter.id)))
                        }
                    }
                    p id="chapters-none" class=(EMPTY) hidden[shown > 0 || chapters.is_empty()] {
                        @if view.state(chapters::Flag::Unread) == Some(true) && unread == 0 { "You have read every chapter." } @else { "No chapters match these filters." }
                    }
                }
            }
        }
        (chapter_menu())
    })
}

fn unread_toggle(path: &str, is_on: bool) -> Markup {
    toggle("Unread only", is_on, if is_on { path.into() } else { format!("{path}?unread=1") })
}

/// Order, filters and jumps for the chapter list of a title.
fn chapter_controls(manga: i64, view: &ChapterView, has_place: bool) -> Markup {
    let address = |query: String| format!("/m/{manga}{query}");
    html! {
        div class="flex flex-wrap items-center gap-2 py-2" {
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
                        @match state { Some(true) => { (icon!("check2")) }, Some(false) => { (icon!("x-lg")) }, None => {} }
                        (label)
                    }
                }
            }
            div class="flex flex-wrap items-center gap-2 md:ml-auto" {
                @if has_place { button class=(BUTTON) data-jump="stopped" title="Scroll to the chapter to read next" { (act(icon!("play-fill"), "Where I stopped")) } }
                form class="flex items-center gap-1" data-jump="number" {
                    input name="n" type="number" step="any" min="0" placeholder="Ch." aria-label="Go to chapter number" autocomplete="off" class={ (FIELD) " w-20" };
                    button class=(BUTTON) aria-label="Go to chapter" title="Go to chapter" { (icon!("arrow-right")) }
                }
            }
        }
    }
}

fn chapter_row(chapter: &Chapter, order: usize, has_groups: bool, is_hidden: bool, is_next: bool) -> Markup {
    let uploaded = jiff::Timestamp::from_millisecond(chapters::upload(chapter)).ok().filter(|_| chapters::upload(chapter) > 0)
        .map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%-d %b %Y").to_string());
    html! {
        li class="chapter flex items-center" data-id=(chapter.id) data-name=(chapter.name) data-order=(order) data-number=(chapter.chapter_number)
            data-read[chapter.is_read] data-saved[chapter.is_downloaded] data-marked[chapter.is_bookmarked] data-next[is_next] hidden[is_hidden] {
            a href={ "/r/" (chapter.id) } class="min-w-0 flex-1 px-2 py-3" {
                span class="name block truncate font-medium" { (chapter.name) }
                span class="block truncate text-xs text-mute" {
                    @if !chapter.is_read && chapter.last_page_read > 0 {
                        span class="text-obi" { "Stopped at page " (chapter.last_page_read + 1) }
                    } @else if let Some(group) = chapter.scanlator.as_deref().filter(|g| has_groups && !g.is_empty()) {
                        (group)
                    }
                    @if let Some(date) = &uploaded {
                        @if (!chapter.is_read && chapter.last_page_read > 0) || chapter.scanlator.as_deref().is_some_and(|g| has_groups && !g.is_empty()) { " · " }
                        (date)
                    }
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

pub fn reader(manga: &Manga, first: Markup, frame: &Frame) -> Markup {
    document(&manga.title, "reader.js", "", frame, html! {
        // Sits in the empty margin of wide screens, so the pages do not move.
        aside id="contents" class="fixed inset-y-0 left-0 z-20 hidden w-60 flex-col bg-panel xl:flex" {
            a class="side-link m-3 mb-0" href={ "/m/" (manga.id) } data-back { (icon!("arrow-left")) span class="truncate" { (manga.title) } }
            nav id="toc" aria-label="Chapters" class="flex-1 overflow-y-auto p-3 text-sm" {
                // Newest first, as on the page of the title.
                @for chapter in manga.chapters.nodes.iter().rev() {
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
            button id="auto" class=(BUTTON) aria-label="Scroll by itself" title="Scroll by itself (s)" aria-pressed="false" { (icon!("play-fill")) }
            button id="mark" class=(BUTTON) aria-label="Bookmark chapter" title="Bookmark chapter" { span class="unless-marked" { (icon!("bookmark")) } span class="if-marked text-obi" { (icon!("bookmark-fill")) } }
            button id="keep" class=(BUTTON) aria-label="Keep on this device" title="Keep on this device" { span class="unless-device" { (icon!("phone")) } span class="if-device text-obi" { (icon!("phone-fill")) } }
            button class=(BUTTON) data-open="settings" aria-label="Settings" title="Settings" { (icon!("gear")) }
        }
        main id="strip" { (first) }
        // Part of the page, reached by scrolling, with the way out in reach of a thumb.
        div id="end" hidden class="end" {
            p id="end-text" class="text-mute" {
                @if matches!(manga.status.as_str(), "COMPLETED" | "PUBLISHING_FINISHED") { "You finished this title." } @else { "That was the latest chapter." }
            }
            a class={ (PRIMARY) " min-h-14 min-w-48 text-base" } href={ "/m/" (manga.id) } data-back { (icon!("arrow-left")) "Back" }
        }
        // web/reader.js puts this in place of a page that did not load.
        template id="failed-page" {
            div class="page page-failed" role="group" aria-label="Page that did not load" {
                p class="failed-text text-sm text-mute" {}
                div class="flex flex-wrap justify-center gap-2" {
                    button type="button" class=(PRIMARY) data-retry hidden { (icon!("arrow-counterclockwise")) "Try again" }
                    button type="button" class={ (BUTTON) " border border-line" } data-retry-all hidden { "Try all again" }
                }
            }
        }
        div id="stuck" hidden class="p-12 text-center" {
            div id="stuck-why" { p class="mb-4 text-mute" { "The next chapter did not load." } }
            button id="again" class=(PRIMARY) { (icon!("arrow-counterclockwise")) "Try again" }
        }
        footer id="bottom" class="bar bottom-0 border-t xl:pl-62" {
            a id="prev" class=(BUTTON) aria-label="Previous chapter" { (icon!("arrow-left")) }
            p id="count" class="flex-1 text-center text-sm tabular-nums" {}
            a id="next" class=(BUTTON) aria-label="Next chapter" { (icon!("arrow-right")) }
        }
        // While it scrolls by itself: stays when the bars hide, so it can be paused and adjusted.
        div id="autoscroll" hidden role="group" aria-label="Scrolling by itself" {
            button id="auto-stop" class=(BUTTON) aria-label="Stop scrolling" title="Stop (s)" { (icon!("pause-circle")) }
            button id="auto-slower" class=(BUTTON) aria-label="Slower" title="Slower (-)" { "−" }
            span id="auto-speed" class="min-w-10 text-center text-sm tabular-nums" {}
            button id="auto-faster" class=(BUTTON) aria-label="Faster" title="Faster (+)" { "+" }
        }
        // How far into the chapter, when chosen in the settings. Stays while the bars hide.
        div id="progress" aria-hidden="true" { div {} }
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
                button class=(BUTTON) data-check="stop" title="Stop" { (act(icon!("stop-fill"), "Stop")) }
            } @else {
                button class=(BUTTON) data-check="run" title="Check now" { (act(icon!("arrow-repeat"), "Check now")) }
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
            (dialog("icon-picker", "Icon", html! {
                p class="text-sm text-mute" { "Shown next to the category in the menu." }
                div id="icon-choices" class="mt-4 grid grid-cols-6 gap-1" {
                    @for name in CATEGORY_ICONS {
                        button class={ (BUTTON) " text-lg aria-pressed:bg-obi aria-pressed:text-ink" } data-icon=(name) aria-label=(name.replace('-', " ")) title=(name.replace('-', " ")) {
                            @if let Some(icon) = named_icon(name) { (icon) }
                        }
                    }
                }
                button class={ (BUTTON) " -ml-3 mt-4" } data-icon="" { (icon!("x-lg")) "No icon" }
            }))
            ul class="mt-4" {
                @for (i, category) in own.iter().enumerate() {
                    li class="flex items-center border-b border-line py-1" data-id=(category.id) data-name=(category.name) data-icon=(category.icon().unwrap_or("")) {
                        button class=(BUTTON) data-pick-icon aria-label={ "Icon of " (category.name) } title="Choose an icon" {
                            @if let Some(icon) = shelf_icon(category) { (icon) } @else { span class="text-mute" { (icon!("plus-lg")) } }
                        }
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

pub fn downloads(queue: &[Download], stored: &[prune::Title], frame: &Frame) -> Markup {
    let total: usize = stored.iter().map(|t| t.total).sum();
    let read: usize = stored.iter().map(|t| t.read).sum();
    let chapters = |n: usize| if n == 1 { "1 chapter".to_string() } else { format!("{n} chapters") };
    layout("Downloads", Place::Downloads, frame, &View::default(), html! {
        main class="max-w-3xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Downloads" }
            div id="queue" data-poll="/downloads/list" class="mt-4" { (download_list(queue)) }
            section id="stored" class="mt-10" {
                h2 class="border-b border-line pb-2 font-bold" { "On the server" }
                @if stored.is_empty() {
                    p class=(EMPTY) { "No chapters are downloaded." }
                } @else {
                    div class="flex flex-wrap items-center gap-2 py-3" {
                        p class="flex-1 text-sm text-mute" {
                            (chapters(total)) " of " (stored.len()) @if stored.len() == 1 { " title" } @else { " titles" } ", " (read) " of them read."
                        }
                        button class={ (BUTTON) " border border-line" } data-prune="read" disabled[read == 0]
                            data-confirm={ "Delete " (chapters(read)) " that you have read? Bookmarked ones stay." } title="Delete read chapters" {
                            (act(icon!("trash3"), "Delete read"))
                        }
                        button class=(BUTTON) data-prune="all" data-confirm={ "Delete all " (chapters(total)) " from the server?" } title="Delete all downloads" {
                            (act(icon!("trash3"), "Delete all"))
                        }
                    }
                    ul {
                        @for title in stored {
                            li class="flex items-center gap-1 border-b border-line py-1" data-id=(title.id) {
                                div class="min-w-0 flex-1" {
                                    a class="block truncate hover:text-obi" href={ "/m/" (title.id) } { (title.title) }
                                    p class="text-xs text-mute" { (chapters(title.total)) @if title.read > 0 { ", " (title.read) " read" } }
                                }
                                @if title.read > 0 {
                                    button class=(BUTTON) data-prune="read" data-confirm={ "Delete the read chapters of " (title.title) "?" }
                                        aria-label={ "Delete read chapters of " (title.title) } title="Delete read" { (act(icon!("trash3"), "Read")) }
                                }
                                button class=(BUTTON) data-prune="all" data-confirm={ "Delete every downloaded chapter of " (title.title) "?" }
                                    aria-label={ "Delete all downloads of " (title.title) } title="Delete all" { (act(icon!("trash3"), "All")) }
                            }
                        }
                    }
                }
            }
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
