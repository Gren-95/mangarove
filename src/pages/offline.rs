//! What is kept on the device, and moving to a new address.
use crate::app::*;
use crate::ui::*;
use crate::settings::Settings;
use axum::{
    extract::{Path, RawQuery, State},
    response::{IntoResponse, Redirect, Response},
    routing::get, Router,
};
use maud::{html, Html};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/offline", get(offline))
        .route("/moved", get(moved))
        .route("/moved/{*path}", get(moved))
}

/// For an old address of the site: the proxy sends page loads here as `/moved/<path>`. Devices
/// first send progress they still hold for the old address, then go on to the same page at
/// `PUBLIC_URL`. Only ever leads there, so it cannot send anyone elsewhere.
pub async fn moved(State(app): Shared, path: Option<Path<String>>, RawQuery(query): RawQuery) -> Response {
    if app.public_url.is_empty() {
        return Redirect::to("/").into_response();
    }
    let path = path.map(|Path(path)| path).unwrap_or_default();
    let query = query.map(|q| format!("?{q}")).unwrap_or_default();
    moved_page(&format!("{}/{}{query}", app.public_url, path.trim_start_matches('/'))).into_response()
}

pub async fn offline(State(app): Shared, settings: Settings) -> Response {
    device_page(&app.frame(settings).await).into_response()
}

/// Limits for what this device keeps, in bytes; 0 is none.
const DEVICE_LIMITS: [(u64, &str); 6] = [(0, "No limit"), (250 << 20, "250 MB"), (500 << 20, "500 MB"), (1 << 30, "1 GB"), (2 << 30, "2 GB"), (5 << 30, "5 GB")];

/// The old address of the site: web/offline.js sends what it still holds, then goes on.
pub fn moved_page(target: &str) -> Html {
    document("Mangarove has moved", &[], "", &Frame::default(), html! {
        main id="moved" data-to=(target) class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
            h1 class="text-2xl font-bold" { "Mangarove has a new address" }
            p class="text-muted" { "Taking you there now. Chapters kept on this device stay at the old address; keep them again there." }
            a class=(PRIMARY) href=(target) { (icon!("arrow-right")) "Go now" }
        }
    })
}

/// Filled in by web/offline.js. This page is also what the app shows without a connection.
pub fn device_page(frame: &Frame) -> Html {
    layout("On this device", Place::Device, frame, &Default::default(), &[], html! {
        // Kept by this browser, so it leaves out titles of private categories itself.
        @let hidden: Vec<String> = if frame.privacy.is_shown { vec![] } else { frame.privacy.titles.iter().map(i64::to_string).collect() };
        main id="device" class="max-w-3xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" data-hidden=(hidden.join(",")) {
            h1 class="text-2xl font-bold tracking-tight" { "On this device" }
            // web/offline.js fills in why, from what web/sw.js found.
            div id="device-offline" hidden class="mt-3 flex flex-wrap items-center gap-3 rounded-md bg-surface p-3 text-sm" {
                p class="min-w-0 flex-1" {
                    span id="device-reason" {} " You can read what is kept here; your progress is sent later."
                }
                button id="device-again" class={ (BUTTON) " border border-line" } { (icon!("arrow-repeat")) "Try again" }
            }
            p id="device-empty" hidden class=(EMPTY) { "Nothing here yet. Open the menu of a chapter and choose Keep on this device." }
            div id="device-tools" hidden class="mt-2 flex min-h-11 items-center justify-between text-sm text-muted" {
                span id="device-total" {}
                button id="device-read" class=(BUTTON) { (icon!("trash3")) "Remove read chapters" }
            }
            div id="device-list" {}
            // web/offline.js keeps these in this browser and fills in the space.
            section id="device-rules" class="mt-10" {
                h2 class="border-b border-line pb-2 font-bold" { "Space on this device" }
                p id="device-space" class="mt-3 text-sm text-muted" {}
                label class="mt-4 grid gap-1 text-sm font-semibold" {
                    "Keep at most"
                    select id="device-limit" class={ (FIELD) " w-full font-normal" } autocomplete="off" {
                        @for (bytes, label) in DEVICE_LIMITS { option value=(bytes) { (label) } }
                    }
                }
                fieldset class="mt-4" {
                    legend class="setting-legend" { (icon!("exclamation-octagon")) "When that is reached" }
                    div class="choices" {
                        label { input type="radio" name="device-full" value="stop" autocomplete="off" checked; span { "Stop and say so" } }
                        label { input type="radio" name="device-full" value="oldest" autocomplete="off"; span { "Remove the oldest read ones" } }
                    }
                }
                label class="mt-4 flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                    input id="device-drop-read" type="checkbox" class="size-5 accent-brand" autocomplete="off";
                    "Remove a chapter from this device once it is read"
                }
            }
            template id="device-row" {
                h2 class="mt-6 truncate border-b border-line pb-2 font-bold" {}
                div class="flex items-center" {
                    a class="chapter-link flex min-h-12 min-w-0 flex-1 items-center gap-3 px-2" { span class="truncate" {} }
                    span class="size text-xs tabular-nums text-muted" {}
                    button class=(BUTTON) aria-label="Remove from this device" { (icon!("trash3")) }
                }
            }
        }
    })
}
