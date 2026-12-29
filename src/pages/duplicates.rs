//! Titles that are probably in the library twice: found, compared side by side, and merged into
//! the one to keep.
use crate::app::*;
use crate::duplicates::{self, DISMISSED_META, Group, Item};
use crate::groups::{self, Groups};
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::{chapters, library, migrate};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/duplicates", get(duplicates_page))
        .route("/duplicates/compare", get(compare_page))
        .route("/duplicates/keep", get(keep_page))
        .route("/api/duplicates/dismiss", post(dismiss))
        .route("/api/duplicates/keep", post(keep))
}

/// The groups marked "not the same".
pub async fn dismissed(app: &App) -> HashSet<String> {
    let fetch = app.not_duplicates.get(&app.api, |api| async move {
        Ok(api.global_meta(DISMISSED_META).await?.map(|text| duplicates::parse_dismissed(&text)).unwrap_or_default())
    });
    fetch.await.unwrap_or_default()
}

/// The titles of the library one may see, and the groups among them.
pub async fn found(app: &App, settings: &Settings) -> Result<(Vec<Card>, Vec<Group>), String> {
    let cards = app.privacy(settings).await.cards(app.cards().await?);
    let dismissed = dismissed(app).await;
    let anilist = anilist_names(app, &cards).await;
    let groups = duplicates::groups(&items(&cards, &anilist), &dismissed);
    Ok((cards, groups))
}

/// What is kept from AniList about titles linked there, while it is switched on; nothing is fetched.
pub async fn anilist_names(app: &App, cards: &[Card]) -> Linked {
    if app.automation.config().await.anilist { app.anilist.linked_names(cards) } else { Linked::new() }
}

/// Title: its AniList title and the names kept for it.
pub type Linked = std::collections::HashMap<i64, (i64, Vec<String>)>;

pub fn items<'a>(cards: &'a [Card], anilist: &'a Linked) -> Vec<Item<'a>> {
    cards
        .iter()
        .map(|c| {
            let linked = anilist.get(&c.id);
            Item {
                id: c.id,
                title: &c.title,
                author: c.author.as_deref(),
                anilist: linked.map(|l| l.0),
                names: linked.map_or(&[], |l| l.1.as_slice()),
            }
        })
        .collect()
}

fn ids_text(ids: &[i64]) -> String {
    ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

fn parse_ids(text: &str) -> Vec<i64> {
    let mut ids: Vec<i64> = Vec::new();
    for id in text.split(',').filter_map(|t| t.trim().parse().ok()) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

pub async fn duplicates_page(State(app): Shared, settings: Settings) -> Result<Response, Failure> {
    let (cards, groups) = found(&app, &settings).await?;
    let frame = app.frame(settings).await;
    let card = |id: i64| cards.iter().find(|c| c.id == id);
    Ok(layout(&tr!("duplicates-title"), Place::Library, &frame, &Default::default(), &["duplicates.js"], html! {
        main class="max-w-4xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            h1 class="text-2xl font-bold tracking-tight" { (tr!("duplicates-title")) }
            p class="mt-2 max-w-prose text-sm text-muted" { (tr!("duplicates-intro")) }
            @if groups.is_empty() {
                p id="no-duplicates" class="mt-8 text-muted" { (tr!("duplicates-none")) }
            }
            ul id="duplicates" class="mt-6 space-y-4" {
                @for group in &groups {
                    li class="rounded-lg bg-surface p-3" data-group=(group.mark()) {
                        p class="text-sm text-muted" {
                            (if group.is_sure { tr!("duplicates-same-name") } else if group.by_anilist { tr!("duplicates-by-anilist") } else { tr!("duplicates-similar") })
                        }
                        ul class="mt-2 flex flex-wrap gap-4" {
                            @for card in group.ids.iter().filter_map(|id| card(*id)) {
                                li class="flex w-64 min-w-0 gap-3" {
                                    a class="cover w-14 shrink-0" href={ "/m/" (card.id) } tabindex="-1" aria-hidden="true" { img src={ "/cover/" (card.id) } alt="" width="320" height="480" loading="lazy" decoding="async"; }
                                    div class="min-w-0 text-sm" {
                                        a class="line-clamp-2 font-semibold leading-snug hover:text-highlight" href={ "/m/" (card.id) } { (card.title) }
                                        p class="truncate text-muted" { (if card.source.is_some() { card.source_name().to_string() } else { tr!("duplicates-no-source") }) }
                                        @if let Some(author) = card.author.as_deref().filter(|a| !a.trim().is_empty()) { p class="truncate text-muted" { (author) } }
                                        p class="text-muted" { (tr!("duplicates-unread", count = card.unread_count)) }
                                    }
                                }
                            }
                        }
                        div class="mt-3 flex flex-wrap gap-2" {
                            a class=(PRIMARY) href={ "/duplicates/compare?ids=" (ids_text(&group.ids)) } { (icon!("layout-split")) (tr!("duplicates-compare")) }
                            button class=(BUTTON) data-dismiss=(group.mark()) { (icon!("x-lg")) (tr!("duplicates-dismiss")) }
                        }
                    }
                }
            }
        }
    }).into_response())
}

#[derive(Deserialize)]
pub struct Compare {
    #[serde(default)]
    ids: String,
    /// The chapter number to open from each title.
    #[serde(default)]
    chapter: Option<f64>,
}

/// The titles, in the order given; None when one may not be seen, or fewer than two remain.
async fn titles(app: &App, settings: &Settings, ids: &[i64]) -> Result<Option<Vec<Manga>>, String> {
    let privacy = app.privacy(settings).await;
    if ids.len() < 2 || ids.len() > 6 || ids.iter().any(|id| privacy.hides(*id)) {
        return Ok(None);
    }
    let jobs: Vec<_> = ids
        .iter()
        .map(|&id| {
            let api = app.api.clone();
            tokio::spawn(async move { api.manga(id).await })
        })
        .collect();
    let mut titles = Vec::new();
    for job in jobs {
        titles.push(job.await.map_err(|e| e.to_string())??);
    }
    Ok(Some(titles))
}

fn not_comparable(frame: &Frame) -> Response {
    (StatusCode::NOT_FOUND, layout(&tr!("duplicates-compare-title"), Place::Library, frame, &Default::default(), &[], html! {
        main class="max-w-2xl px-3 pb-12 pt-5 sm:px-6" {
            h1 class="text-2xl font-bold tracking-tight" { (tr!("duplicates-nothing-to-compare")) }
            p class="mt-2 text-muted" { (tr_html!("duplicates-choose", link = html! { a class="underline" href="/duplicates" { (tr!("duplicates-title")) } })) }
        }
    })).into_response()
}

fn when(seconds: i64) -> String {
    if seconds <= 0 {
        return tr!("duplicates-date-unknown");
    }
    let days = (jiff::Timestamp::now().as_second() - seconds).max(0) / 86400;
    match days {
        0 => tr!("duplicates-today"),
        1 => tr!("duplicates-yesterday"),
        d if d < 60 => tr!("duplicates-days-ago", count = d),
        d if d < 730 => tr!("duplicates-months-ago", count = d / 30),
        d => tr!("duplicates-years-ago", count = d / 365),
    }
}

/// The highest chapter number every title has.
fn shared_number(titles: &[Manga]) -> Option<f64> {
    let first = &titles[0].chapters.nodes;
    first
        .iter()
        .map(|c| c.chapter_number)
        .filter(|n| *n >= 0.0 && titles[1..].iter().all(|t| t.chapters.nodes.iter().any(|c| c.chapter_number == *n)))
        .fold(None, |best: Option<f64>, n| Some(best.map_or(n, |b| b.max(n))))
}

pub async fn compare_page(State(app): Shared, settings: Settings, Query(ask): Query<Compare>) -> Result<Response, Failure> {
    let ids = parse_ids(&ask.ids);
    let Some(titles) = titles(&app, &settings, &ids).await? else { return Ok(not_comparable(&app.frame(settings).await)) };
    let number = ask.chapter.filter(|n| *n >= 0.0).or_else(|| shared_number(&titles));
    let frame = app.frame(settings).await;
    let all = ids_text(&ids);
    Ok(layout(&tr!("duplicates-compare-title"), Place::Library, &frame, &Default::default(), &[], html! {
        main class="px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            div class="flex items-center gap-3" {
                (back("/duplicates", &tr!("duplicates-title")))
                h1 class="min-w-0 text-2xl font-bold tracking-tight" { (tr!("duplicates-compare-title")) }
            }
            form action="/duplicates/compare" class="mt-3 flex flex-wrap items-center gap-2 text-sm" {
                input type="hidden" name="ids" value=(all);
                label for="compare-chapter" { (tr!("duplicates-open-chapter-label")) }
                input id="compare-chapter" name="chapter" type="number" min="0" step="any" inputmode="decimal" value=[number] class={ (FIELD) " w-24" };
                button class=(BUTTON) { (icon!("book")) (tr!("duplicates-open-from-each")) }
            }
            div id="compare" class="mt-5 grid gap-6 compare-cols" {
                @for manga in &titles { (column(manga, number, &all)) }
            }
        }
    }).into_response())
}

fn column(manga: &Manga, number: Option<f64>, all: &str) -> Html {
    let list = &manga.chapters.nodes;
    let choice = Groups::for_title(manga);
    let newest = list.iter().max_by_key(|c| chapters::upload(c));
    let gaps = groups::gaps(list, &choice);
    let count = |flag: fn(&Chapter) -> bool| list.iter().filter(|c| flag(c)).count();
    let opened = number.and_then(|n| list.iter().find(|c| c.chapter_number == n));
    html! {
        section class="min-w-0" data-title=(manga.id) {
            a class="cover block max-w-40" href={ "/m/" (manga.id) } tabindex="-1" aria-hidden="true" { img src={ "/cover/" (manga.id) } alt="" width="320" height="480" decoding="async"; }
            h2 class="mt-3 font-semibold leading-snug" { a class="hover:text-highlight" href={ "/m/" (manga.id) } { (manga.title) } }
            dl class="compare-facts mt-2 text-sm" {
                dt { (tr!("duplicates-fact-source")) } dd { (manga.source.as_ref().map_or_else(|| tr!("duplicates-not-installed"), |s| s.display_name.clone())) }
                dt { (tr!("duplicates-fact-status")) } dd { (library::status(&manga.status)) }
                dt { (tr!("duplicates-fact-author")) }
                dd { (manga.author.as_deref().filter(|a| !a.trim().is_empty()).map_or_else(|| tr!("duplicates-author-unknown"), str::to_string)) }
                dt { (tr!("duplicates-fact-chapters")) } dd class="tabular-nums" { (list.len()) }
                dt { (tr!("duplicates-fact-newest")) }
                dd {
                    @match newest {
                        Some(c) => { (tr!("duplicates-newest", chapter = &c.name, age = when(chapters::upload(c) / 1000))) },
                        None => (tr!("duplicates-none-value")),
                    }
                }
                dt { (tr!("duplicates-fact-missing")) } dd {
                    @if gaps.is_empty() { (tr!("duplicates-none-value")) } @else {
                        @for gap in gaps.iter().take(3) { span class="block" { (gap.text()) } }
                        @if gaps.len() > 3 { span class="block text-muted" { (tr!("duplicates-more-gaps", count = gaps.len() - 3)) } }
                    }
                }
                dt { (tr!("duplicates-fact-read")) } dd class="tabular-nums" { (count(|c| c.is_read)) }
                dt { (tr!("duplicates-fact-bookmarked")) } dd class="tabular-nums" { (count(|c| c.is_bookmarked)) }
                dt { (tr!("duplicates-fact-downloaded")) } dd class="tabular-nums" { (count(|c| c.is_downloaded)) }
            }
            div class="mt-3 flex flex-col items-start gap-1" {
                @if let Some(chapter) = opened {
                    a class={ (BUTTON) " -ml-3" } href={ "/r/" (chapter.id) } data-open-chapter { (icon!("book")) (tr!("duplicates-open", chapter = &chapter.name)) }
                } @else if let Some(n) = number {
                    p class="text-sm text-muted" { (tr!("duplicates-no-chapter", number = n)) }
                }
                a class=(PRIMARY) href={ "/duplicates/keep?keep=" (manga.id) "&ids=" (all) } { (icon!("check2")) (tr!("duplicates-keep-this")) }
            }
        }
    }
}

#[derive(Deserialize)]
pub struct KeepAsk {
    keep: i64,
    #[serde(default)]
    ids: String,
}

/// What merging each other title into the kept one changes.
fn plans(kept: &Manga, others: &[&Manga]) -> Vec<migrate::Plan> {
    others.iter().map(|other| migrate::plan(&other.chapters.nodes, &kept.chapters.nodes)).collect()
}

pub async fn keep_page(State(app): Shared, settings: Settings, Query(ask): Query<KeepAsk>) -> Result<Response, Failure> {
    let ids = parse_ids(&ask.ids);
    let titles = titles(&app, &settings, &ids).await?;
    let Some(titles) = titles else { return Ok(not_comparable(&app.frame(settings).await)) };
    let Some(kept) = titles.iter().find(|t| t.id == ask.keep) else { return Ok(not_comparable(&app.frame(settings).await)) };
    let others: Vec<&Manga> = titles.iter().filter(|t| t.id != ask.keep).collect();
    let plans = plans(kept, &others);
    let downloaded: usize = others.iter().map(|o| o.chapters.nodes.iter().filter(|c| c.is_downloaded).count()).sum();
    let frame = app.frame(settings).await;
    Ok(layout(&tr!("duplicates-keep-title"), Place::Library, &frame, &Default::default(), &["duplicates.js"], html! {
        main class="max-w-2xl px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
            div class="flex items-center gap-3" {
                (back(&format!("/duplicates/compare?ids={}", ids_text(&ids)), &tr!("duplicates-compare-title")))
                h1 class="min-w-0 text-2xl font-bold tracking-tight" { (tr!("duplicates-keep-heading")) }
            }
            div class="mt-4 flex gap-4" {
                div class="cover w-24 shrink-0" { img src={ "/cover/" (kept.id) } alt="" width="320" height="480"; }
                div class="min-w-0" {
                    p class="font-semibold leading-snug" { (kept.title) }
                    p class="text-sm text-muted" { (kept.source.as_ref().map_or_else(|| tr!("duplicates-no-source"), |s| s.display_name.clone())) }
                    p class="text-sm text-muted" {
                        (tr!("duplicates-keep-counts", count = kept.chapters.nodes.len(), read = kept.chapters.nodes.iter().filter(|c| c.is_read).count()))
                    }
                }
            }
            ul id="keep-plan" class="mt-6 space-y-3 text-sm" {
                @for (other, plan) in others.iter().zip(&plans) {
                    li {
                        p class="font-semibold" {
                            @match &other.source {
                                Some(s) => (tr!("duplicates-from", title = &other.title, source = &s.display_name)),
                                None => (tr!("duplicates-from-no-source", title = &other.title)),
                            }
                        }
                        p { (tr!("duplicates-plan-read", count = plan.read.len())) }
                        @if !plan.started.is_empty() { p { (tr!("duplicates-plan-started", count = plan.started.len())) } }
                        @if !plan.bookmarked.is_empty() { p { (tr!("duplicates-plan-bookmarked", count = plan.bookmarked.len())) } }
                        p class="text-muted" { (tr!("duplicates-plan-leaves")) }
                    }
                }
                li class="text-muted" { (tr!("duplicates-plan-nothing-unread")) }
            }
            @if kept.chapters.nodes.is_empty() {
                p class="mt-6 text-sm text-highlight" { (tr!("duplicates-keep-no-chapters")) }
            } @else {
                @if downloaded > 0 {
                    label class="mt-6 flex items-center gap-2 text-sm" {
                        input id="delete-downloads" type="checkbox";
                        span { (tr!("duplicates-delete-downloads", count = downloaded)) }
                    }
                }
                button class={ (PRIMARY) " mt-6" } data-keep=(kept.id) data-others=(ids_text(&others.iter().map(|o| o.id).collect::<Vec<_>>())) { (icon!("check2")) (tr!("duplicates-keep-this")) }
            }
        }
    }).into_response())
}

#[derive(Deserialize)]
pub struct Dismiss {
    ids: Vec<i64>,
}

pub async fn dismiss(State(app): Shared, headers: HeaderMap, Json(body): Json<Dismiss>) -> Response {
    if !is_own_request(&headers) || body.ids.len() < 2 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = async {
        let mut kept = app.api.global_meta(DISMISSED_META).await?.map(|t| duplicates::parse_dismissed(&t)).unwrap_or_default();
        kept.insert(duplicates::mark(&body.ids));
        let mut list: Vec<String> = kept.into_iter().collect();
        list.sort();
        app.api.set_global_meta(DISMISSED_META, &list.join(",")).await
    }
    .await;
    app.not_duplicates.forget();
    outcome(result)
}

#[derive(Deserialize)]
pub struct KeepBody {
    keep: i64,
    others: Vec<i64>,
    #[serde(default)]
    delete_downloads: bool,
}

/// Merges each other title into the kept one, one at a time, reading the kept one again in
/// between so its progress is never overwritten.
pub async fn keep(State(app): Shared, settings: Settings, headers: HeaderMap, Json(body): Json<KeepBody>) -> Response {
    if !is_own_request(&headers) || body.others.is_empty() || body.others.contains(&body.keep) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let privacy = app.privacy(&settings).await;
    if privacy.hides(body.keep) || body.others.iter().any(|id| privacy.hides(*id)) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let result = async {
        for &other in &body.others {
            let (old, kept) = tokio::try_join!(app.api.manga(other), app.api.manga(body.keep))?;
            if kept.chapters.nodes.is_empty() {
                return Err("The title to keep has no chapters".to_string());
            }
            migrate::run(&app.api, &old, &kept).await?;
            let downloaded: Vec<i64> = old.chapters.nodes.iter().filter(|c| c.is_downloaded).map(|c| c.id).collect();
            if body.delete_downloads && !downloaded.is_empty() {
                app.api.delete_downloads(&downloaded).await?;
            }
        }
        Ok(())
    }
    .await;
    app.forget();
    app.updates.forget();
    app.saving.mark_changed();
    outcome(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_read_once_each() {
        assert_eq!(parse_ids("3, 7,x,3,9"), [3, 7, 9]);
    }
}
