//! Favourites from every category in one place (`favourites`): grouped by category or as one grid,
//! those with new chapters first.
use crate::app::*;
use crate::library::View;
use crate::settings::Settings;
use crate::suwayomi::Card;
use crate::ui::*;
use axum::{
    Router,
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use maud::html;
use serde::Deserialize;
use std::{cmp::Reverse, collections::HashMap, sync::Arc};

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/favourites", get(favourites_page))
}

#[derive(Deserialize, Default)]
pub struct Shown {
    /// "1": one grid instead of a part per category.
    #[serde(default, deserialize_with = "crate::library::flag")]
    mix: bool,
}

/// Those with unread chapters first, the newest chapter first among them; then by name.
fn sort(cards: &mut [&Card], newest: &HashMap<i64, i64>) {
    cards.sort_by_cached_key(|c| (c.unread_count == 0, Reverse(newest.get(&c.id).copied().unwrap_or(0)), c.title.to_lowercase()));
}

pub async fn favourites_page(State(app): Shared, settings: Settings, Query(shown): Query<Shown>) -> Result<Response, Failure> {
    if !crate::favourites::is_on() {
        return Ok(Redirect::to("/settings#automation").into_response());
    }
    app.settle().await;
    let cards = app.cards().await?;
    let privacy = app.privacy(&settings).await;
    let cards = privacy.cards(cards);
    // When each title last had a new chapter, from the recent updates; older ones count as none.
    let mut newest: HashMap<i64, i64> = HashMap::new();
    if let Ok((updates, _)) = app.updates.get(&app.api, |api| async move { api.updates(0).await }).await {
        for update in &updates {
            let at = update.fetched_at.parse().unwrap_or(0);
            let known = newest.entry(update.manga.id).or_insert(0);
            *known = (*known).max(at);
        }
    }
    let mut favourites: Vec<&Card> = cards.iter().filter(|c| c.is_favourite()).collect();
    sort(&mut favourites, &newest);
    let frame = app.frame(settings).await;
    let view = View::default();
    let title = tr!("favourites-title");
    let grid = |cards: &[&Card]| {
        html! {
            ul class="grid-covers mt-3" {
                @for (i, card) in cards.iter().enumerate() { (crate::pages::library::card_item(card, i, &view, None)) }
            }
        }
    };
    Ok(layout(
        &title,
        Place::Favourites,
        &frame,
        &view,
        &[],
        html! {
            main id="favourites" class="px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                div class="flex flex-wrap items-center gap-3" {
                    h1 class={ (HEADING) " flex-1" } { (title) }
                    @if !favourites.is_empty() {
                        nav class="flex gap-1" aria-label=(tr!("favourites-shown-as")) {
                            a class=(CHIP) href="/favourites" aria-current=[(!shown.mix).then_some("true")] { (icon!("collection")) (tr!("favourites-by-category")) }
                            a class=(CHIP) href="/favourites?mix=1" aria-current=[shown.mix.then_some("true")] { (icon!("grid")) (tr!("favourites-together")) }
                        }
                    }
                }
                @if favourites.is_empty() {
                    (empty(icon!("star"), &tr!("favourites-none"), Some(("/", &tr!("common-go-to-library")))))
                } @else if shown.mix {
                    (grid(&favourites))
                } @else {
                    @for (_, category) in &frame.tabs {
                        @let own: Vec<&Card> = favourites.iter().copied().filter(|c| c.is_in(category.id)).collect();
                        @if !own.is_empty() {
                            section class="mt-6" aria-label=(category.name) {
                                h2 class="flex items-center gap-2 font-bold" {
                                    @if let Some(icon) = shelf_icon(category) { span class="text-muted" { (icon) } }
                                    a class="hover:text-highlight" href=(frame.settings.library.with(|v| { v.category = Some(category.id); v.favourite = true; })) { (category.name) }
                                    span class="text-sm font-normal text-muted tabular-nums" { (own.len()) }
                                }
                                (grid(&own))
                            }
                        }
                    }
                }
            }
        },
    )
    .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_chapters_come_first_then_the_newest() {
        let card = |id: i64, unread: i64, title: &str| -> Card {
            serde_json::from_value(serde_json::json!({
                "id": id, "title": title, "unreadCount": unread, "downloadCount": 0, "lastReadChapter": null,
                "inLibraryAt": "0", "categories": {"nodes": []}, "status": "ONGOING", "source": null
            }))
            .unwrap()
        };
        let cards = [card(1, 0, "Alpha"), card(2, 3, "Beta"), card(3, 1, "Gamma"), card(4, 0, "Delta")];
        let mut shown: Vec<&Card> = cards.iter().collect();
        sort(&mut shown, &HashMap::from([(2, 100), (3, 200)]));
        assert_eq!(shown.iter().map(|c| c.id).collect::<Vec<_>>(), [3, 2, 1, 4]);
    }
}
