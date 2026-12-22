//! The setup walkthrough: on a first start, and once more when a new version asks something new
//! (`automation::SETUP`). It cannot be put away: each step has a choice made already, so going
//! through takes four taps. The device's language and theme are kept in its cookies, the rest on
//! the server. Settings > Saved data shows it again.
use crate::app::*;
use crate::automation::SETUP;
use crate::settings::{self, Settings};
use crate::ui::*;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use maud::{Html, html};
use serde::Deserialize;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/api/setup", post(finish)).route("/api/setup/again", post(again))
}

/// Whether the walkthrough is still to be gone through, and what it offers as chosen: from the
/// server's settings, kept here for every page to read.
static NEEDED: AtomicBool = AtomicBool::new(false);
static ANILIST: AtomicBool = AtomicBool::new(false);
static MANGAUPDATES: AtomicBool = AtomicBool::new(false);

pub fn set_state(config: &crate::automation::Config) {
    NEEDED.store(config.setup < SETUP, Ordering::Relaxed);
    ANILIST.store(config.anilist, Ordering::Relaxed);
    MANGAUPDATES.store(config.mangaupdates, Ordering::Relaxed);
}

pub fn needed() -> bool {
    NEEDED.load(Ordering::Relaxed)
}

#[derive(Deserialize)]
pub struct Choices {
    favourites: bool,
    anilist: bool,
    mangaupdates: bool,
}

async fn finish(State(app): Shared, headers: HeaderMap, Json(choices): Json<Choices>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let mut config = app.automation.config().await;
    config.favourites = choices.favourites;
    config.anilist = choices.anilist;
    config.mangaupdates = choices.mangaupdates;
    config.setup = SETUP;
    outcome(app.automation.configure(config).await)
}

async fn again(State(app): Shared, headers: HeaderMap) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let mut config = app.automation.config().await;
    config.setup = 0;
    outcome(app.automation.configure(config).await)
}

const STEPS: usize = 4;

fn step(number: usize, heading: &str, body: Html) -> Html {
    html! {
        section data-step=(number) hidden[number > 1] {
            p class="text-sm text-muted" { (tr!("setup-step", step = number, steps = STEPS)) }
            h2 class="mt-1 text-xl font-bold" tabindex="-1" { (heading) }
            (body)
        }
    }
}

fn on_off(name: &str, is_on: bool) -> Html {
    html! {
        div class="choices mt-3" {
            label { input type="radio" name=(name) value="" autocomplete="off" checked[!is_on]; span { (tr!("automation-off")) } }
            label { input type="radio" name=(name) value="1" autocomplete="off" checked[is_on]; span { (tr!("automation-on")) } }
        }
    }
}

/// The walkthrough, over the page; web/setup.js goes through it.
pub fn walkthrough(settings: &Settings) -> Html {
    let setting = |key: &str| settings::ALL.iter().find(|s| s.key == key);
    html! {
        dialog id="setup" class="setup" aria-label=(tr!("setup-title")) closedby="none" {
            form id="setup-form" class="p-5" {
                (step(1, &tr!("setup-welcome"), html! {
                    p class="mt-2 text-sm text-muted" { (tr!("setup-welcome-text")) }
                    @if let Some(lang) = setting("lang") {
                        label class="mt-4 block text-sm font-semibold" for="setup-lang" { (icon!("globe")) " " (lang.label()) }
                        select id="setup-lang" class={ (MENU) " mt-1 w-full" } autocomplete="off" {
                            @for (value, _) in lang.options {
                                option value=(value) selected[settings.get("lang") == *value] { (lang.option_label(value)) }
                            }
                        }
                    }
                    @if let Some(theme) = setting("theme") {
                        fieldset class="mt-4" {
                            legend class="text-sm font-semibold" { (icon!("circle-half")) " " (theme.label()) }
                            div class="choices mt-1" {
                                @for (value, _) in theme.options {
                                    label { input type="radio" name="theme" value=(value) autocomplete="off" checked[settings.get("theme") == *value]; span { (theme.option_label(value)) } }
                                }
                            }
                        }
                    }
                    p class="mt-3 text-sm text-muted" { (tr!("setup-device-note")) }
                }))
                (step(2, &tr!("setup-favourites"), html! {
                    p class="mt-2 text-sm text-muted" { (tr!("setup-favourites-text")) }
                    (on_off("favourites", crate::favourites::is_on()))
                    p class="mt-3 flex gap-2 text-sm text-highlight" { span class="mt-0.5 shrink-0" { (icon!("info-circle")) } span { (tr!("favourites-suwayomi-note")) } }
                }))
                (step(3, &tr!("setup-other-sites"), html! {
                    p class="mt-2 text-sm text-muted" { (tr!("setup-other-sites-text")) }
                    h3 class="mt-4 text-sm font-semibold" { (tr!("automation-anilist")) }
                    (on_off("anilist", ANILIST.load(Ordering::Relaxed)))
                    h3 class="mt-4 text-sm font-semibold" { (tr!("automation-mangaupdates")) }
                    (on_off("mangaupdates", MANGAUPDATES.load(Ordering::Relaxed)))
                }))
                (step(4, &tr!("setup-ready"), html! {
                    p class="mt-2 text-sm text-muted" { (tr!("setup-ready-text")) }
                }))
                div class="mt-6 flex items-center gap-2" {
                    button type="button" class={ (BUTTON) " -ml-3" } id="setup-back" hidden { (icon!("arrow-left")) (tr!("setup-back")) }
                    button type="button" class={ (PRIMARY) " ml-auto" } id="setup-next" { (tr!("setup-next")) (icon!("arrow-right")) }
                    button type="submit" class={ (PRIMARY) " ml-auto" } id="setup-finish" hidden { (icon!("check2")) (tr!("setup-finish")) }
                }
            }
        }
        script defer src={ "/static/setup.js?v=" (*VERSION) } {}
    }
}
