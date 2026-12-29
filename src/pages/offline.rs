//! What is kept on the device, and moving to a new address.
use crate::app::*;
use crate::settings::Settings;
use crate::ui::*;
use axum::{
    Router,
    extract::{Path, RawQuery, State},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use maud::{Html, html};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/offline", get(offline))
        .route("/not-connected", get(not_connected))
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

pub async fn not_connected(State(app): Shared, settings: Settings) -> Response {
    lost_page(&app.frame(settings).await).into_response()
}

/// Titles this browser leaves out itself, as it alone knows what it keeps.
fn hidden_titles(frame: &Frame) -> String {
    if frame.privacy.is_shown {
        return String::new();
    }
    frame.privacy.titles.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

/// What web/sw.js shows at the address asked for when the server is away and there is no copy of
/// that page; web/offline.js fills it in, and opens the page once the server answers.
pub fn lost_page(frame: &Frame) -> Html {
    layout(
        &tr!("offline-lost-title"),
        Place::Manga,
        frame,
        &Default::default(),
        &[],
        html! {
            main id="lost" class="max-w-xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" data-hidden=(hidden_titles(frame)) {
                h1 class="flex items-center gap-3 text-2xl font-bold tracking-tight" { (icon!("exclamation-octagon")) (tr!("offline-lost-title")) }
                p id="lost-reason" class="mt-4" {}
                p class="mt-2 text-muted" { (tr!("offline-lost-waiting")) }
                div class="mt-6 flex flex-wrap gap-3" {
                    button id="lost-again" class=(PRIMARY) { (icon!("arrow-repeat")) (tr!("offline-try-again")) }
                    a id="lost-kept" hidden class={ (BUTTON) " border border-line" } href="/offline" { (icon!("phone")) span {} }
                }
            }
        },
    )
}

/// Limits for what this device keeps, in bytes; 0 is none (its label is a text).
const DEVICE_LIMITS: [(u64, &str); 6] =
    [(0, ""), (250 << 20, "250 MB"), (500 << 20, "500 MB"), (1 << 30, "1 GB"), (2 << 30, "2 GB"), (5 << 30, "5 GB")];

/// The old address of the site: web/offline.js sends what it still holds, then goes on.
pub fn moved_page(target: &str) -> Html {
    document(
        &tr!("offline-moved-title"),
        &[],
        "",
        &Frame::default(),
        html! {
            main id="moved" data-to=(target) class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
                h1 class="text-2xl font-bold" { (tr!("offline-moved-heading")) }
                p class="text-muted" { (tr!("offline-moved-text")) }
                a class=(PRIMARY) href=(target) { (icon!("arrow-right")) (tr!("offline-moved-go")) }
            }
        },
    )
}

/// Filled in by web/offline.js.
pub fn device_page(frame: &Frame) -> Html {
    layout(
        &tr!("offline-title"),
        Place::Device,
        frame,
        &Default::default(),
        &[],
        html! {
            main id="device" class="max-w-3xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" data-hidden=(hidden_titles(frame)) {
                h1 class=(HEADING) { (tr!("offline-title")) }
                // web/offline.js fills in why, from what web/sw.js found.
                div id="device-offline" hidden class="mt-3 flex flex-wrap items-center gap-3 rounded-md bg-surface p-3 text-sm" {
                    p class="min-w-0 flex-1" {
                        span id="device-reason" {} " " (tr!("offline-still-works"))
                    }
                    button id="device-again" class={ (BUTTON) " border border-line" } { (icon!("arrow-repeat")) (tr!("offline-try-again")) }
                }
                div id="device-empty" hidden { (empty(icon!("phone"), &tr!("offline-empty"), Some(("/", &tr!("common-go-to-library"))))) }
                div id="device-tools" hidden class="mt-2 flex min-h-11 items-center justify-between text-sm text-muted" {
                    span id="device-total" {}
                    button id="device-read" class=(BUTTON) { (icon!("trash3")) (tr!("offline-remove-read")) }
                }
                div id="device-list" {}
                // web/offline.js keeps these in this browser and fills in the space.
                section id="device-rules" class="mt-10" {
                    h2 class="border-b border-line pb-2 font-bold max-md:hidden" { (tr!("offline-space")) }
                    (Fold {
                        key: "space",
                        symbol: icon!("phone"),
                        name: &tr!("offline-space"),
                        note: html! {},
                        everywhere: false,
                        is_open: frame.settings.is_unfolded("space"),
                    }
                    .around(html! {
                    p id="device-space" class="mt-3 text-sm text-muted" {}
                    label class="mt-4 grid gap-1 text-sm font-semibold" {
                        (tr!("offline-limit"))
                        select id="device-limit" class={ (MENU) " w-full font-normal" } autocomplete="off" {
                            @for (bytes, label) in DEVICE_LIMITS { option value=(bytes) { @if bytes == 0 { (tr!("offline-no-limit")) } @else { (label) } } }
                        }
                    }
                    fieldset class="mt-4" {
                        legend class="setting-legend" { (icon!("exclamation-octagon")) (tr!("offline-when-full")) }
                        div class="choices" {
                            label { input type="radio" name="device-full" value="stop" autocomplete="off" checked; span { (tr!("offline-full-stop")) } }
                            label { input type="radio" name="device-full" value="oldest" autocomplete="off"; span { (tr!("offline-full-oldest")) } }
                        }
                    }
                    label class="mt-4 flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                        input id="device-drop-read" type="checkbox" class="size-5 accent-brand" autocomplete="off";
                        (tr!("offline-drop-read"))
                    }
                    }))
                }
                template id="device-row" {
                    h2 class="mt-6 truncate border-b border-line pb-2 font-bold" {}
                    div class="flex items-center" {
                        a class="chapter-link flex min-h-12 min-w-0 flex-1 items-center gap-3 px-2" { span class="truncate" {} }
                        span class="size text-xs tabular-nums text-muted" {}
                        button class=(BUTTON) aria-label=(tr!("offline-remove")) { (icon!("trash3")) }
                    }
                }
            }
        },
    )
}
