//! Switching notifications on for a device, and what the app shows when a push arrives.
use crate::app::*;
use crate::ui::*;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/api/push/subscribe", post(subscribe))
        .route("/api/push/remove", post(remove))
        .route("/api/push/test", post(test))
        .route("/api/push/latest", get(latest))
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

#[derive(Deserialize)]
pub struct Subscribe {
    endpoint: String,
}

pub async fn subscribe(State(app): Shared, headers: HeaderMap, Json(body): Json<Subscribe>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let agent = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    match app.push.add(&body.endpoint, &crate::push::device_name(agent), now()) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(cause) => (StatusCode::UNPROCESSABLE_ENTITY, cause).into_response(),
    }
}

#[derive(Deserialize)]
pub struct Which {
    /// The device's address, or its short name from the list.
    device: String,
}

pub async fn remove(State(app): Shared, headers: HeaderMap, Json(body): Json<Which>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(app.push.remove(&body.device))
}

/// A notification to one device, to see that it arrives.
pub async fn test(State(app): Shared, headers: HeaderMap, Json(body): Json<Which>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    // What the notification says is in the language of messages.
    let language = app.automation.config().await.language;
    let text = crate::i18n::within(&language, async { tr!("message-push-test") }).await;
    let note = crate::push::Note { title: "Mangarove".into(), body: text, url: "/settings#automation".into(), count: 0 };
    match app.push.send(note, Some(&body.device), now()).await {
        Ok(0) => (StatusCode::NOT_FOUND, tr!("automation-push-not-on")).into_response(),
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(cause) => (StatusCode::BAD_GATEWAY, cause).into_response(),
    }
}

/// What the last push was about, for the app that just got it (web/sw.js).
pub async fn latest(State(app): Shared) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(app.push.latest())).into_response()
}

/// "18 December 2026".
fn day(seconds: i64) -> String {
    jiff::Timestamp::from_second(seconds).map_or_else(|_| tr!("automation-push-some-time"), |t| crate::i18n::date_at("day-month-year", t))
}

/// The switch for this device and the list of devices. Part of the automation settings, but not
/// of its form: web/automation.js does the work.
pub fn push_settings(push: &crate::push::Push) -> Html {
    let devices = push.devices();
    html! {
        h3 class="mt-8 font-semibold" { (tr!("automation-push")) }
        @match push.public_key() {
            None => p class="mt-2 text-sm text-highlight" { (tr!("automation-push-no-key")) },
            Some(key) => div id="push" class="mt-2 text-sm" data-key=(key) {
                p id="push-state" role="status" { (tr!("automation-push-looking")) }
                div class="mt-2 flex flex-wrap gap-2" {
                    button type="button" id="push-switch" class={ (BUTTON) " border border-line" } hidden { (tr!("automation-push-switch-on")) }
                    button type="button" id="push-test" class=(BUTTON) hidden { (tr!("automation-push-test")) }
                }
                p class="mt-2 text-muted" { (tr!("automation-push-help")) }
                @if !devices.is_empty() {
                    p class="mt-4 font-semibold" { (tr!("automation-push-devices")) }
                    ul id="push-devices" class="mt-1" {
                        @for device in &devices {
                            li class="flex min-h-11 items-center gap-3" data-device=(device.id()) {
                                span class="flex-1" { (device.name) span class="text-muted" { (tr!("automation-push-since", day = day(device.added))) } }
                                button type="button" class=(BUTTON) data-push-remove=(device.id()) aria-label=(tr!("automation-push-remove-label", device = &device.name)) { (icon!("x-lg")) (tr!("automation-push-remove")) }
                            }
                        }
                    }
                }
            }
        }
    }
}
