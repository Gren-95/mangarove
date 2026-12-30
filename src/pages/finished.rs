//! Moving finished titles to their category (`finished`), and what suggests it.
use crate::app::*;
use crate::finished::{self, STAY_META};
use crate::privacy::Privacy;
use crate::settings::Settings;
use crate::suwayomi::{Card, Category, Manga};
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
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/api/finished", post(change))
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum What {
    /// Into the category for finished titles, out of every other.
    Move,
    /// Stay, and be suggested no more.
    Stay,
}

#[derive(Deserialize)]
pub struct Change {
    op: What,
    ids: Vec<i64>,
}

pub async fn change(State(app): Shared, settings: Settings, headers: HeaderMap, Json(body): Json<Change>) -> Response {
    if !is_own_request(&headers) || body.ids.is_empty() || body.ids.len() > 5000 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let privacy = app.privacy(&settings).await;
    // Moved out of a private category, a title would come into sight.
    if body.ids.iter().any(|id| privacy.titles.contains(id)) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let result = match body.op {
        What::Move => move_there(&app, &body.ids).await,
        What::Stay => {
            let mut result = Ok(());
            for id in &body.ids {
                result = result.and(app.api.set_manga_meta(*id, STAY_META, "1").await);
            }
            app.edit_library(&result, |cards| {
                cards.iter_mut().filter(|c| body.ids.contains(&c.id)).for_each(|c| c.set_meta(STAY_META, Some("1")));
            });
            result
        }
    };
    outcome(result)
}

async fn move_there(app: &App, ids: &[i64]) -> Result<(), String> {
    let name = tr!("finished-shelf");
    let mut categories = app.api.categories().await?;
    if finished::shelf(&categories, &name).is_none() {
        app.api.create_category(&name).await?;
        app.categories.forget();
        categories = app.api.categories().await?;
    }
    let shelf = finished::shelf(&categories, &name).ok_or("Suwayomi made no category")?;
    if !finished::is_marked(shelf) {
        // From now on whatever it is called.
        app.api.set_category_meta(shelf.id, finished::SHELF_META, "1").await?;
        app.categories.forget();
    }
    let cards = app.cards().await?;
    let result = async {
        // In first and out after, so a title is never without a category in between.
        app.api.assign_category_many(ids, shelf.id, true).await?;
        for other in categories.iter().filter(|c| c.id != shelf.id && c.id != crate::suwayomi::DEFAULT_CATEGORY) {
            let there: Vec<i64> = cards.iter().filter(|c| ids.contains(&c.id) && c.is_in(other.id)).map(|c| c.id).collect();
            if !there.is_empty() {
                app.api.assign_category_many(&there, other.id, false).await?;
            }
        }
        Ok(())
    }
    .await;
    app.edit_library(&result, |cards| {
        for card in cards.iter_mut().filter(|c| ids.contains(&c.id)) {
            card.categories.nodes.clear();
            card.put_in(shelf.id, true);
        }
    });
    result
}

/// What the category is called, or will be once it is made.
pub fn shelf_name(categories: &[Category]) -> String {
    let name = tr!("finished-shelf");
    finished::shelf(categories, &name).map_or(name.clone(), |c| c.name.clone())
}

/// Where this title could move once all of it is read: the name of the category.
pub fn offer(manga: &Manga, categories: &[Category], privacy: &Privacy) -> Option<String> {
    let is_hidden = finished::shelf(categories, &tr!("finished-shelf")).is_some_and(|c| privacy.hides_category(c.id));
    (manga.in_library && !is_hidden && finished::could_move(&manga.status, &manga.categories.nodes, &manga.meta, categories))
        .then(|| shelf_name(categories))
}

/// On the page of a finished title.
pub fn title_note(id: i64, shelf: &str) -> Html {
    html! {
        div id="finished" data-when="in" class="mb-3 flex flex-wrap items-center gap-x-3 gap-y-1 rounded-lg bg-surface p-3 text-sm" {
            span class="text-lg text-highlight" { (icon!("trophy")) }
            p class="min-w-0 flex-[1_1_12rem]" { (tr!("finished-why")) }
            div class="flex flex-wrap gap-1" {
                button type="button" class={ (BUTTON) " border border-brand" } data-finished="move" data-ids=(id) title=(tr!("finished-leaves")) { (tr!("finished-move", shelf = shelf)) }
                button type="button" class={ (BUTTON) " text-muted" } data-finished="stay" data-ids=(id) { (tr!("finished-stay")) }
            }
        }
    }
}

/// In the library: how many there are, and all of them to choose from.
pub fn library_note(cards: &[&Card], shelf: &str) -> Html {
    let ids = cards.iter().map(|c| c.id.to_string()).collect::<Vec<_>>().join(",");
    html! {
        div id="finished-note" class="mb-3 flex items-center text-sm text-muted" {
            button type="button" class="inline-flex min-h-6 cursor-pointer items-center gap-2 text-left underline hover:text-fg" data-open="finished-titles" aria-haspopup="dialog" {
                (icon!("trophy")) " " (tr!("finished-count", count = cards.len(), shelf = shelf))
            }
            button type="button" class={ (BUTTON) " -my-2.5 text-muted" } data-finished="stay" data-ids=(ids) aria-label=(tr!("finished-stay-all")) title=(tr!("finished-stay-all")) { (icon!("x-lg")) }
        }
        (crate::filter_ui::panel("finished-titles", &tr!("finished-title"), None, html! {
            p class="text-sm text-muted" { (tr!("finished-explain")) }
            ul class="mt-3" {
                @for card in cards {
                    li {
                        label class="flex min-h-14 cursor-pointer items-center gap-3 border-b border-line/60 py-1.5 text-sm" {
                            input type="checkbox" value=(card.id) checked autocomplete="off" class="size-5 shrink-0 accent-highlight";
                            span class="cover w-8 shrink-0" { img src={ "/cover/" (card.id) } alt="" width="320" height="480" loading="lazy" decoding="async"; }
                            span class="min-w-0 flex-1 truncate" { (card.title) }
                        }
                    }
                }
            }
            div class="sticky bottom-0 -mb-1 bg-surface py-3" {
                button type="button" class={ (PRIMARY) " w-full" } data-finished="move" { (tr!("finished-move", shelf = shelf)) }
            }
        }))
    }
}
