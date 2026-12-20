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

#[derive(Deserialize)]
pub struct CalendarQuery {
    #[serde(default)]
    cat: Option<i64>,
}

/// One title on one day: chapters that came out, or the chapter expected.
struct Item<'a> {
    card: &'a Card,
    what: String,
    /// Expected, with how sure; None when it came out.
    estimate: Option<&'a Estimate>,
}

type Days<'a> = Vec<(Date, Vec<Item<'a>>)>;

/// What the page shows, worked out from the plan.
struct Shown<'a> {
    /// Monday to Sunday of this week.
    week: Days<'a>,
    /// Later days with something expected.
    coming: Days<'a>,
    /// Expected before today, and still not out.
    late: Vec<(&'a Card, &'a Estimate)>,
    /// Out in the weeks before this one, newest first.
    past: Days<'a>,
}

pub async fn calendar_page(
    State(app): Shared,
    settings: Settings,
    headers: HeaderMap,
    RawQuery(raw): RawQuery,
    Query(query): Query<CalendarQuery>,
) -> Result<Response, Failure> {
    let (cards, categories) = tokio::try_join!(app.cards(), app.category_list())?;
    let plan = app.calendar().await;
    let privacy = app.privacy(&settings).await;
    let (cards, categories) = (privacy.cards(cards), privacy.categories(categories));
    // Without a query, the category it was last looked at with.
    let remembered = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|c| c.trim().strip_prefix(&format!("{COOKIE}=")).and_then(|v| v.parse::<i64>().ok()));
    let category = if raw.is_some() { query.cat } else { remembered }.filter(|id| categories.iter().any(|c| c.id == *id));
    let titles: HashMap<i64, &Card> = cards.iter().filter(|c| category.is_none_or(|id| c.is_in(id))).map(|c| (c.id, c)).collect();
    let today = plan.today.unwrap_or_else(|| jiff::ZonedDateTime::now().date());
    let shown = arrange(&plan, &titles, today);
    let made = jiff::Timestamp::from_second(plan.made)
        .ok()
        .filter(|_| plan.made > 0)
        .map(|t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%H:%M").to_string());
    let frame = app.frame(settings).await;
    let page = calendar_view(&shown, &categories, category, today, made.as_deref(), &frame);
    let cookie = format!("{COOKIE}={}; Path=/; Max-Age=31536000; SameSite=Lax", category.map_or("all".into(), |c| c.to_string()));
    Ok(([(header::SET_COOKIE, cookie)], page).into_response())
}

fn monday_of(day: Date) -> Date {
    day.checked_sub(i64::from(day.weekday().to_monday_zero_offset()).days()).unwrap_or(day)
}

fn add(day: Date, days: i64) -> Date {
    day.checked_add(days.days()).unwrap_or(day)
}

/// "Chapter 44" when the number is known.
fn expected(last: f64) -> String {
    match next_number(last) {
        Some(number) => tr!("calendar-chapter", number = number.to_string()),
        None => tr!("calendar-next-chapter"),
    }
}

/// A day in one of the `date-` forms.
fn on(form: &str, day: Date) -> String {
    day.to_zoned_datetime(jiff::tz::TimeZone::UTC).map(|day| crate::i18n::date(form, &day)).unwrap_or_default()
}

fn arrange<'a>(plan: &'a crate::calendar::Plan, titles: &HashMap<i64, &'a Card>, today: Date) -> Shown<'a> {
    let monday = monday_of(today);
    let sunday = add(monday, 6);
    let first = add(today, -crate::calendar::DAYS_BACK);
    let last = add(today, crate::calendar::DAYS_AHEAD);
    let mut days: HashMap<Date, Vec<Item>> = HashMap::new();
    // What came out: a line per title and day.
    let mut out: Vec<(Date, i64, Vec<&str>)> = Vec::new();
    for chapter in plan.released.iter().filter(|r| titles.contains_key(&r.manga) && r.day >= first) {
        match out.iter_mut().find(|(d, m, _)| *d == chapter.day && *m == chapter.manga) {
            Some((_, _, names)) => names.push(&chapter.name),
            None => out.push((chapter.day, chapter.manga, vec![&chapter.name])),
        }
    }
    for (day, manga, names) in out {
        let what = if names.len() == 1 { names[0].to_string() } else { tr!("calendar-chapters", count = names.len()) };
        days.entry(day).or_default().push(Item { card: titles[&manga], what, estimate: None });
    }
    let mut late = Vec::new();
    for (manga, estimate) in plan.estimates.iter().filter(|(m, _)| titles.contains_key(m)) {
        if estimate.is_late {
            late.push((titles[manga], estimate));
        } else if estimate.next <= last {
            let what = expected(plan.last_number.get(manga).copied().unwrap_or(-1.0));
            days.entry(estimate.next).or_default().push(Item { card: titles[manga], what, estimate: Some(estimate) });
        }
    }
    late.sort_by_key(|(card, estimate)| (estimate.next, card.title.to_lowercase()));
    for items in days.values_mut() {
        items.sort_by_key(|item| (item.estimate.is_some(), item.card.title.to_lowercase()));
    }
    let week = (0..7).map(|i| add(monday, i)).map(|day| (day, days.remove(&day).unwrap_or_default())).collect();
    let mut rest: Days = days.into_iter().collect();
    rest.sort_by_key(|(day, _)| *day);
    let (mut past, coming): (Days, Days) = rest.into_iter().partition(|(day, _)| *day < monday);
    past.reverse();
    let coming = coming.into_iter().filter(|(day, _)| *day > sunday).collect();
    Shown { week, coming, late, past }
}

/// The cover, framed as it is: solid when expected for sure, dashed when rough, ticked when out.
fn cover(item: &Item, size: &str) -> Html {
    let mark = match item.estimate {
        None => "out",
        Some(e) if e.is_certain => "sure",
        Some(_) => "rough",
    };
    html! {
        span class={ "cal-cover " (size) " " (mark) } {
            img src={ "/cover/" (item.card.id) } alt="" width="320" height="480" loading="lazy" decoding="async";
            @if item.estimate.is_none() { span class="cal-tick" aria-hidden="true" { (icon!("check2")) } }
        }
    }
}

/// How sure, in words, for screen readers and the lists.
fn how(item: &Item) -> String {
    match item.estimate {
        None => tr!("calendar-out"),
        Some(e) => e.rhythm(),
    }
}

fn calendar_view(shown: &Shown, categories: &[Category], category: Option<i64>, today: Date, made: Option<&str>, frame: &Frame) -> Html {
    let own: Vec<&Category> = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY || categories.len() == 1).collect();
    let nothing = shown.week.iter().all(|(_, items)| items.is_empty()) && shown.coming.is_empty() && shown.late.is_empty();
    layout(
        &tr!("calendar-title"),
        Place::Calendar,
        frame,
        &Default::default(),
        &[],
        html! {
            main class="max-w-6xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
                div class="flex flex-wrap items-center gap-3" {
                    h1 class="flex-1 text-2xl font-bold tracking-tight" { (tr!("calendar-title")) }
                    select class=(MENU) data-go aria-label=(tr!("calendar-which-titles")) autocomplete="off" {
                        option value="/calendar?" selected[category.is_none()] { (tr!("calendar-whole-library")) }
                        @for c in &own { option value={ "/calendar?cat=" (c.id) } selected[category == Some(c.id)] { (c.name) } }
                    }
                }
                p class="mt-1 max-w-prose text-sm text-muted" {
                    (tr!("calendar-estimated"))
                    @if let Some(made) = made { " " (tr!("calendar-worked-out", time = made)) }
                }
                ul class="cal-legend" aria-label=(tr!("calendar-legend")) {
                    li { span class="cal-swatch sure" {} (tr!("calendar-legend-sure")) }
                    li { span class="cal-swatch rough" {} (tr!("calendar-legend-rough")) }
                    li { span class="cal-swatch out" { (icon!("check2")) } (tr!("calendar-legend-out")) }
                }

                section id="week" class="cal-week" aria-label=(tr!("calendar-this-week")) {
                    // Phones start at today; earlier days of the week open with this.
                    @if shown.week.iter().any(|(day, items)| *day < today && !items.is_empty()) {
                        label class="cal-earlier" {
                            input id="cal-earlier" type="checkbox" autocomplete="off" class="size-5 accent-brand";
                            (tr!("calendar-earlier-this-week"))
                        }
                    }
                    @for (day, items) in &shown.week {
                        div class={ "cal-day" @if *day == today { " today" } @if *day < today { " past" } @if items.is_empty() { " empty" } }
                            data-day=(day.to_string()) {
                            h2 class="cal-date" {
                                span class="cal-number" { (day.day()) }
                                span class="cal-weekday" { @if *day == today { (tr!("calendar-today-heading")) } @else { (crate::i18n::weekday(i64::from(day.weekday().to_monday_one_offset()), true)) } }
                            }
                            @if items.is_empty() {
                                p class="cal-none" { @if *day == today { (tr!("calendar-nothing-due")) } }
                            }
                            ul {
                                @for item in items {
                                    li class={ "item " @if item.estimate.is_some() { "expected" } @else { "released" } } {
                                        a class="cal-item" href={ "/m/" (item.card.id) } {
                                            (cover(item, "small"))
                                            span class="min-w-0" {
                                                span class="cal-title" { (item.card.title) }
                                                span class="cal-what" { (item.what) span class="sr-only" { ", " (how(item)) } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                @if nothing {
                    p class=(EMPTY) { (tr!("calendar-nothing")) }
                }

                div class="mt-10 grid gap-10 lg:grid-cols-[minmax(0,1fr)_20rem]" {
                    section id="coming" aria-labelledby="coming-title" {
                        h2 id="coming-title" class="cal-heading" { (tr!("calendar-coming")) }
                        @if shown.coming.is_empty() { p class="mt-2 text-sm text-muted" { (tr!("calendar-coming-none")) } }
                        @for (day, items) in &shown.coming {
                            div class="cal-row-day" data-day=(day.to_string()) {
                                h3 class="cal-row-date" {
                                    (on("wd-day-mon", *day))
                                    span class="text-muted font-normal" { (tr!("calendar-in-days", count = (*day - today).get_days())) }
                                }
                                ul {
                                    @for item in items {
                                        li class="item expected" {
                                            a class="cal-row" href={ "/m/" (item.card.id) } {
                                                (cover(item, "tiny"))
                                                span class="min-w-0 flex-1" { span class="cal-title" { (item.card.title) } span class="cal-what" { (item.what) } }
                                                span class="cal-how" { (how(item)) }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    aside class="grid content-start gap-10" {
                        @if !shown.late.is_empty() {
                            section id="late" aria-labelledby="late-title" {
                                h2 id="late-title" class="cal-heading" { (tr!("calendar-late")) }
                                ul class="mt-2" {
                                    @for (card, estimate) in &shown.late {
                                        @let behind = (today - estimate.next).get_days();
                                        li {
                                            a class="cal-row" href={ "/m/" (card.id) } {
                                                span class="min-w-0 flex-1 cal-title" { (card.title) }
                                                span class="cal-how text-highlight" { (tr!("calendar-days-late", count = behind)) }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        @if !shown.past.is_empty() {
                            details id="past" class="group" {
                                summary class="cal-heading cursor-pointer" { (tr!("calendar-past")) }
                                @for (day, items) in &shown.past {
                                    div class="cal-row-day" data-day=(day.to_string()) {
                                        h3 class="cal-row-date" { (on("wd-day-mon", *day)) }
                                        ul {
                                            @for item in items {
                                                li class="item released" {
                                                    a class="cal-row" href={ "/m/" (item.card.id) } {
                                                        span class="min-w-0 flex-1 cal-title" { (item.card.title) }
                                                        span class="cal-how" { (item.what) }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}

/// "Next chapter: every Friday" for the page of a title, when there is an estimate.
pub fn next_line(estimate: &Estimate, today: Date) -> String {
    if estimate.is_late {
        tr!("calendar-next-late", day = day_label(estimate.next, today))
    } else {
        tr!("calendar-next", when = estimate.label(today))
    }
}
