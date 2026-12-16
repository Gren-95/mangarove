//! All HTML. Tailwind reads the class names from this file.
use crate::library::{Sort, View};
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
pub const READER_JS: &str = include_str!("../web/reader.js");
pub const MANIFEST: &str = include_str!("../web/manifest.json");
pub const ICON: &str = include_str!("../assets/icons/book-half.svg");

/// Changes with the assets, so browsers can cache them forever.
static VERSION: LazyLock<String> = LazyLock::new(|| {
    let mut hasher = DefaultHasher::new();
    (CSS, APP_JS, NAV_JS, READER_JS).hash(&mut hasher);
    format!("{:x}", hasher.finish())
});

macro_rules! icon {
    ($name:literal) => {
        PreEscaped(include_str!(concat!("../assets/icons/", $name, ".svg")))
    };
}

const BUTTON: &str = "inline-flex min-h-11 min-w-11 items-center justify-center gap-2 rounded-lg px-3 text-sm font-medium \
                      text-zinc-200 hover:bg-zinc-800 disabled:opacity-40";
const PRIMARY: &str = "inline-flex min-h-11 items-center justify-center gap-2 rounded-lg bg-rose-600 px-5 text-sm \
                       font-semibold text-white hover:bg-rose-500";

fn layout(title: &str, script: &str, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover";
                meta name="theme-color" content="#09090b";
                title { (title) }
                link rel="stylesheet" href={ "/static/app.css?v=" (*VERSION) };
                link rel="manifest" href="/static/manifest.json" crossorigin="use-credentials";
                link rel="icon" href="/static/icon.svg";
                script defer src={ "/static/nav.js?v=" (*VERSION) } {}
                script defer src={ "/static/" (script) "?v=" (*VERSION) } {}
            }
            body class="min-h-dvh bg-zinc-950 text-zinc-100 antialiased" { (body) }
        }
    }
}

fn top_bar(content: Markup) -> Markup {
    html! {
        header class="sticky top-0 z-10 border-b border-zinc-800 bg-zinc-950" {
            div class="mx-auto flex max-w-7xl items-center gap-2 px-3 py-2" { (content) }
        }
    }
}

pub fn failure() -> Markup {
    layout("Something went wrong", "app.js", html! {
        main class="mx-auto max-w-md space-y-4 p-8 text-center" {
            h1 class="text-xl font-semibold" { "This did not load" }
            p class="text-zinc-400" { "Suwayomi or the manga source did not answer. Try again in a moment." }
            div class="flex justify-center gap-2" {
                button class=(PRIMARY) data-reload { "Try again" }
                a class=(BUTTON) href="/" { "Library" }
            }
        }
    })
}

const TAB: &str = "inline-flex min-h-11 shrink-0 items-center gap-2 rounded-lg px-4 text-sm text-zinc-400 hover:bg-zinc-900 \
                   aria-[current]:bg-zinc-800 aria-[current]:text-zinc-100";

pub fn library(cards: &[Card], total: usize, tabs: &[(usize, Category)], view: &View) -> Markup {
    let (category, sort) = (view.category, view.sort);
    let has_match = cards.iter().any(|card| view.matches(&card.title));
    layout("Library", "app.js", html! {
        (top_bar(html! {
            h1 class="sr-only" { "Library" }
            label class="flex min-h-11 flex-1 items-center gap-2 rounded-lg bg-zinc-900 px-3 text-zinc-400" {
                (icon!("search"))
                input id="filter" type="search" placeholder={ "Search " (cards.len()) " titles" } aria-label="Search library"
                    autocomplete="off" value=(view.search) class="w-full bg-transparent text-base text-zinc-100 outline-none";
            }
            a class=(BUTTON) href="/updates" aria-label="Updates" title="Updates" { (icon!("bell")) }
            a class=(BUTTON) href="/downloads" aria-label="Downloads" { (icon!("download")) }
        }))
        main class="mx-auto max-w-7xl p-3" {
            nav class="flex gap-1 overflow-x-auto" aria-label="Categories" {
                a href=(view.link(None, sort)) aria-current=[category.is_none().then_some("true")] class=(TAB) {
                    "All" span class="text-xs text-zinc-500" { (total) }
                }
                @for (count, tab) in tabs {
                    a href=(view.link(Some(tab.id), sort)) aria-current=[(category == Some(tab.id)).then_some("true")] class=(TAB) {
                        (tab.name) span class="text-xs text-zinc-500" { (count) }
                    }
                }
                a href="/categories" class=(TAB) aria-label="Edit categories" title="Edit categories" { (icon!("pencil")) }
            }
            nav class="mb-3 flex gap-1 overflow-x-auto" aria-label="Sort" {
                @for (value, _, label) in Sort::ALL {
                    a href=(view.link(category, value)) aria-current=[(value == sort).then_some("true")] class=(TAB) { (label) }
                }
            }
            ul id="cards" class="grid grid-cols-3 gap-3 sm:grid-cols-4 md:grid-cols-6 lg:grid-cols-8" {
                @for (i, card) in cards.iter().enumerate() {
                    li class="card" data-title=(card.title.to_lowercase()) hidden[!view.matches(&card.title)] {
                        a href={ "/m/" (card.id) } class="block" {
                            div class="relative overflow-hidden rounded-lg bg-zinc-900" {
                                img src={ "/cover/" (card.id) } alt="" width="320" height="480" decoding="async"
                                    loading=[(i >= 16).then_some("lazy")] class="aspect-[2/3] w-full object-cover";
                                @if card.unread_count > 0 {
                                    span class="absolute left-1 top-1 rounded bg-rose-600 px-1.5 text-xs font-semibold text-white" {
                                        (card.unread_count) span class="sr-only" { " unread" }
                                    }
                                }
                                @if card.download_count > 0 {
                                    span class="absolute right-1 top-1 rounded bg-zinc-950/80 p-1 text-xs" title="Has downloads" { (icon!("download")) }
                                }
                            }
                            p class="mt-1 line-clamp-2 text-sm leading-tight text-zinc-300" { (card.title) }
                        }
                    }
                }
            }
            p id="none" hidden[has_match] class="p-8 text-center text-zinc-400" { "No titles match." }
        }
    })
}

pub fn manga(manga: &Manga, categories: &[Category]) -> Markup {
    let chapters = &manga.chapters.nodes;
    let unread = chapters.iter().filter(|c| !c.is_read).count();
    let started = chapters.iter().any(|c| c.is_read || c.last_page_read > 0);
    layout(&manga.title, "app.js", html! {
        (top_bar(html! {
            a class=(BUTTON) href="/" data-back aria-label="Back" { (icon!("arrow-left")) }
            p class="flex-1 truncate font-medium" { (manga.title) }
            a class=(BUTTON) href="/downloads" aria-label="Downloads" { (icon!("download")) }
        }))
        main class="mx-auto max-w-4xl p-4" {
            div class="flex gap-4" {
                img src={ "/cover/" (manga.id) } alt="" width="320" height="480" class="h-48 w-32 shrink-0 rounded-lg bg-zinc-900 object-cover";
                div class="min-w-0 space-y-2" {
                    h1 class="text-xl font-semibold" { (manga.title) }
                    p class="text-sm text-zinc-400" {
                        @if let Some(author) = manga.author.as_deref().filter(|a| !a.is_empty()) { (author) " · " }
                        (status(&manga.status))
                        @if let Some(source) = &manga.source { " · " (source.display_name) }
                    }
                    p class="text-sm text-zinc-400" { (chapters.len()) " chapters, " (unread) " unread" }
                    @if !chapters.is_empty() {
                        a class=(PRIMARY) href={ "/m/" (manga.id) "/continue" } {
                            (icon!("play-fill")) @if started { "Continue" } @else { "Start reading" }
                        }
                    }
                }
            }
            @if let Some(text) = manga.description.as_deref().filter(|d| !d.is_empty()) {
                details class="mt-4 text-sm text-zinc-300" {
                    summary class="cursor-pointer py-2 text-zinc-400" { "About" }
                    p class="whitespace-pre-line" { (text) }
                    @if !manga.genre.is_empty() { p class="mt-2 text-zinc-400" { (manga.genre.join(", ")) } }
                }
            }
            fieldset id="categories" data-manga=(manga.id) class="mt-4 flex flex-wrap items-center gap-2" {
                legend class="sr-only" { "Categories" }
                @for category in categories.iter().filter(|c| c.id != DEFAULT_CATEGORY) {
                    label class="inline-flex min-h-11 cursor-pointer items-center gap-2 rounded-lg bg-zinc-900 px-3 text-sm text-zinc-300" {
                        input type="checkbox" value=(category.id) autocomplete="off" class="size-4 accent-rose-600"
                            checked[manga.categories.nodes.iter().any(|c| c.id == category.id)];
                        (category.name)
                    }
                }
            }
            div class="mt-4 flex flex-wrap items-center gap-1 border-b border-zinc-800 pb-2" {
                h2 class="flex-1 font-semibold" { "Chapters" }
                button class=(BUTTON) data-download-next="5" { (icon!("cloud-download")) "Next 5" }
                button class=(BUTTON) data-download-next="9999" { (icon!("cloud-download")) "All unread" }
            }
            ul id="chapters" {
                @for chapter in chapters.iter().rev() { (chapter_row(chapter)) }
            }
        }
    })
}

fn chapter_row(chapter: &Chapter) -> Markup {
    html! {
        li class="chapter flex items-center border-b border-zinc-900" data-id=(chapter.id) data-read[chapter.is_read] data-saved[chapter.is_downloaded] {
            a href={ "/r/" (chapter.id) } class="min-w-0 flex-1 py-3" {
                span class="name block truncate" { (chapter.name) }
                span class="block truncate text-xs text-zinc-500" {
                    @if !chapter.is_read && chapter.last_page_read > 0 { "Page " (chapter.last_page_read + 1) " · " }
                    (chapter.scanlator.as_deref().unwrap_or(""))
                }
            }
            button class=(BUTTON) data-toggle="read" aria-label="Toggle read" title="Toggle read" { (icon!("check2")) }
            button class={ (BUTTON) " when-unsaved" } data-do="download" aria-label="Download" title="Download" { (icon!("cloud-download")) }
            button class={ (BUTTON) " when-saved" } data-do="delete" aria-label="Delete download" title="Delete download" { (icon!("trash3")) }
        }
    }
}

fn status(raw: &str) -> &'static str {
    match raw {
        "ONGOING" => "Ongoing",
        "COMPLETED" | "PUBLISHING_FINISHED" => "Completed",
        "ON_HIATUS" => "On hiatus",
        "CANCELLED" => "Cancelled",
        "LICENSED" => "Licensed",
        _ => "Unknown status",
    }
}

pub fn reader(manga: &Manga, first: Markup) -> Markup {
    layout(&manga.title, "reader.js", html! {
        header id="top" class="bar top-0 border-b" {
            a class=(BUTTON) href={ "/m/" (manga.id) } data-back aria-label="Back" { (icon!("arrow-left")) }
            div class="min-w-0 flex-1" {
                p class="truncate text-sm font-medium" { (manga.title) }
                p id="where" class="truncate text-xs text-zinc-400" {}
            }
            select id="quality" aria-label="Image quality" class="min-h-11 rounded-lg bg-zinc-900 px-2 text-sm text-zinc-200" {
                option value="original" { "Original" }
                option value="medium" { "Medium" }
                option value="low" { "Low" }
            }
            button id="save" class=(BUTTON) aria-label="Download chapter" title="Download chapter" { (icon!("cloud-download")) }
        }
        main id="strip" class="mx-auto max-w-3xl" { (first) }
        p id="end" hidden class="p-12 text-center text-zinc-400" { "You are up to date." }
        div id="stuck" hidden class="p-12 text-center" {
            p class="mb-4 text-zinc-400" { "The next chapter did not load." }
            button id="again" class=(PRIMARY) { (icon!("arrow-counterclockwise")) "Try again" }
        }
        footer id="bottom" class="bar bottom-0 border-t" {
            a id="prev" class=(BUTTON) aria-label="Previous chapter" { (icon!("arrow-left")) }
            p id="count" class="flex-1 text-center text-sm tabular-nums text-zinc-300" {}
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
            data-prev=[previous] data-next=[next] data-read[chapter.is_read] data-saved[chapter.is_downloaded] {
            h2 class="py-6 text-center text-sm text-zinc-500" { (chapter.name) }
            @for (page, size) in sizes.iter().enumerate() {
                img class={ "page" @if size.is_none() { " unsized" } } alt={ "Page " (page + 1) } decoding="async"
                    width=[size.map(|s| s.0)] height=[size.map(|s| s.1)]
                    data-src={ "/img/" (manga.id) "/" (chapter.source_order) "/" (page) "?c=" (chapter.id) };
            }
        }
    }
}

pub fn updates(days: &[Day], status: &Check, older: Option<usize>) -> Markup {
    layout("Updates", "app.js", html! {
        (top_bar(html! {
            a class=(BUTTON) href="/" data-back aria-label="Back" { (icon!("arrow-left")) }
            h1 class="flex-1 font-medium" { "Updates" }
            a class=(BUTTON) href="/downloads" aria-label="Downloads" { (icon!("download")) }
        }))
        main class="mx-auto max-w-4xl p-4" {
            div id="check" aria-live="polite" { (check(status)) }
            @if days.is_empty() { p class="p-8 text-center text-zinc-400" { "No new chapters here." } }
            @for day in days {
                h2 class="pb-1 pt-6 text-sm font-semibold text-zinc-400" { (day.label) }
                ul {
                    @for group in &day.groups { (update_row(group)) }
                }
            }
            @if let Some(from) = older {
                p class="py-6 text-center" { a class=(BUTTON) href={ "/updates?from=" (from) } { "Older" } }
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
        li class="update flex gap-3 border-b border-zinc-900 py-2" {
            a href={ "/m/" (manga.id) } tabindex="-1" aria-hidden="true" class="shrink-0" {
                img src={ "/cover/" (manga.id) } alt="" width="320" height="480" loading="lazy" decoding="async" class="h-18 w-12 rounded bg-zinc-900 object-cover";
            }
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="block truncate font-medium" { (manga.title) }
                @for chapter in shown {
                    a href={ "/r/" (chapter.id) } class="chapter-link flex min-h-11 items-center text-sm text-zinc-300" data-read[chapter.is_read] {
                        span class="truncate" { (chapter.name) }
                        @if chapter.is_read { span class="sr-only" { " (read)" } }
                    }
                }
                @if group.len() > CHAPTERS_PER_UPDATE {
                    a href={ "/m/" (manga.id) } class="block py-2 text-sm text-zinc-500" { (group.len() - CHAPTERS_PER_UPDATE) " more" }
                }
            }
        }
    }
}

pub fn check(status: &Check) -> Markup {
    let last = status.last.and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok());
    html! {
        div class="flex items-center gap-3" data-running[status.is_running] {
            div class="min-w-0 flex-1 text-sm text-zinc-400" {
                @if status.is_running {
                    p { "Checking " (status.finished) " of " (status.total) }
                    progress class="mt-1 h-1 w-full" max=(status.total.max(1)) value=(status.finished) {}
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
            details class="text-sm text-zinc-400" {
                summary class="cursor-pointer py-2" { (status.failed.len()) " titles could not be checked" }
                ul class="pb-2" {
                    @for manga in &status.failed {
                        li { a href={ "/m/" (manga.id) } class="block truncate py-2 text-zinc-300" { (manga.title) } }
                    }
                }
            }
        }
    }
}

pub fn categories(categories: &[Category]) -> Markup {
    let own: Vec<_> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY).collect();
    layout("Categories", "app.js", html! {
        (top_bar(html! {
            a class=(BUTTON) href="/" data-back aria-label="Back" { (icon!("arrow-left")) }
            h1 class="flex-1 font-medium" { "Categories" }
        }))
        main class="mx-auto max-w-2xl p-4" {
            form id="new-category" class="flex gap-2" {
                input name="name" required maxlength="60" autocomplete="off" aria-label="New category" placeholder="New category"
                    class="min-h-11 min-w-0 flex-1 rounded-lg bg-zinc-900 px-3 text-base outline-none";
                button class=(PRIMARY) { (icon!("plus-lg")) "Add" }
            }
            @if own.is_empty() { p class="p-8 text-center text-zinc-400" { "No categories yet." } }
            ul class="mt-4" {
                @for (i, category) in own.iter().enumerate() {
                    li class="flex items-center border-b border-zinc-900" data-id=(category.id) data-name=(category.name) {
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

pub fn downloads(queue: &[Download]) -> Markup {
    layout("Downloads", "app.js", html! {
        (top_bar(html! {
            a class=(BUTTON) href="/" data-back aria-label="Back" { (icon!("arrow-left")) }
            h1 class="flex-1 font-medium" { "Downloads" }
        }))
        main id="queue" data-poll="/downloads/list" class="mx-auto max-w-4xl p-4" { (download_list(queue)) }
    })
}

pub fn download_list(queue: &[Download]) -> Markup {
    html! {
        @if queue.is_empty() { p class="p-8 text-center text-zinc-400" { "Nothing is downloading." } }
        ul {
            @for item in queue {
                li class="flex items-center gap-3 border-b border-zinc-900 py-2" data-id=(item.chapter.id) {
                    div class="min-w-0 flex-1" {
                        a class="block truncate" href={ "/m/" (item.manga.id) } { (item.manga.title) }
                        p class="truncate text-sm text-zinc-400" {
                            (item.chapter.name) @if item.state == "ERROR" { " · failed" }
                        }
                        progress class="mt-1 h-1 w-full" max="100" value=((item.progress * 100.0).round() as i64) {}
                    }
                    button class=(BUTTON) data-do="cancel" aria-label="Cancel download" { (icon!("x-lg")) }
                }
            }
        }
    }
}
