//! Showing and hiding private categories, and their PIN: a section of Settings.
use crate::app::*;
use crate::privacy::{self, Keeper};
use crate::settings::Settings;
use crate::ui::*;
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use maud::{html, Html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/api/privacy", post(change))
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Change {
    Show { #[serde(default)] pin: String, minutes: i64 },
    Hide,
    /// A new PIN; empty for none.
    Pin { pin: String },
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

pub async fn change(State(app): Shared, settings: Settings, headers: HeaderMap, Json(body): Json<Change>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match body {
        Change::Show { pin, minutes } => {
            if !privacy::DURATIONS.contains(&minutes) || pin.chars().count() > privacy::LONGEST_PIN {
                return StatusCode::BAD_REQUEST.into_response();
            }
            let stored = match app.keeper.pin(&app.api).await {
                Ok(stored) => stored,
                Err(cause) => return Failure(cause).into_response(),
            };
            if let Some(stored) = stored {
                if app.keeper.is_resting(now()) {
                    return StatusCode::TOO_MANY_REQUESTS.into_response();
                }
                if !privacy::pin_matches(&stored, &pin) {
                    app.keeper.failed(now());
                    eprintln!("privacy: a wrong PIN");
                    return StatusCode::FORBIDDEN.into_response();
                }
            }
            (StatusCode::NO_CONTENT, [(header::SET_COOKIE, app.keeper.cookie(minutes, now(), is_https(&headers)))]).into_response()
        }
        Change::Hide => (StatusCode::NO_CONTENT, [(header::SET_COOKIE, Keeper::hidden_cookie())]).into_response(),
        Change::Pin { pin } => {
            let pin = pin.trim();
            if pin.chars().count() > privacy::LONGEST_PIN || pin.chars().any(char::is_control) {
                return StatusCode::BAD_REQUEST.into_response();
            }
            // Only while private categories are in sight, so the PIN cannot be taken away behind one's back.
            let current = app.privacy(&settings).await;
            if current.exists() && !current.is_shown {
                return StatusCode::FORBIDDEN.into_response();
            }
            outcome(app.keeper.set_pin(&app.api, pin).await)
        }
    }
}

/// Private categories and the PIN, in Settings.
pub fn privacy_section(privacy: &crate::privacy::Privacy) -> Html {
    let may_change = !privacy.exists() || privacy.is_shown;
    html! {
        details id="privacy" class="settings-section" {
            (section_head(icon!("lock"), "Private categories"))
            p class="text-sm text-muted" data-unit {
                "Titles in a private category stay out of the library, Updates, History, Bookmarks, Downloads, feeds and messages until you choose Show private in the menu. "
                "Mark a category as private with the lock next to it under Categories."
            }
            p class="mt-2 text-sm text-highlight" data-unit {
                "This keeps things out of sight on a shared screen. It is no protection: once shown, the titles are sent as usual, and Suwayomi itself shows everything."
            }
            form id="pin-form" class="mt-4" data-unit {
                label class="grid grid-cols-1 gap-1 text-sm font-semibold" {
                    @if privacy.has_pin { "Change the PIN" } @else { "Ask for a PIN before showing them" }
                    div class="flex gap-2" {
                        input name="pin" type="password" inputmode="numeric" maxlength=(privacy::LONGEST_PIN) autocomplete="new-password" disabled[!may_change]
                            placeholder=(if privacy.has_pin { "New PIN" } else { "PIN" }) class={ (FIELD) " flex-1 font-normal" };
                        button class=(PRIMARY) disabled[!may_change] { (icon!("check2")) "Save" }
                    }
                }
                @if privacy.has_pin {
                    button type="button" id="pin-remove" class={ (BUTTON) " -ml-3 mt-2" } disabled[!may_change] { (icon!("x-lg")) "No PIN" }
                }
                @if !may_change { p class="mt-2 text-sm text-muted" { "Show private categories first to change this." } }
            }
        }
    }
}
