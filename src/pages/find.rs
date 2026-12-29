//! Finding anything by name (web/find.js): the places of the menu, the parts of Settings and the
//! titles of the library, as one list the page searches by itself.
use crate::app::*;
use crate::settings::Settings;
use crate::ui::place_link;
use axum::{
    Json, Router,
    extract::State,
    http::header,
    response::{IntoResponse, Response},
    routing::get,
};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/api/find", get(everything))
}

/// Each part of Settings: its place on that page and its name.
fn parts() -> [(&'static str, String); 11] {
    [
        ("device", tr!("settings-section-device")),
        ("reader", tr!("settings-section-reader")),
        ("menu", tr!("settings-section-menu")),
        ("categories", tr!("categories-title")),
        ("privacy", tr!("privacy-title")),
        ("hidden", tr!("settings-hidden")),
        ("automation", tr!("automation-title")),
        ("trackers", tr!("tracking-trackers")),
        ("feeds", tr!("settings-section-feeds")),
        ("data", tr!("settings-section-data")),
        ("about", tr!("settings-section-about")),
    ]
}

/// `name`, `to` and, for a title, `id`; for a part of Settings, `in` names that page.
async fn everything(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let privacy = app.privacy(&settings).await;
    let cards = privacy.cards(app.cards().await?);
    let mut list = vec![serde_json::json!({ "name": tr!("common-library"), "to": "/" })];
    // Also places taken out of the menu: this is a way to them.
    for key in settings.sidebar.iter().map(|(key, _)| *key).filter(|key| *key != "favourites" || crate::favourites::is_on()) {
        let (name, to, ..) = place_link(key);
        list.push(serde_json::json!({ "name": name, "to": to }));
    }
    let page = tr!("common-settings");
    list.push(serde_json::json!({ "name": page, "to": "/settings" }));
    list.push(serde_json::json!({ "name": tr!("maintenance-title"), "to": "/maintenance", "in": page }));
    list.extend(parts().into_iter().map(|(id, name)| serde_json::json!({ "name": name, "to": format!("/settings#{id}"), "in": page })));
    list.extend(cards.iter().map(|card| serde_json::json!({ "name": card.title, "to": format!("/m/{}", card.id), "id": card.id })));
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(list)).into_response())
}
