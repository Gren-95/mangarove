//! Settings: this device, the reader, the menu, what the server does by itself, and About.
use crate::app::*;
use crate::settings::Settings;
use crate::ui::*;
use axum::{extract::State, response::Response, routing::get, response::IntoResponse, Router};
use maud::html;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/settings", get(settings_page))
}

pub async fn settings_page(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (config, categories) = (app.automation.config().await, app.category_list().await?);
    let has_telegram = app.automation.has_telegram();
    let frame = app.frame(settings).await;
    let version = app.api.version().await.ok();
    let link = |id: &str, label: &str| html! { a class=(CHIP) href={ "#" (id) } { (label) } };
    Ok(layout("Settings", Place::Settings, &frame, &Default::default(), &["automation.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Settings" }
            nav class="-ml-1 mt-2 flex flex-wrap gap-1" aria-label="Sections" {
                (link("device", "This device")) (link("reader", "Reader")) (link("menu", "Menu")) (link("automation", "Automation")) (link("about", "About"))
            }
            (device_settings(&frame, false))
            section id="menu" class="settings-section" {
                h2 { "Menu" }
                (menu_editor(&frame.settings))
            }
            (crate::pages::automation::automation_settings(&config, &categories, has_telegram))
            section id="about" class="settings-section" {
                h2 { "About Mangarove" }
                (about(about_facts(version.as_deref(), &frame)))
            }
        }
    })
    .into_response())
}
