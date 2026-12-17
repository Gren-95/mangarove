//! Editing categories.
use crate::app::*;
use crate::ui::*;
use crate::library::View;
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
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/categories", get(categories))
        .route("/api/category", post(category))
}

pub async fn categories(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    Ok(categories_page(&app.api.categories().await?, &app.frame(settings).await).into_response())
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum CategoryChange {
    Create { name: String },
    Rename { id: i64, name: String },
    Move { id: i64, position: i64 },
    Delete { id: i64 },
    Assign { manga: i64, id: i64, on: bool },
    /// An empty name removes the icon.
    Icon { id: i64, icon: String },
}

pub const MAX_CATEGORY_NAME: usize = 60;

impl CategoryChange {
    fn is_valid(&self) -> bool {
        let is_name = |name: &str| !name.trim().is_empty() && name.chars().count() <= MAX_CATEGORY_NAME;
        match self {
            Self::Create { name } => is_name(name),
            Self::Rename { id, name } => *id != DEFAULT_CATEGORY && is_name(name),
            Self::Move { id, position } => *id != DEFAULT_CATEGORY && *position > 0,
            Self::Delete { id } | Self::Assign { id, .. } => *id != DEFAULT_CATEGORY,
            Self::Icon { id, icon } => *id != DEFAULT_CATEGORY && (icon.is_empty() || CATEGORY_ICONS.contains(&icon.as_str())),
        }
    }
}

pub async fn category(State(app): Shared, headers: HeaderMap, Json(body): Json<CategoryChange>) -> Response {
    if !is_own_request(&headers) || !body.is_valid() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match body {
        CategoryChange::Create { name } => app.api.create_category(name.trim()).await,
        CategoryChange::Rename { id, name } => app.api.rename_category(id, name.trim()).await,
        CategoryChange::Move { id, position } => app.api.move_category(id, position).await,
        CategoryChange::Delete { id } => app.api.delete_category(id).await,
        CategoryChange::Assign { manga, id, on } => app.api.assign_category(manga, id, on).await,
        CategoryChange::Icon { id, icon } => app.api.set_category_icon(id, &icon).await,
    };
    app.forget();
    outcome(result)
}

pub fn categories_page(categories: &[Category], frame: &Frame) -> Markup {
    let own: Vec<_> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY).collect();
    layout("Categories", Place::Categories, frame, &View::default(), &["categories.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            h1 class="text-2xl font-bold tracking-tight" { "Categories" }
            form id="new-category" class="mt-4 flex gap-2" {
                input name="name" required maxlength="60" autocomplete="off" aria-label="New category" placeholder="New category" class={ (FIELD) " flex-1" };
                button class=(PRIMARY) { (icon!("plus-lg")) "Add" }
            }
            @if own.is_empty() { p class=(EMPTY) { "Add a category to sort your library." } }
            (dialog("icon-picker", "Icon", html! {
                p class="text-sm text-muted" { "Shown next to the category in the menu." }
                div id="icon-choices" class="mt-4 grid grid-cols-6 gap-1" {
                    @for name in CATEGORY_ICONS {
                        button class={ (BUTTON) " text-lg aria-pressed:bg-brand aria-pressed:text-on-brand" } data-icon=(name) aria-label=(name.replace('-', " ")) title=(name.replace('-', " ")) {
                            @if let Some(icon) = named_icon(name) { (icon) }
                        }
                    }
                }
                button class={ (BUTTON) " -ml-3 mt-4" } data-icon="" { (icon!("x-lg")) "No icon" }
            }))
            ul class="mt-4" {
                @for (i, category) in own.iter().enumerate() {
                    li class="flex items-center border-b border-line py-1" data-id=(category.id) data-name=(category.name) data-icon=(category.icon().unwrap_or("")) {
                        button class=(BUTTON) data-pick-icon aria-label={ "Icon of " (category.name) } title="Choose an icon" {
                            @if let Some(icon) = shelf_icon(category) { (icon) } @else { span class="text-muted" { (icon!("plus-lg")) } }
                        }
                        span class="min-w-0 flex-1 truncate" { (category.name) }
                        button class=(BUTTON) data-move=(i) disabled[i == 0] aria-label="Move up" { (icon!("arrow-up")) }
                        button class=(BUTTON) data-move=(i + 2) disabled[i + 1 == own.len()] aria-label="Move down" { (icon!("arrow-down")) }
                        button class=(BUTTON) data-rename aria-label="Rename" { (icon!("pencil")) }
                        button class=(BUTTON) data-remove aria-label="Delete" { (icon!("trash3")) }
                    }
                }
            }
        }
    })
}
