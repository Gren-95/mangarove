//! Settings: this device, the reader, the menu, what the server does by itself, and About.
use crate::app::*;
use crate::settings::Settings;
use crate::ui::*;
use axum::{extract::State, http::HeaderMap, response::Response, routing::get, response::IntoResponse, Router};
use maud::html;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/settings", get(settings_page))
}

pub async fn settings_page(State(app): Shared, settings: Settings, headers: HeaderMap) -> Result<Response, Failure> {
    let (config, categories) = (app.automation.config().await, app.api.categories().await?);
    let frame = app.frame(settings).await;
    let version = app.api.version().await.ok();
    let trackers = app.api.trackers().await;
    let link = |id: &str, label: &str| {
        let symbol = match id {
            "device" => icon!("phone"), "reader" => icon!("book"), "menu" => icon!("list"), "categories" => icon!("collection"),
            "privacy" => icon!("lock"), "automation" => icon!("lightning-charge"), "trackers" => icon!("bookmark-check-fill"), "feeds" => icon!("rss"),
            "data" => icon!("database"), _ => icon!("info-circle"),
        };
        html! { a class=(CHIP) href={ "#" (id) } { (symbol) (label) } }
    };
    let site = if app.public_url.is_empty() {
        asked_site(&headers)
    } else {
        app.public_url.clone()
    };
    let key = app.feed_key.get();
    let address = |path: &str| html! {
        @if let Some(key) = &key {
            @let url = format!("{site}/feed/{key}/{path}");
            div class="flex items-center gap-1" {
                input class={ (FIELD) " min-w-0 flex-1 font-mono text-xs" } readonly value=(url) aria-label="Address" autocomplete="off";
                button class=(BUTTON) data-copy=(url) title="Copy" { (icon!("check2-circle")) "Copy" }
            }
        }
    };
    Ok(layout("Settings", Place::Settings, &frame, &Default::default(), &["automation.js", "categories.js", "settings.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Settings" }
            div class="relative mt-4" {
                span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-muted" { (icon!("search")) }
                input id="settings-search" type="search" placeholder="Search settings" aria-label="Search settings" autocomplete="off" class={ (FIELD) " w-full pl-10" };
            }
            p id="settings-none" hidden class=(EMPTY) { "No settings match. Try another word." }
            nav class="-ml-1 mt-2 flex flex-wrap gap-1" aria-label="Sections" {
                (link("device", "This device")) (link("reader", "Reader")) (link("menu", "Menu")) (link("categories", "Categories")) (link("privacy", "Private")) (link("automation", "Automation")) (link("trackers", "Trackers")) (link("feeds", "Feeds")) (link("data", "Saved data")) (link("about", "About"))
            }
            (device_settings(&frame, false))
            details id="menu" class="settings-section" {
                (section_head(icon!("list"), "Menu"))
                (menu_editor(&frame.settings))
            }
            (crate::pages::categories::categories_editor(&categories, &frame.privacy))
            (crate::pages::privacy::privacy_section(&frame.privacy))
            (crate::pages::automation::automation_settings(&config, &categories, &app.automation.telegram, &app.push, &app.webhooks.list(), &frame.privacy, &app.scanners))
            (crate::pages::tracking::trackers_settings(&trackers))
            details id="feeds" class="settings-section" {
                (section_head(icon!("rss"), "Feeds and dashboards"))
                p class="text-sm text-muted" {
                    "Feed readers and dashboards cannot sign in, so they get an address with a long secret key in it. "
                    "It only opens the feed, the status and covers, only for reading."
                }
                @if key.is_some() {
                    div data-unit {
                    h3 class="setting-legend mt-4" { (icon!("rss")) "New chapters, as an Atom feed" }
                    (address("updates.xml"))
                    p class="mt-1 text-xs text-muted" { "Add " code { "?group=1" } " for one entry per title, or " code { "?category=<id>" } " for one category:" }
                    ul class="text-xs text-muted" {
                        @for (_, c) in frame.tabs.iter().filter(|(_, c)| c.id != crate::suwayomi::DEFAULT_CATEGORY) { li { (c.name) ": " code { "?category=" (c.id) } } }
                    }
                    }
                    div data-unit {
                    h3 class="setting-legend mt-4" { (icon!("calendar3")) "Expected and released chapters, as a calendar" }
                    (address("calendar.ics"))
                    p class="mt-1 text-xs text-muted" { "Subscribe to it in Google Calendar, Apple Calendar or Thunderbird. " code { "?category=<id>" } " works here too." }
                    }
                    div data-unit {
                    h3 class="setting-legend mt-4" { (icon!("bar-chart")) "Status for dashboards, as JSON" }
                    (address("status.json"))
                    }
                    div class="mt-4 flex flex-wrap gap-2" {
                        button class=(BUTTON) data-feed-key="new" data-yes="Make a new one" data-confirm="Make a new address? The old one stops working." { (icon!("arrow-repeat")) "Make a new one" }
                        button class=(BUTTON) data-feed-key="remove" data-yes="Remove" data-confirm="Remove the address? Feeds and dashboards stop working." { (icon!("x-lg")) "Remove" }
                    }
                } @else {
                    button class={ (BUTTON) " mt-4 border border-line" } data-feed-key="new" { (icon!("plus-lg")) "Make an address" }
                }
            }
            details id="data" class="settings-section" {
                (section_head(icon!("database"), "Saved data"))
                @for text in crate::store::notices() {
                    p class="mb-3 text-sm text-highlight" role="alert" { (icon!("exclamation-triangle")) " " (text) }
                }
                div data-unit {
                    p class="text-sm text-muted" { "The settings of this device and of automation, in one file: to keep, or to carry to another device or another Mangarove." }
                    div class="mt-3 flex flex-wrap gap-2" {
                        button class={ (BUTTON) " border border-line" } id="export" data-automation=(serde_json::to_string(&config).unwrap_or_default()) { (icon!("download")) "Export" }
                        label class={ (BUTTON) " cursor-pointer border border-line" } {
                            (icon!("upload")) "Import"
                            input id="import" type="file" accept=".json,application/json" class="sr-only" autocomplete="off";
                        }
                    }
                }
                div data-unit {
                    h3 class="setting-legend mt-5" { (icon!("database")) "Backups" }
                    p class="mt-1 text-sm text-muted" {
                        "Mangarove keeps its own data in its data folder: automation, which downloads it made itself, titles being moved, the feed key and small covers. "
                        "Copy that folder to back it up. Reading progress, categories, notes and the library itself are kept by Suwayomi, so back up Suwayomi too."
                    }
                    a id="maintenance-link" class={ (BUTTON) " -ml-3 mt-2" } href="/maintenance" { (icon!("tools")) "Back up Suwayomi, and other maintenance" }
                }
            }
            details id="about" class="settings-section" {
                (section_head(icon!("info-circle"), "About Mangarove"))
                (about(about_facts(version.as_deref(), &frame)))
                p class="mt-2 text-sm text-muted" { "The Suwayomi version, newer ones, clearing caches and the last errors are on " a class="underline hover:text-fg" href="/maintenance" { "Maintenance" } "." }
                p id="connection-state" class="mt-2 text-sm text-muted" hidden {}
            }
        }
    })
    .into_response())
}
