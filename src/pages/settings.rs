//! Settings: this device, the reader, the menu, what the server does by itself, and About.
use crate::app::*;
use crate::settings::Settings;
use crate::ui::*;
use axum::{extract::State, http::HeaderMap, response::IntoResponse, response::Response, routing::get, Router};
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
            "device" => icon!("phone"),
            "reader" => icon!("book"),
            "menu" => icon!("list"),
            "categories" => icon!("collection"),
            "privacy" => icon!("lock"),
            "automation" => icon!("lightning-charge"),
            "trackers" => icon!("bookmark-check-fill"),
            "feeds" => icon!("rss"),
            "data" => icon!("database"),
            _ => icon!("info-circle"),
        };
        html! { a class=(CHIP) href={ "#" (id) } { (symbol) (label) } }
    };
    let site = if app.public_url.is_empty() { asked_site(&headers) } else { app.public_url.clone() };
    let key = app.feed_key.get();
    let address = |path: &str| {
        html! {
            @if let Some(key) = &key {
                @let url = format!("{site}/feed/{key}/{path}");
                div class="flex items-center gap-1" {
                    input class={ (FIELD) " min-w-0 flex-1 font-mono text-xs" } readonly value=(url) aria-label=(tr!("settings-feeds-address")) autocomplete="off";
                    button class=(BUTTON) data-copy=(url) title=(tr!("settings-feeds-copy")) { (icon!("check2-circle")) (tr!("settings-feeds-copy")) }
                }
            }
        }
    };
    Ok(layout(&tr!("common-settings"), Place::Settings, &frame, &Default::default(), &["automation.js", "categories.js", "settings.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { (tr!("common-settings")) }
            div class="relative mt-4" {
                span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-muted" { (icon!("search")) }
                input id="settings-search" type="search" placeholder=(tr!("settings-search")) aria-label=(tr!("settings-search")) autocomplete="off" class={ (FIELD) " w-full pl-10" };
            }
            p id="settings-none" hidden class=(EMPTY) { (tr!("settings-search-none")) }
            nav class="-ml-1 mt-2 flex flex-wrap gap-1" aria-label=(tr!("settings-sections")) {
                (link("device", &tr!("settings-section-device"))) (link("reader", &tr!("settings-section-reader"))) (link("menu", &tr!("settings-section-menu")))
                (link("categories", &tr!("settings-chip-categories"))) (link("privacy", &tr!("settings-chip-private"))) (link("automation", &tr!("settings-chip-automation")))
                (link("trackers", &tr!("settings-chip-trackers"))) (link("feeds", &tr!("settings-chip-feeds"))) (link("data", &tr!("settings-section-data"))) (link("about", &tr!("common-about")))
            }
            (device_settings(&frame, false))
            details id="menu" class="settings-section" {
                (section_head(icon!("list"), &tr!("settings-section-menu")))
                (menu_editor(&frame.settings))
            }
            (crate::pages::categories::categories_editor(&categories, &frame.privacy))
            (crate::pages::privacy::privacy_section(&frame.privacy))
            (crate::pages::automation::automation_settings(&config, &categories, &app.automation.telegram, &app.push, &app.webhooks.list(), &frame.privacy, &app.scanners))
            (crate::pages::tracking::trackers_settings(&trackers))
            details id="feeds" class="settings-section" {
                (section_head(icon!("rss"), &tr!("settings-section-feeds")))
                p class="text-sm text-muted" { (tr!("settings-feeds-note")) }
                @if key.is_some() {
                    div data-unit {
                    h3 class="setting-legend mt-4" { (icon!("rss")) (tr!("settings-feeds-updates")) }
                    (address("updates.xml"))
                    p class="mt-1 text-xs text-muted" { (tr_html!("settings-feeds-updates-options", group = html! { code { "?group=1" } }, category = html! { code { "?category=<id>" } })) }
                    ul class="text-xs text-muted" {
                        @for (_, c) in frame.tabs.iter().filter(|(_, c)| c.id != crate::suwayomi::DEFAULT_CATEGORY) { li { (c.name) ": " code { "?category=" (c.id) } } }
                    }
                    }
                    div data-unit {
                    h3 class="setting-legend mt-4" { (icon!("calendar3")) (tr!("settings-feeds-calendar")) }
                    (address("calendar.ics"))
                    p class="mt-1 text-xs text-muted" { (tr_html!("settings-feeds-calendar-note", category = html! { code { "?category=<id>" } })) }
                    }
                    div data-unit {
                    h3 class="setting-legend mt-4" { (icon!("bar-chart")) (tr!("settings-feeds-status")) }
                    (address("status.json"))
                    }
                    div class="mt-4 flex flex-wrap gap-2" {
                        button class=(BUTTON) data-feed-key="new" data-yes=(tr!("settings-feeds-renew")) data-confirm=(tr!("settings-feeds-renew-confirm")) { (icon!("arrow-repeat")) (tr!("settings-feeds-renew")) }
                        button class=(BUTTON) data-feed-key="remove" data-yes=(tr!("settings-feeds-remove")) data-confirm=(tr!("settings-feeds-remove-confirm")) { (icon!("x-lg")) (tr!("settings-feeds-remove")) }
                    }
                } @else {
                    button class={ (BUTTON) " mt-4 border border-line" } data-feed-key="new" { (icon!("plus-lg")) (tr!("settings-feeds-make")) }
                }
            }
            details id="data" class="settings-section" {
                (section_head(icon!("database"), &tr!("settings-section-data")))
                @for text in crate::store::notices() {
                    p class="mb-3 text-sm text-highlight" role="alert" { (icon!("exclamation-triangle")) " " (text) }
                }
                div data-unit {
                    p class="text-sm text-muted" { (tr!("settings-data-note")) }
                    div class="mt-3 flex flex-wrap gap-2" {
                        button class={ (BUTTON) " border border-line" } id="export" data-automation=(serde_json::to_string(&config).unwrap_or_default()) { (icon!("download")) (tr!("settings-data-export")) }
                        label class={ (BUTTON) " cursor-pointer border border-line" } {
                            (icon!("upload")) (tr!("settings-data-import"))
                            input id="import" type="file" accept=".json,application/json" class="sr-only" autocomplete="off";
                        }
                    }
                }
                div data-unit {
                    h3 class="setting-legend mt-5" { (icon!("database")) (tr!("settings-data-backups")) }
                    p class="mt-1 text-sm text-muted" { (tr!("settings-data-backups-note")) }
                    a id="maintenance-link" class={ (BUTTON) " -ml-3 mt-2" } href="/maintenance" { (icon!("tools")) (tr!("settings-data-maintenance")) }
                }
            }
            details id="about" class="settings-section" {
                (section_head(icon!("info-circle"), &tr!("settings-section-about")))
                (about(about_facts(version.as_deref(), &frame)))
                p class="mt-2 text-sm text-muted" {
                    (tr_html!("settings-about-maintenance", link = html! { a class="underline hover:text-fg" href="/maintenance" { (tr!("settings-about-maintenance-link")) } }))
                }
                p id="connection-state" class="mt-2 text-sm text-muted" hidden {}
            }
        }
    })
    .into_response())
}
