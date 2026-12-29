//! Settings: this device, the reader, the menu, what the server does by itself, and About.
use crate::app::*;
use crate::settings::Settings;
use crate::ui::*;
use axum::{Router, extract::State, http::HeaderMap, response::IntoResponse, response::Response, routing::get};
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
        main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            h1 class=(HEADING) { (tr!("common-settings")) }
            div class="relative mt-4" {
                span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-muted" { (icon!("search")) }
                input id="settings-search" type="search" placeholder=(tr!("settings-search")) aria-label=(tr!("settings-search")) autocomplete="off" class={ (FIELD) " w-full pl-10" };
            }
            p id="settings-none" hidden class=(EMPTY) { (tr!("settings-search-none")) }
            // With the built-in login (src/auth.rs): who is signed in, and the way out.
            @if let Some(name) = crate::auth::get().and_then(|auth| auth.name_of(&headers)) {
                form method="post" action="/logout" class="mt-3 flex flex-wrap items-center gap-2 text-sm text-muted" {
                    span class="flex-1" { (tr!("settings-signed-in", user = name)) }
                    button class={ (BUTTON) " border border-line" } { (icon!("box-arrow-right")) (tr!("settings-sign-out")) }
                }
            }
            div class=(PARTS) {
                (device_settings(&frame, false))
                details id="menu" class=(PART) {
                    (section_head(icon!("list"), &tr!("settings-section-menu")))
                    (menu_editor(&frame.settings))
                }
            }
            div class=(PARTS) {
                (crate::pages::categories::categories_editor(&categories, &frame.privacy))
                (crate::pages::privacy::privacy_section(&frame.privacy))
                (hidden_section(&app.hidden.list()))
            }
            div class=(PARTS) {
                (crate::pages::automation::automation_settings(&config, &categories, &app.automation.telegram, &app.push, &app.webhooks.list(), &frame.privacy, &app.scanners))
                (crate::pages::tracking::trackers_settings(&trackers))
                details id="feeds" class=(PART) {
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
            }
            div class=(PARTS) {
                details id="data" class=(PART) {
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
                    div data-unit {
                        h3 class="setting-legend mt-5" { (icon!("compass")) (tr!("settings-setup-again")) }
                        p class="mt-1 text-sm text-muted" { (tr!("settings-setup-again-note")) }
                        button type="button" class={ (BUTTON) " -ml-3 mt-2" } id="setup-again" { (icon!("arrow-counterclockwise")) (tr!("settings-setup-again-button")) }
                    }
                }
                details id="about" class=(PART) {
                    (section_head(icon!("info-circle"), &tr!("settings-section-about")))
                    (about(about_facts(version.as_deref(), &frame)))
                    p class="mt-2 text-sm text-muted" {
                        (tr_html!("settings-about-maintenance", link = html! { a class="underline hover:text-fg" href="/maintenance" { (tr!("settings-about-maintenance-link")) } }))
                    }
                    p id="connection-state" class="mt-2 text-sm text-muted" hidden {}
                }
            }
        }
    })
    .into_response())
}

/// Titles hidden from browsing (src/hidden.rs), to show them again one by one (web/settings.js).
fn hidden_section(hidden: &[crate::hidden::Entry]) -> maud::Html {
    html! {
        details id="hidden" class=(PART) {
            (section_head(icon!("eye-slash"), &tr!("settings-hidden")))
            p class="text-sm text-muted" { (tr!("settings-hidden-about")) }
            p class="mt-3 text-sm" data-hidden-none hidden[!hidden.is_empty()] { (tr!("settings-hidden-none")) }
            @if !hidden.is_empty() {
                p class="mt-3 text-sm font-semibold" data-hidden-count { (tr!("settings-hidden-count", count = hidden.len())) }
                ul class="mt-2 divide-y divide-line" {
                    @for entry in hidden {
                        li class="flex min-h-14 items-center gap-3 py-1" {
                            img src={ "/cover/" (entry.id) } alt="" width="32" height="48" loading="lazy" decoding="async" class="h-12 w-8 shrink-0 rounded object-cover";
                            a href={ "/m/" (entry.id) } class="min-w-0 flex-1 truncate hover:text-highlight" {
                                @if entry.title.is_empty() { (tr!("settings-hidden-untitled")) } @else { (entry.title) }
                            }
                            button type="button" class=(BUTTON) data-unhide=(entry.id) { (icon!("eye")) (tr!("settings-hidden-show")) }
                        }
                    }
                }
            }
        }
    }
}
