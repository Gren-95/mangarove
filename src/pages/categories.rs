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
    /// The one for finished titles (`finished`); there is only one.
    Finished {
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
            Self::Delete { id } | Self::Assign { id, .. } | Self::Private { id, .. } | Self::Finished { id, .. } => *id != DEFAULT_CATEGORY,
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
        | CategoryChange::Private { id, .. }
        | CategoryChange::Finished { id, .. } => privacy.hides_category(*id),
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
        CategoryChange::Assign { manga, id, on } => {
            let result = app.api.assign_category(manga, id, on).await;
            app.edit_library(&result, |cards| cards.iter_mut().filter(|c| c.id == manga).for_each(|c| c.put_in(id, on)));
            return outcome(result); // the categories themselves are as they were
        }
        CategoryChange::Icon { id, icon } => app.api.set_category_icon(id, &icon).await,
        CategoryChange::Private { id, on } => app.api.set_category_meta(id, crate::privacy::PRIVATE_META, if on { "1" } else { "" }).await,
        CategoryChange::Finished { id, on } => use_for_finished(&app, id, on).await,
    };
    app.forget();
    outcome(result)
}

/// Marks the category for finished titles, and takes the mark from the one before.
async fn use_for_finished(app: &App, id: i64, on: bool) -> Result<(), String> {
    for other in app.api.categories().await?.iter().filter(|c| crate::finished::is_marked(c) && (c.id != id || !on)) {
        app.api.set_category_meta(other.id, crate::finished::SHELF_META, "").await?;
    }
    if on { app.api.set_category_meta(id, crate::finished::SHELF_META, "1").await } else { Ok(()) }
}

/// Adding, ordering, renaming, deleting categories, and their icons: a section of Settings.
pub fn categories_editor(categories: &[Category], privacy: &crate::privacy::Privacy) -> Html {
    let own: Vec<_> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY).collect();
    html! {
        details id="categories" class=(PART) {
            (section_head(icon!("collection"), &tr!("categories-title")))
            p class="text-sm text-muted" { (tr!("categories-kept-in-suwayomi")) }
            form id="new-category" class="mt-4 flex gap-2" data-unit {
                input name="name" required maxlength="60" autocomplete="off" aria-label=(tr!("categories-new")) placeholder=(tr!("categories-new")) class={ (FIELD) " flex-1" };
                button class=(PRIMARY) { (icon!("plus-lg")) (tr!("categories-add")) }
            }
            @if own.is_empty() { p class=(EMPTY) { (tr!("categories-none")) } }
            // Dragged by its handle, or moved with the arrow keys on it (web/categories.js).
            ul id="category-order" class="mt-4 overflow-hidden rounded-xl border border-line bg-surface empty:hidden" {
                // Hidden ones keep their place in the count, so moving the others lands right.
                @for (i, category) in own.iter().enumerate().filter(|(_, c)| !privacy.hides_category(c.id)) {
                    @let is_private = privacy.categories.contains(&category.id);
                    li class="relative flex min-h-14 items-center gap-3 pr-1.5 border-b border-line bg-surface last:border-b-0 data-dragging:z-10 data-dragging:bg-raised data-dragging:shadow-lg"
                        data-id=(category.id) data-position=(i + 1) data-name=(category.name) data-icon=(category.icon().unwrap_or("")) data-private=(is_private) data-finished-shelf=(crate::finished::is_marked(category)) data-unit {
                        button type="button" class="grid size-11 shrink-0 cursor-grab touch-none place-items-center text-muted active:cursor-grabbing" data-grip
                            aria-label=(tr!("categories-order", category = category.name.as_str())) title=(tr!("categories-order-hint")) { (icon!("grip-vertical")) }
                        @if let Some(icon) = shelf_icon(category) { span class="text-highlight" { (icon) } }
                        // A name too long for the row fades into its "…".
                        span class="min-w-0 flex-1 truncate mask-r-from-80% mask-r-to-110%" { (category.name) }
                        @if crate::finished::is_marked(category) { span class="text-muted" title=(tr!("categories-is-finished")) { (icon!("trophy")) span class="sr-only" { (tr!("categories-is-finished")) } } }
                        @if is_private { span class="text-muted" title=(tr!("categories-is-private")) { (icon!("lock")) span class="sr-only" { (tr!("categories-is-private")) } } }
                        button type="button" class=(BUTTON) data-open="category-menu" aria-label=(tr!("categories-more", category = category.name.as_str())) { (icon!("three-dots-vertical")) }
                    }
                }
            }
            p id="category-moved" role="status" class="sr-only" {}
            // Its heading is the category's name.
            (crate::filter_ui::panel("category-menu", "", None, html! {
                button class="side-link w-full" data-category-do="rename" { (icon!("pencil")) (tr!("categories-rename")) }
                button class="side-link w-full" data-category-do="icon" { (icon!("palette")) (tr!("categories-choose-icon")) }
                button class="side-link w-full" data-category-do="finished" { (icon!("trophy")) (tr!("categories-use-finished")) }
                button class="side-link w-full" data-category-do="unfinished" { (icon!("trophy")) (tr!("categories-not-finished")) }
                button class="side-link w-full" data-category-do="private" { (icon!("lock")) (tr!("categories-make-private")) }
                button class="side-link w-full" data-category-do="open" { (icon!("unlock")) (tr!("categories-not-private")) }
                button class="side-link w-full" data-category-do="remove" { (icon!("trash3")) (tr!("categories-delete")) }
            }))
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
