//! Editing categories.
use crate::app::*;
use crate::suwayomi::*;
use crate::ui::*;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/categories", get(categories)).route("/api/category", post(category))
}

/// The old address of the category editor, now a section of Settings.
pub async fn categories() -> Redirect {
    Redirect::permanent("/settings#categories")
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum CategoryChange {
    Create {
        name: String,
    },
    Rename {
        id: i64,
        name: String,
    },
    Move {
        id: i64,
        position: i64,
    },
    Delete {
        id: i64,
    },
    Assign {
        manga: i64,
        id: i64,
        on: bool,
    },
    /// An empty name removes the icon.
    Icon {
        id: i64,
        icon: String,
    },
    Private {
        id: i64,
        on: bool,
    },
}

pub const MAX_CATEGORY_NAME: usize = 60;

impl CategoryChange {
    fn is_valid(&self) -> bool {
        let is_name = |name: &str| !name.trim().is_empty() && name.chars().count() <= MAX_CATEGORY_NAME;
        match self {
            Self::Create { name } => is_name(name),
            Self::Rename { id, name } => *id != DEFAULT_CATEGORY && is_name(name),
            Self::Move { id, position } => *id != DEFAULT_CATEGORY && *position > 0,
            Self::Delete { id } | Self::Assign { id, .. } | Self::Private { id, .. } => *id != DEFAULT_CATEGORY,
            Self::Icon { id, icon } => *id != DEFAULT_CATEGORY && (icon.is_empty() || CATEGORY_ICONS.contains(&icon.as_str())),
        }
    }
}

pub async fn category(
    State(app): Shared,
    settings: crate::settings::Settings,
    headers: HeaderMap,
    Json(body): Json<CategoryChange>,
) -> Response {
    if !is_own_request(&headers) || !body.is_valid() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    // Private categories, and their titles, change only while they are in sight: deleting one, or
    // taking a title out, would otherwise show its titles without the PIN.
    let privacy = app.privacy(&settings).await;
    let touches_hidden = match &body {
        CategoryChange::Private { on: false, .. } => privacy.exists() && !privacy.is_shown,
        CategoryChange::Rename { id, .. }
        | CategoryChange::Move { id, .. }
        | CategoryChange::Delete { id }
        | CategoryChange::Icon { id, .. }
        | CategoryChange::Private { id, .. } => privacy.hides_category(*id),
        CategoryChange::Assign { manga, id, .. } => privacy.hides_category(*id) || privacy.hides(*manga),
        CategoryChange::Create { .. } => false,
    };
    if touches_hidden {
        return StatusCode::FORBIDDEN.into_response();
    }
    let result = match body {
        CategoryChange::Create { name } => app.api.create_category(name.trim()).await,
        CategoryChange::Rename { id, name } => app.api.rename_category(id, name.trim()).await,
        CategoryChange::Move { id, position } => app.api.move_category(id, position).await,
        CategoryChange::Delete { id } => app.api.delete_category(id).await,
        CategoryChange::Assign { manga, id, on } => app.api.assign_category(manga, id, on).await,
        CategoryChange::Icon { id, icon } => app.api.set_category_icon(id, &icon).await,
        CategoryChange::Private { id, on } => app.api.set_category_meta(id, crate::privacy::PRIVATE_META, if on { "1" } else { "" }).await,
    };
    app.forget();
    outcome(result)
}

/// Adding, ordering, renaming, deleting categories, and their icons: a section of Settings.
pub fn categories_editor(categories: &[Category], privacy: &crate::privacy::Privacy) -> Html {
    let own: Vec<_> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY).collect();
    html! {
        details id="categories" class="settings-section" {
            (section_head(icon!("collection"), &tr!("categories-title")))
            p class="text-sm text-muted" { (tr!("categories-kept-in-suwayomi")) }
            form id="new-category" class="mt-4 flex gap-2" data-unit {
                input name="name" required maxlength="60" autocomplete="off" aria-label=(tr!("categories-new")) placeholder=(tr!("categories-new")) class={ (FIELD) " flex-1" };
                button class=(PRIMARY) { (icon!("plus-lg")) (tr!("categories-add")) }
            }
            @if own.is_empty() { p class=(EMPTY) { (tr!("categories-none")) } }
            ul class="mt-4" {
                // Hidden ones keep their place in the count, so moving the others lands right.
                @for (i, category) in own.iter().enumerate().filter(|(_, c)| !privacy.hides_category(c.id)) {
                    li class="flex flex-wrap items-center border-b border-line py-1" data-id=(category.id) data-name=(category.name) data-icon=(category.icon().unwrap_or("")) data-unit {
                        button class=(BUTTON) data-pick-icon aria-label=(tr!("categories-icon-of", category = category.name.as_str())) title=(tr!("categories-choose-icon")) {
                            @if let Some(icon) = shelf_icon(category) { (icon) } @else { span class="text-muted" { (icon!("plus-lg")) } }
                        }
                        // On a phone the name has the line to itself and the buttons go below it, at the right.
                        span class="min-w-0 flex-1 truncate max-sm:basis-[calc(100%-3rem)]" { (category.name) }
                        @let is_private = privacy.categories.contains(&category.id);
                        button class={ (BUTTON) " max-sm:ml-auto" @if is_private { " text-highlight" } } data-private aria-pressed=(is_private)
                            disabled[is_private && !privacy.is_shown] aria-label=(tr!("categories-private-label", category = category.name.as_str()))
                            title=(if is_private { tr!("categories-is-private") } else { tr!("categories-make-private") }) {
                            @if is_private { (icon!("lock")) } @else { (icon!("unlock")) }
                        }
                        button class=(BUTTON) data-move=(i) disabled[i == 0] aria-label=(tr!("categories-move-up")) { (icon!("arrow-up")) }
                        button class=(BUTTON) data-move=(i + 2) disabled[i + 1 == own.len()] aria-label=(tr!("categories-move-down")) { (icon!("arrow-down")) }
                        button class=(BUTTON) data-rename aria-label=(tr!("categories-rename")) { (icon!("pencil")) }
                        button class=(BUTTON) data-remove aria-label=(tr!("categories-delete")) { (icon!("trash3")) }
                    }
                }
            }
            (dialog("icon-picker", &tr!("categories-icon"), html! {
                p class="text-sm text-muted" { (tr!("categories-icon-where")) }
                div id="icon-choices" class="mt-4 grid grid-cols-6 gap-1" {
                    @for name in CATEGORY_ICONS {
                        button class={ (BUTTON) " text-lg aria-pressed:bg-brand aria-pressed:text-on-brand" } data-icon=(name) aria-label=(name.replace('-', " ")) title=(name.replace('-', " ")) {
                            @if let Some(icon) = named_icon(name) { (icon) }
                        }
                    }
                }
                button class={ (BUTTON) " -ml-3 mt-4" } data-icon="" { (icon!("x-lg")) (tr!("categories-no-icon")) }
            }))
        }
    }
}
