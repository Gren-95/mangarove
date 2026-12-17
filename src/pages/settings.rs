//! Settings: this device, the reader, the menu, what the server does by itself, and About.
use crate::app::*;
use crate::settings::Settings;
use crate::ui::*;
use axum::{extract::State, http::{header, HeaderMap}, response::Response, routing::get, response::IntoResponse, Router};
use maud::html;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/settings", get(settings_page))
}

pub async fn settings_page(State(app): Shared, settings: Settings, headers: HeaderMap) -> Result<Response, Failure> {
    let (config, categories) = (app.automation.config().await, app.api.categories().await?);
    let has_telegram = app.automation.has_telegram();
    let frame = app.frame(settings).await;
    let version = app.api.version().await.ok();
    let link = |id: &str, label: &str| html! { a class=(CHIP) href={ "#" (id) } { (label) } };
    let site = if app.public_url.is_empty() {
        let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("localhost");
        let scheme = headers.get("x-forwarded-proto").and_then(|h| h.to_str().ok()).unwrap_or("http");
        format!("{scheme}://{host}")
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
                (link("device", "This device")) (link("reader", "Reader")) (link("menu", "Menu")) (link("categories", "Categories")) (link("automation", "Automation")) (link("feeds", "Feeds")) (link("about", "About"))
            }
            (device_settings(&frame, false))
            section id="menu" class="settings-section" {
                h2 { "Menu" }
                (menu_editor(&frame.settings))
            }
            (crate::pages::categories::categories_editor(&categories))
            (crate::pages::automation::automation_settings(&config, &categories, has_telegram))
            section id="feeds" class="settings-section" {
                h2 { "Feeds and dashboards" }
                p class="text-sm text-mute" {
                    "Feed readers and dashboards cannot sign in, so they get an address with a long secret key in it. "
                    "It only opens the feed, the status and covers, only for reading."
                }
                @if key.is_some() {
                    div data-unit {
                    h3 class="mt-4 text-sm font-semibold" { "New chapters, as an Atom feed" }
                    (address("updates.xml"))
                    p class="mt-1 text-xs text-mute" { "Add " code { "?group=1" } " for one entry per title, or " code { "?category=<id>" } " for one category:" }
                    ul class="text-xs text-mute" {
                        @for (_, c) in frame.tabs.iter().filter(|(_, c)| c.id != crate::suwayomi::DEFAULT_CATEGORY) { li { (c.name) ": " code { "?category=" (c.id) } } }
                    }
                    }
                    div data-unit {
                    h3 class="mt-4 text-sm font-semibold" { "Status for dashboards, as JSON" }
                    (address("status.json"))
                    }
                    div class="mt-4 flex flex-wrap gap-2" {
                        button class=(BUTTON) data-feed-key="new" data-confirm="Make a new address? The old one stops working." { (icon!("arrow-repeat")) "Make a new one" }
                        button class=(BUTTON) data-feed-key="remove" data-confirm="Remove the address? Feeds and dashboards stop working." { (icon!("x-lg")) "Remove" }
                    }
                } @else {
                    button class={ (BUTTON) " mt-4 border border-line" } data-feed-key="new" { (icon!("plus-lg")) "Make an address" }
                }
            }
            section id="about" class="settings-section" {
                h2 { "About Mangarove" }
                (about(about_facts(version.as_deref(), &frame)))
            }
        }
    })
    .into_response())
}
