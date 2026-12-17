//! HTML for history, bookmarks and moving a title.
use crate::automation::{Config, AHEAD_CHOICES};
use crate::library::encode;
use crate::migrate::Plan;
use crate::suwayomi::{Category, Manga, SourceInfo, Update};
use crate::updates::Day;
use crate::views::{layout, Frame, Place, BUTTON, EMPTY, FIELD, PRIMARY};
use maud::{html, Markup, PreEscaped};

macro_rules! icon {
    ($name:literal) => {
        PreEscaped(include_str!(concat!("../assets/icons/", $name, ".svg")))
    };
}

pub fn history(days: &[Day], older: Option<usize>, frame: &Frame) -> Markup {
    layout("History", Place::History, frame, &Default::default(), html! {
        main class="max-w-5xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "History" }
            @if days.is_empty() { p class=(EMPTY) { "Chapters you read show up here." } }
            (day_list(days))
            @if let Some(from) = older { p class="pt-8 text-center" { a class=(BUTTON) href={ "/history?from=" (from) } { "Show older" } } }
        }
    })
}

pub fn bookmarks(days: &[Day], frame: &Frame) -> Markup {
    layout("Bookmarks", Place::Bookmarks, frame, &Default::default(), html! {
        main class="max-w-5xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Bookmarks" }
            @if days.is_empty() { p class=(EMPTY) { "Bookmark a chapter from its menu or from the reader to find it here." } }
            (day_list(days))
        }
    })
}

fn day_list(days: &[Day]) -> Markup {
    html! {
        @for day in days {
            section class="mt-8" {
                @if !day.label.is_empty() { h2 class="border-b border-line pb-2 font-bold" { (day.label) } }
                ul class="gap-x-8 lg:grid lg:grid-cols-2" { @for group in &day.groups { (title_row(group)) } }
            }
        }
    }
}

const CHAPTERS_PER_TITLE: usize = 3;

fn title_row(group: &[Update]) -> Markup {
    let manga = &group[0].manga;
    html! {
        li class="flex gap-4 py-3" {
            a href={ "/m/" (manga.id) } tabindex="-1" aria-hidden="true" class="cover w-14 shrink-0 self-start" {
                img src={ "/cover/" (manga.id) } alt="" width="320" height="480" loading="lazy" decoding="async";
            }
            div class="min-w-0 flex-1" {
                a href={ "/m/" (manga.id) } class="block truncate font-semibold hover:text-obi" { (manga.title) }
                div class="mt-1 flex flex-wrap gap-2 text-sm" {
                    @for chapter in group.iter().take(CHAPTERS_PER_TITLE) {
                        a href={ "/r/" (chapter.id) } class="chapter-link inline-flex min-h-11 max-w-full items-center rounded-md bg-panel px-3 hover:bg-raised" data-read[chapter.is_read] {
                            span class="truncate" { (chapter.name) @if !chapter.is_read && chapter.last_page_read > 0 { ", page " (chapter.last_page_read + 1) } }
                        }
                    }
                    @if group.len() > CHAPTERS_PER_TITLE { span class="inline-flex min-h-11 items-center px-2 text-mute" { (group.len() - CHAPTERS_PER_TITLE) " more" } }
                }
            }
        }
    }
}

/// Choosing the new source for a title.
pub fn move_search(manga: &Manga, search: &str, is_loose: bool, sources: &[SourceInfo], frame: &Frame) -> Markup {
    let path = format!("/m/{}/move", manga.id);
    layout("Move to another source", Place::Manga, frame, &Default::default(), html! {
        main class="max-w-6xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            a class={ (BUTTON) " -ml-3" } href={ "/m/" (manga.id) } data-back { (icon!("arrow-left")) "Back" }
            h1 class="text-2xl font-bold tracking-tight text-balance" { "Move " (manga.title) }
            p class="mt-2 max-w-prose text-sm text-mute" { "Pick the same title in another source. Read chapters, bookmarks and categories come along." }
            form action=(path) role="search" class="mt-4 flex max-w-2xl gap-2" {
                input name="q" type="search" required autocomplete="off" aria-label="Title to look for" value=(search) class={ (FIELD) " flex-1" };
                button class=(PRIMARY) aria-label="Search" { (icon!("search")) }
            }
            (crate::views_browse::exactness(&format!("{path}?q={}", encode(search)), is_loose))
            p id="search-state" role="status" class="mt-2 text-sm text-mute" { "Searching " (sources.len()) " sources" }
            div id="search-results" {
                @for source in sources { section hidden data-part={ "/browse/" (source.id) "/part?q=" (encode(search)) "&move=" (manga.id) @if is_loose { "&loose=1" } } {} }
            }
        }
    })
}

/// The last look before a title is moved.
pub fn move_confirm(old: &Manga, new: &Manga, plan: &Plan, frame: &Frame) -> Markup {
    let side = |manga: &Manga, label: &str| html! {
        div class="min-w-0 flex-1" {
            div class="cover max-w-44" { img src={ "/cover/" (manga.id) } alt="" width="320" height="480"; }
            p class="mt-3 text-sm text-mute" { (label) }
            p class="font-semibold leading-snug" { (manga.title) }
            p class="text-sm text-mute" { (manga.source.as_ref().map_or("Source not installed", |s| &s.display_name)) }
            p class="text-sm text-mute" { (manga.chapters.nodes.len()) " chapters" }
        }
    };
    let was_read = old.chapters.nodes.iter().filter(|c| c.is_read).count();
    layout("Move to another source", Place::Manga, frame, &Default::default(), html! {
        main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            a class={ (BUTTON) " -ml-3" } href={ "/m/" (old.id) "/move" } data-back { (icon!("arrow-left")) "Back" }
            h1 class="text-2xl font-bold tracking-tight" { "Move this title?" }
            div class="mt-5 flex gap-6" { (side(old, "From")) (side(new, "To")) }
            ul class="mt-6 space-y-2 text-sm" {
                li { "Chapters to mark as read: " (plan.read.len()) ". Read in the old source: " (was_read) "." }
                @if !plan.started.is_empty() { li { "Started chapters that keep their page: " (plan.started.len()) "." } }
                @if !plan.bookmarked.is_empty() { li { "Bookmarks that come along: " (plan.bookmarked.len()) "." } }
                li { "The old title leaves your library. Chapters already downloaded from it stay on the server." }
            }
            @if new.chapters.nodes.is_empty() {
                p class="mt-6 text-sm text-obi" { "The new source has no chapters for this title, so it cannot be moved there." }
            } @else {
                button class={ (PRIMARY) " mt-6" } data-move-from=(old.id) data-move-to=(new.id) { (icon!("shuffle")) "Move title" }
            }
        }
    })
}

/// What the server does by itself. Saved as soon as something changes, by web/app.js.
pub fn automation(config: &Config, categories: &[Category], has_telegram: bool, frame: &Frame) -> Markup {
    let choice = |name: &str, value: &str, label: &str, is_on: bool| {
        html! { label { input type="radio" name=(name) value=(value) autocomplete="off" checked[is_on]; span { (label) } } }
    };
    let heading = "mb-2 text-sm font-semibold";
    layout("Automation", Place::Automation, frame, &Default::default(), html! {
        main class="max-w-2xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Automation" }
            p class="mt-2 text-sm text-mute" { "The server does this by itself, for every device." }
            form id="automation" {
                h2 class="mt-8 border-b border-line pb-2 font-bold" { "Downloads" }
                fieldset class="mt-4" {
                    legend class=(heading) { "While reading, keep the next chapters downloaded" }
                    div class="choices" {
                        @for count in AHEAD_CHOICES {
                            (choice("ahead", &count.to_string(), &if count == 0 { "Off".into() } else { count.to_string() }, config.ahead == count))
                        }
                    }
                    p class="mt-2 text-sm text-mute" { "Works for titles in your library." }
                }
                fieldset class="mt-6" {
                    legend class=(heading) { "Delete those chapters after reading" }
                    div class="choices" { (choice("clean", "", "Keep", !config.clean)) (choice("clean", "1", "Delete", config.clean)) }
                    p class="mt-2 text-sm text-mute" { "Chapters you downloaded yourself or bookmarked are never deleted." }
                }
                h2 class="mt-10 border-b border-line pb-2 font-bold" { "Telegram" }
                @if has_telegram {
                    fieldset class="mt-4" {
                        legend class=(heading) { "Message me about new chapters" }
                        div class="choices" { (choice("notify", "", "Off", !config.notify)) (choice("notify", "1", "On", config.notify)) }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { "Only for these categories" }
                        div class="flex flex-wrap gap-x-6" {
                            @for category in categories {
                                label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                                    input type="checkbox" name="categories" value=(category.id) autocomplete="off" class="size-5 accent-obi" checked[config.categories.contains(&category.id)];
                                    (category.name)
                                }
                            }
                        }
                        p class="text-sm text-mute" { "Tick none to hear about the whole library." }
                    }
                    fieldset class="mt-6" {
                        legend class=(heading) { "Do not disturb" }
                        div class="choices" { (choice("quiet", "", "Off", !config.quiet)) (choice("quiet", "1", "On", config.quiet)) }
                        @let (from, to) = config.quiet_hours();
                        div class="mt-3 flex flex-wrap items-center gap-3 text-sm" {
                            label class="flex items-center gap-2" { "From" input type="time" name="quiet_from" value=(from) required autocomplete="off" class=(FIELD); }
                            label class="flex items-center gap-2" { "to" input type="time" name="quiet_to" value=(to) required autocomplete="off" class=(FIELD); }
                        }
                        p class="mt-2 text-sm text-mute" { "Messages wait until then, and the chapters that came in the meantime arrive in one message. Times are the server's." }
                    }
                    button type="button" id="test-message" class={ (BUTTON) " mt-4 border border-line" } { "Send a test message" }
                } @else {
                    p class="mt-4 text-sm text-mute" { "Set TELEGRAM_BOT_TOKEN and TELEGRAM_CHAT_ID on the server to get messages about new chapters." }
                }
            }
            p id="automation-state" role="status" class="mt-6 text-sm text-mute" {}
        }
    })
}

/// Filled in by web/offline.js. This page is also what the app shows without a connection.
pub fn device(frame: &Frame) -> Markup {
    layout("On this device", Place::Device, frame, &Default::default(), html! {
        main id="device" class="max-w-3xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "On this device" }
            // web/offline.js fills in why, from what web/sw.js found.
            div id="device-offline" hidden class="mt-3 flex flex-wrap items-center gap-3 rounded-md bg-panel p-3 text-sm" {
                p class="min-w-0 flex-1" {
                    span id="device-reason" {} " You can read what is kept here; your progress is sent later."
                }
                button id="device-again" class={ (BUTTON) " border border-line" } { (icon!("arrow-repeat")) "Try again" }
            }
            p id="device-empty" hidden class=(EMPTY) { "Nothing here yet. Open the menu of a chapter and choose Keep on this device." }
            div id="device-tools" hidden class="mt-2 flex min-h-11 items-center justify-between text-sm text-mute" {
                span id="device-total" {}
                button id="device-read" class=(BUTTON) { (icon!("trash3")) "Remove read chapters" }
            }
            div id="device-list" {}
            template id="device-row" {
                h2 class="mt-6 truncate border-b border-line pb-2 font-bold" {}
                div class="flex items-center" {
                    a class="chapter-link flex min-h-12 min-w-0 flex-1 items-center gap-3 px-2" { span class="truncate" {} }
                    span class="size text-xs tabular-nums text-mute" {}
                    button class=(BUTTON) aria-label="Remove from this device" { (icon!("trash3")) }
                }
            }
        }
    })
}
