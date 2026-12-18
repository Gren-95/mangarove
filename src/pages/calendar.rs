//! The calendar: what came out lately, and when the next chapters are likely to come.
use crate::app::*;
use crate::calendar::{day_label, next_number, Estimate};
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use axum::{
    extract::{Query, RawQuery, State},
    http::{header, HeaderMap},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use jiff::civil::Date;
use jiff::ToSpan;
use maud::{html, Html};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/calendar", get(calendar_page))
}

/// Remembers the category the calendar was last looked at with.
const COOKIE: &str = "mangarove_calendar";
/// Weeks shown: the last one and four ahead.
const WEEKS_BACK: i64 = 1;
const WEEKS_AHEAD: i64 = 4;

#[derive(Deserialize)]
pub struct CalendarQuery {
    #[serde(default)]
    cat: Option<i64>,
}

/// What happens on one day for one title.
struct Item<'a> {
    card: &'a Card,
    /// Chapters that came out, or the expected chapter.
    what: String,
    estimate: Option<&'a Estimate>,
}

pub async fn calendar_page(State(app): Shared, settings: Settings, headers: HeaderMap, RawQuery(raw): RawQuery, Query(query): Query<CalendarQuery>) -> Result<Response, Failure> {
    let (cards, categories) = tokio::try_join!(app.cards(), app.category_list())?;
    let plan = app.calendar().await;
    let privacy = app.privacy(&settings).await;
    let (cards, categories) = (privacy.cards(cards), privacy.categories(categories));
    // Without a query, the category it was last looked at with.
    let remembered = headers.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'))
        .find_map(|c| c.trim().strip_prefix(&format!("{COOKIE}=")).and_then(|v| v.parse::<i64>().ok()));
    let category = if raw.is_some() { query.cat } else { remembered }.filter(|id| categories.iter().any(|c| c.id == *id));
    let shown: HashMap<i64, &Card> = cards.iter().filter(|c| category.is_none_or(|id| c.is_in(id))).map(|c| (c.id, c)).collect();
    let today = plan.today.unwrap_or_else(|| jiff::ZonedDateTime::now().date());
    let start = monday_of(today).checked_sub((WEEKS_BACK * 7).days()).unwrap_or(today);
    let end = start.checked_add(((WEEKS_BACK + WEEKS_AHEAD + 1) * 7 - 1).days()).unwrap_or(today);

    let mut days: Vec<(Date, Vec<Item>)> = Vec::new();
    let mut day = start;
    while day <= end {
        days.push((day, Vec::new()));
        day = day.checked_add(1.day()).unwrap_or(end.checked_add(1.day()).unwrap_or(end));
    }
    // What came out, a line per title and day.
    let mut released: Vec<(Date, i64, Vec<&str>)> = Vec::new();
    for chapter in plan.released.iter().filter(|r| shown.contains_key(&r.manga) && r.day >= start) {
        match released.iter_mut().find(|(d, m, _)| *d == chapter.day && *m == chapter.manga) {
            Some((_, _, names)) => names.push(&chapter.name),
            None => released.push((chapter.day, chapter.manga, vec![&chapter.name])),
        }
    }
    for (day, manga, names) in &released {
        let what = if names.len() == 1 { names[0].to_string() } else { format!("{} chapters", names.len()) };
        if let Some(i) = days.iter().position(|(d, _)| d == day) {
            days[i].1.push(Item { card: shown[manga], what, estimate: None });
        }
    }
    let mut late: Vec<(&Card, &Estimate)> = Vec::new();
    for (manga, estimate) in plan.estimates.iter().filter(|(m, _)| shown.contains_key(m)) {
        if estimate.is_late {
            late.push((shown[manga], estimate));
            continue;
        }
        let what = expected(plan.last_number.get(manga).copied().unwrap_or(-1.0));
        if let Some(i) = days.iter().position(|(d, _)| *d == estimate.next) {
            days[i].1.push(Item { card: shown[manga], what, estimate: Some(estimate) });
        }
    }
    late.sort_by_key(|(card, estimate)| (estimate.next, card.title.to_lowercase()));
    for (_, items) in &mut days {
        items.sort_by_key(|item| (item.estimate.is_some(), item.card.title.to_lowercase()));
    }
    let frame = app.frame(settings).await;
    let made = jiff::Timestamp::from_second(plan.made).ok().filter(|_| plan.made > 0).map(|t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%H:%M").to_string());
    let page = calendar_view(&days, &late, &categories, category, today, made.as_deref(), &frame);
    let cookie = format!("{COOKIE}={}; Path=/; Max-Age=31536000; SameSite=Lax", category.map_or("all".into(), |c| c.to_string()));
    Ok(([(header::SET_COOKIE, cookie)], page).into_response())
}

fn monday_of(day: Date) -> Date {
    day.checked_sub(i64::from(day.weekday().to_monday_zero_offset()).days()).unwrap_or(day)
}

/// "Chapter 44" when the number is known.
fn expected(last: f64) -> String {
    match next_number(last) {
        Some(number) => format!("Chapter {number}"),
        None => "Next chapter".into(),
    }
}

fn calendar_view(days: &[(Date, Vec<Item>)], late: &[(&Card, &Estimate)], categories: &[Category], category: Option<i64>, today: Date, made: Option<&str>, frame: &Frame) -> Html {
    let own: Vec<&Category> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY || categories.len() == 1).collect();
    layout("Calendar", Place::Calendar, frame, &Default::default(), &[], html! {
        main class="max-w-6xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
            div class="flex flex-wrap items-center gap-3" {
                h1 class="flex-1 text-2xl font-bold tracking-tight" { "Calendar" }
                select class=(MENU) data-go aria-label="Which titles" autocomplete="off" {
                    option value="/calendar?" selected[category.is_none()] { "Whole library" }
                    @for c in &own { option value={ "/calendar?cat=" (c.id) } selected[category == Some(c.id)] { (c.name) } }
                }
            }
            p class="mt-2 text-sm text-muted" {
                "Sources publish no release dates, so coming days are estimates from earlier releases. "
                "Ones that repeat on a weekday are marked \"every\"; rough ones say \"around\"."
                @if let Some(made) = made { " Worked out at " (made) ", again every hour." }
            }
            @if !late.is_empty() {
                section id="late" class="mt-6" {
                    h2 class="border-b border-line pb-2 font-bold" { "Expected earlier" }
                    ul class="mt-2" {
                        @for (card, estimate) in late {
                            li class="flex min-h-11 items-center gap-2 text-sm" {
                                a class="min-w-0 flex-1 truncate hover:text-highlight" href={ "/m/" (card.id) } { (card.title) }
                                span class="text-muted" { "expected " (estimate.label(today)) }
                            }
                        }
                    }
                }
            }
            div id="days" class="days mt-6" {
                @for name in ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"] {
                    p class="weekday" aria-hidden="true" { (&name[..3]) }
                }
                @for (day, items) in days {
                    section class={ "day" @if items.is_empty() { " empty" } @if *day == today { " today" } @if *day < today { " past" } }
                        data-day=(day.to_string()) aria-label=(day.strftime("%A %-d %B").to_string()) {
                        h2 class="day-name" {
                            @if *day == today { "Today" } @else { (day.strftime("%a %-d %b").to_string()) }
                        }
                        ul {
                            @for item in items {
                                li class={ "item" @if item.estimate.is_some() { " expected" } @else { " released" } } title={ (item.card.title) ": " (item.what) } {
                                    a class="block truncate font-medium hover:text-highlight" href={ "/m/" (item.card.id) } { (item.card.title) }
                                    span class="block truncate text-xs text-muted" {
                                        (item.what)
                                        @if let Some(estimate) = item.estimate {
                                            @if estimate.is_certain { " · " (estimate.label(today)) } @else { " · around" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    })
}

/// "Next chapter: every Friday" for the page of a title, when there is an estimate.
pub fn next_line(estimate: &Estimate, today: Date) -> String {
    if estimate.is_late {
        format!("Next chapter: expected earlier, {}", day_label(estimate.next, today))
    } else {
        format!("Next chapter: {}", estimate.label(today))
    }
}
