//! /feed/<key>/…: the feed of new chapters, the status for dashboards, and covers for both. Only
//! for reading, and only with the key; a wrong one gets the same answer as an unknown address.
use crate::app::*;
use crate::settings::Settings;
use crate::suwayomi::DEFAULT_CATEGORY;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::{
    hash::{Hash, Hasher},
    sync::Arc,
};

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/feed/{key}/updates.xml", get(updates_feed))
        .route("/feed/{key}/status.json", get(status))
        .route("/feed/{key}/calendar.ics", get(calendar_feed))
        .route("/feed/{key}/cover/{id}", get(cover))
        .route("/api/feeds", post(change_key))
}

fn denied() -> Response {
    StatusCode::NOT_FOUND.into_response()
}

/// Where Mangarove is, for the links in a feed: PUBLIC_URL, else the address it was asked on.
fn site(app: &App, headers: &HeaderMap) -> String {
    if !app.public_url.is_empty() {
        return app.public_url.clone();
    }
    asked_site(headers)
}

#[derive(Deserialize)]
pub struct FeedQuery {
    category: Option<i64>,
    #[serde(default, deserialize_with = "crate::library::flag")]
    group: bool,
}

pub async fn updates_feed(State(app): Shared, Path(key): Path<String>, Query(query): Query<FeedQuery>, headers: HeaderMap) -> Response {
    if !app.feed_key.opens(&key) {
        return denied();
    }
    let (updates, cards, categories) = match tokio::try_join!(app.latest_updates(), app.cards(), app.category_list()) {
        Ok(((updates, _), cards, categories)) => (crate::groups::once(updates, &cards), cards, categories),
        Err(cause) => return Failure(cause).into_response(),
    };
    // Feeds never show private categories: nobody can show them there.
    let privacy = app.privacy(&Settings::default()).await;
    let (mut updates, cards, categories) = (updates, privacy.cards(cards), privacy.categories(categories));
    updates.retain(|u| !privacy.hides(u.manga.id));
    // Feeds have no reader to take a language from, so their words stay in English.
    let (updates, title) = match query.category {
        Some(id) => match categories.iter().find(|c| c.id == id && c.id != DEFAULT_CATEGORY) {
            Some(category) => (crate::feeds::in_category(updates, &cards, id), format!("New chapters in {}", category.name)), // not text
            None => return denied(),
        },
        None => (updates, "New chapters".to_string()), // not text
    };
    let site = site(&app, &headers);
    let (body, newest) = crate::feeds::atom(&title, &updates, &site, &format!("{site}/feed/{key}/cover"), query.group);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    body.hash(&mut hasher);
    let etag = format!("\"{:x}\"", hasher.finish());
    // Feed readers ask often; when nothing changed the answer is empty.
    if headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) {
        return (StatusCode::NOT_MODIFIED, [(header::ETAG, etag)]).into_response();
    }
    let modified = jiff::Timestamp::from_second(newest).unwrap_or_default().strftime("%a, %d %b %Y %H:%M:%S GMT").to_string();
    let headers = [
        (header::CONTENT_TYPE, "application/atom+xml; charset=utf-8".to_string()),
        (header::ETAG, etag),
        (header::LAST_MODIFIED, modified),
    ];
    (headers, body).into_response()
}

/// Numbers for dashboards. The fields only change with a new version (see docs/automation.md).
#[derive(Serialize, Default)]
pub struct Status {
    version: u32,
    suwayomi: bool,
    titles: usize,
    unread_chapters: i64,
    titles_with_unread: usize,
    new_today: usize,
    downloads_waiting: usize,
    downloads_failed: usize,
    failing_titles: usize,
    last_check: Option<String>,
    categories: Vec<CategoryStatus>,
    latest: Vec<Latest>,
}

#[derive(Serialize)]
struct CategoryStatus {
    id: i64,
    name: String,
    titles: usize,
    unread_chapters: i64,
    titles_with_unread: usize,
}

#[derive(Serialize)]
struct Latest {
    title: String,
    chapter: String,
    url: String,
    at: String,
}

/// Expected and released chapters for calendar apps: four weeks back, eight ahead.
pub async fn calendar_feed(State(app): Shared, Path(key): Path<String>, Query(query): Query<FeedQuery>, headers: HeaderMap) -> Response {
    use crate::calendar::{DAYS_AHEAD, Entry, ics, next_number};
    use jiff::ToSpan;
    if !app.feed_key.opens(&key) {
        return denied();
    }
    let (cards, categories) = match tokio::try_join!(app.cards(), app.category_list()) {
        Ok(found) => found,
        Err(cause) => return Failure(cause).into_response(),
    };
    let privacy = app.privacy(&Settings::default()).await;
    let cards = privacy.cards(cards);
    let name = match query.category {
        Some(id) => match privacy.categories(categories).into_iter().find(|c| c.id == id && c.id != DEFAULT_CATEGORY) {
            Some(category) => format!("Mangarove: {}", category.name),
            None => return denied(),
        },
        None => "Mangarove".to_string(),
    };
    let shown: std::collections::HashMap<i64, &crate::suwayomi::Card> =
        cards.iter().filter(|c| query.category.is_none_or(|id| c.is_in(id))).map(|c| (c.id, c)).collect();
    let plan = app.calendar().await;
    let site = site(&app, &headers);
    let host = site.split("://").nth(1).unwrap_or("mangarove").split(['/', ':']).next().unwrap_or("mangarove").to_string();
    let today = plan.today.unwrap_or_else(|| jiff::ZonedDateTime::now().date());
    let last_day = today.checked_add(DAYS_AHEAD.days()).unwrap_or(today);
    let uid = |manga: i64, number: Option<f64>, id: i64| match number {
        Some(n) => format!("m{manga}-c{n}"),
        None => format!("m{manga}-x{id}"),
    };
    let mut entries: Vec<Entry> = plan
        .released
        .iter()
        .filter_map(|r| shown.get(&r.manga).map(|card| (r, card)))
        .map(|(r, card)| Entry {
            uid: uid(r.manga, (r.number >= 0.0).then_some(r.number), r.id),
            day: r.day,
            summary: format!("{}, {}", card.title, r.name),
            url: format!("{site}/r/{}", r.id),
        })
        .collect();
    for (manga, estimate) in plan.estimates.iter().filter(|(m, _)| shown.contains_key(m)) {
        // A late one stays on today until it comes, or the title is taken for stopped.
        let day = if estimate.is_late { today } else { estimate.next };
        if day > last_day {
            continue;
        }
        let number = plan.last_number.get(manga).copied().and_then(next_number);
        // Calendar apps have no reader to take a language from, so the events stay in English.
        let chapter = number.map_or("next chapter".to_string(), |n| format!("chapter {n}")); // not text
        let how = if estimate.is_late {
            ", late"
        } else if estimate.is_certain {
            ""
        } else {
            ", around"
        }; // not text
        entries.push(Entry {
            uid: uid(*manga, number, 0),
            day,
            summary: format!("{}, {chapter} expected{how}", shown[manga].title),
            url: format!("{site}/m/{manga}"),
        }); // not text
    }
    entries.sort_by_key(|e| e.day);
    let stamp = jiff::Timestamp::now().strftime("%Y%m%dT%H%M%SZ").to_string();
    let body = ics(&name, &entries, &host, &stamp);
    ([(header::CONTENT_TYPE, "text/calendar; charset=utf-8"), (header::CACHE_CONTROL, "no-cache")], body).into_response()
}

/// From what is kept in memory, so asking often costs nothing; still answers when Suwayomi is down.
pub async fn status(State(app): Shared, Path(key): Path<String>, headers: HeaderMap) -> Response {
    if !app.feed_key.opens(&key) {
        return denied();
    }
    let check = tokio::time::timeout(std::time::Duration::from_secs(3), app.api.check()).await.ok().and_then(Result::ok);
    let cards = match app.library.peek() {
        Some(cards) => Some(cards),
        None => app.cards().await.ok(),
    };
    let privacy = app.privacy(&Settings::default()).await;
    let categories = privacy.categories(app.categories.peek().unwrap_or_default());
    let mut updates = app.updates.peek().map(|(u, _)| u).unwrap_or_default();
    updates.retain(|u| !privacy.hides(u.manga.id));
    let check = check.map(|mut c| {
        c.failed.retain(|t| !privacy.hides(t.id));
        c
    });
    let (waiting, failed) = app.queue_counts.peek().unwrap_or_default();
    let site = site(&app, &headers);
    let today = jiff::ZonedDateTime::now().date();
    let cards = privacy.cards(cards.unwrap_or_default());
    let count = |list: &[&crate::suwayomi::Card]| {
        (list.iter().map(|c| c.unread_count).sum::<i64>(), list.iter().filter(|c| c.unread_count > 0).count())
    };
    let all: Vec<_> = cards.iter().collect();
    let (unread, with_unread) = count(&all);
    let status = Status {
        version: 1,
        suwayomi: check.is_some(),
        titles: cards.len(),
        unread_chapters: unread,
        titles_with_unread: with_unread,
        new_today: updates
            .iter()
            .filter(|u| {
                u.fetched_at
                    .parse()
                    .ok()
                    .and_then(|s| jiff::Timestamp::from_second(s).ok())
                    .is_some_and(|t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).date() == today)
            })
            .count(),
        downloads_waiting: waiting,
        downloads_failed: failed,
        failing_titles: check.as_ref().map_or(0, |c| c.failed.len()),
        last_check: check.as_ref().and_then(|c| c.last).and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok()).map(|t| t.to_string()),
        categories: categories
            .iter()
            .map(|c| {
                let own: Vec<_> = cards.iter().filter(|card| card.is_in(c.id)).collect();
                let (unread, with_unread) = count(&own);
                CategoryStatus {
                    id: c.id,
                    name: c.name.clone(),
                    titles: own.len(),
                    unread_chapters: unread,
                    titles_with_unread: with_unread,
                }
            })
            .collect(),
        latest: updates
            .iter()
            .take(5)
            .map(|u| Latest {
                title: u.manga.title.clone(),
                chapter: u.name.clone(),
                url: format!("{site}/r/{}", u.id),
                at: jiff::Timestamp::from_second(u.fetched_at.parse().unwrap_or(0)).unwrap_or_default().to_string(),
            })
            .collect(),
    };
    ([(header::CACHE_CONTROL, "no-cache")], Json(status)).into_response()
}

pub async fn cover(State(app): Shared, Path((key, id)): Path<(String, i64)>) -> Response {
    if !app.feed_key.opens(&key) || app.hides_picture(&Settings::default(), id).await {
        return denied();
    }
    match app.covers.get(&app.api, id).await {
        // Feed readers show covers on their own site.
        Ok((mime, bytes)) => {
            let mut reply = picture(&mime, "private, max-age=86400", bytes.into());
            reply.headers_mut().insert("cross-origin-resource-policy", axum::http::HeaderValue::from_static("cross-origin"));
            reply
        }
        Err(_) => denied(),
    }
}

#[derive(Deserialize)]
pub struct KeyChange {
    /// new: a new address (the old one stops working); remove: no address at all.
    op: String,
}

pub async fn change_key(State(app): Shared, headers: HeaderMap, Json(change): Json<KeyChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match change.op.as_str() {
        "new" => match app.feed_key.renew() {
            Ok(_) => StatusCode::NO_CONTENT.into_response(),
            Err(cause) => outcome(Err(cause)),
        },
        "remove" => {
            app.feed_key.remove();
            StatusCode::NO_CONTENT.into_response()
        }
        _ => StatusCode::BAD_REQUEST.into_response(),
    }
}
