//! Work the server does by itself: its settings page.
use crate::app::*;
use crate::ui::*;
use crate::automation;
use crate::settings::Settings;
use crate::suwayomi::*;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use maud::{html, Markup};
use crate::automation::{Config, AHEAD_CHOICES};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/automation", get(automation_page))
        .route("/api/automation", post(configure_automation))
        .route("/api/automation/test", post(test_message))
}

pub async fn automation_page(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (config, categories) = (app.automation.config().await, app.category_list().await?);
    let has_telegram = app.automation.has_telegram();
    Ok(automation_settings(&config, &categories, has_telegram, &app.frame(settings).await).into_response())
}

pub async fn configure_automation(State(app): Shared, headers: HeaderMap, Json(config): Json<automation::Config>) -> Response {
    if !is_own_request(&headers) || !config.is_valid() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(app.automation.configure(config).await)
}

pub async fn test_message(State(app): Shared, headers: HeaderMap) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    outcome(app.automation.send("Mangarove can reach you here. New chapters will be listed in this chat.").await)
}

/// What the server does by itself. Saved as soon as something changes, by web/app.js.
pub fn automation_settings(config: &Config, categories: &[Category], has_telegram: bool, frame: &Frame) -> Markup {
    let choice = |name: &str, value: &str, label: &str, is_on: bool| {
        html! { label { input type="radio" name=(name) value=(value) autocomplete="off" checked[is_on]; span { (label) } } }
    };
    let heading = "mb-2 text-sm font-semibold";
    layout("Automation", Place::Automation, frame, &Default::default(), &["automation.js"], html! {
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
                h2 class="mt-10 border-b border-line pb-2 font-bold" { "Sources" }
                fieldset class="mt-4" {
                    legend class=(heading) { "Ask each source whether it still answers" }
                    div class="choices" {
                        @for hours in crate::status::EVERY_CHOICES {
                            (choice("source_checks", &hours.to_string(), &match hours { 0 => "Off".to_string(), 1 => "Every hour".into(), 24 => "Daily".into(), h => format!("Every {h} hours") }, config.source_checks == hours))
                        }
                    }
                    p class="mt-2 text-sm text-mute" { "One source at a time, for the first page of its popular list. The result shows as a dot next to each source." }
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
