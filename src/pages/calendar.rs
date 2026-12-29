//! The calendar, a week at a time: what came out in the weeks before, and when the next chapters
//! are likely to come in this week and the ones after.
use crate::app::*;
use crate::calendar::{Estimate, day_label, next_number};
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use axum::{
    Router,
    extract::{Query, RawQuery, State},
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
    routing::get,
};
use jiff::ToSpan;
use jiff::civil::Date;
use maud::{Html, html};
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
    /// Weeks from this one: -1 the one before, 1 the next.
    #[serde(default)]
    week: i64,
}

/// The weeks there is something to show for: chapters out are kept `DAYS_BACK`, estimates reach
/// `DAYS_AHEAD`.
const WEEKS_BACK: i64 = crate::calendar::DAYS_BACK / 7;
const WEEKS_AHEAD: i64 = crate::calendar::DAYS_AHEAD / 7;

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
    /// Monday to Sunday of the week shown.
    week: Days<'a>,
    /// Weeks from this one.
    offset: i64,
    /// Expected before today, and still not out.
    late: Vec<(&'a Card, &'a Estimate)>,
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
    let shown = arrange(&plan, &titles, today, query.week.clamp(-WEEKS_BACK, WEEKS_AHEAD));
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

fn arrange<'a>(plan: &'a crate::calendar::Plan, titles: &HashMap<i64, &'a Card>, today: Date, offset: i64) -> Shown<'a> {
    let monday = add(monday_of(today), offset * 7);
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
        } else {
            // The next chapter, and the ones after at the usual gap, so later weeks show them too.
            let number = plan.last_number.get(manga).copied().unwrap_or(-1.0);
            let (mut day, mut ahead) = (estimate.next, 0.0);
            while day <= last {
                let what = expected(if number >= 0.0 { number + ahead } else { number });
                days.entry(day).or_default().push(Item { card: titles[manga], what, estimate: Some(estimate) });
                if estimate.gap <= 0 {
                    break;
                }
                (day, ahead) = (add(day, estimate.gap), ahead + 1.0);
            }
        }
    }
    late.sort_by_key(|(card, estimate)| (estimate.next, card.title.to_lowercase()));
    for items in days.values_mut() {
        items.sort_by_key(|item| (item.estimate.is_some(), item.card.title.to_lowercase()));
    }
    let week = (0..7).map(|i| add(monday, i)).map(|day| (day, days.remove(&day).unwrap_or_default())).collect();
    Shown { week, offset, late }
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
    let is_this_week = shown.offset == 0;
    let empty = shown.week.iter().all(|(_, items)| items.is_empty());
    // Another week keeps the category chosen.
    let week_link = |offset: i64| {
        let mut address = String::from("/calendar?");
        if let Some(id) = category {
            address += &format!("cat={id}&");
        }
        if offset != 0 {
            address += &format!("week={offset}");
        }
        address.trim_end_matches('&').to_string()
    };
    let (first, last) = (shown.week.first().map(|(d, _)| *d).unwrap_or(today), shown.week.last().map(|(d, _)| *d).unwrap_or(today));
    let range = tr!("calendar-week-range", from = on("day-mon", first), to = on("day-mon", last));
    layout(
        &tr!("calendar-title"),
        Place::Calendar,
        frame,
        &Default::default(),
        &[],
        html! {
            main class="px-3 pb-12 pt-2 sm:px-6 md:pt-5" {
                div class="flex flex-wrap items-center gap-x-3 gap-y-1" {
                    h1 class={ (HEADING) " flex-1 md:flex-none" } { (tr!("calendar-title")) }
                    // A week at a time: back to what came out, ahead to what is expected.
                    nav class="cal-weeks max-md:order-2 max-md:w-full max-md:justify-between" aria-label=(tr!("calendar-weeks")) {
                        @if shown.offset > -WEEKS_BACK {
                            a class=(BUTTON) href=(week_link(shown.offset - 1)) data-replace title=(tr!("calendar-previous-week")) { (icon!("chevron-left")) span class="sr-only" { (tr!("calendar-previous-week")) } }
                        } @else { span class={ (BUTTON) " opacity-40" } aria-hidden="true" { (icon!("chevron-left")) } }
                        h2 class="cal-range" aria-live="polite" { (range) }
                        @if shown.offset < WEEKS_AHEAD {
                            a class=(BUTTON) href=(week_link(shown.offset + 1)) data-replace title=(tr!("calendar-next-week")) { (icon!("chevron-right")) span class="sr-only" { (tr!("calendar-next-week")) } }
                        } @else { span class={ (BUTTON) " opacity-40" } aria-hidden="true" { (icon!("chevron-right")) } }
                        @if !is_this_week { a class={ (BUTTON) " border border-line" } href=(week_link(0)) data-replace { (tr!("calendar-this-week")) } }
                    }
                    button type="button" class={ (BUTTON) " max-md:order-1 md:order-last" } data-open="legend" aria-haspopup="dialog" aria-label=(tr!("calendar-legend")) title=(tr!("calendar-legend")) { (icon!("info-circle")) }
                    select class={ (MENU) " max-md:order-1 md:ml-auto" } data-go aria-label=(tr!("calendar-which-titles")) autocomplete="off" {
                        option value="/calendar?" selected[category.is_none()] { (tr!("calendar-whole-library")) }
                        @for c in &own { option value={ "/calendar?cat=" (c.id) } selected[category == Some(c.id)] { (c.name) } }
                    }
                }
                (crate::filter_ui::panel("legend", &tr!("calendar-legend"), None, html! {
                    ul class="flex flex-col gap-4 py-2 text-sm" aria-labelledby="legend-title" {
                        li class="flex items-center gap-4" { span class="cal-swatch sure" {} (tr!("calendar-legend-sure")) }
                        li class="flex items-center gap-4" { span class="cal-swatch rough" {} (tr!("calendar-legend-rough")) }
                        li class="flex items-center gap-4" { span class="cal-swatch out" { (icon!("check2")) } (tr!("calendar-legend-out")) }
                    }
                    p class="mt-3 border-t border-line pt-3 text-sm text-muted" {
                        (tr!("calendar-estimated"))
                        @if let Some(made) = made { " " (tr!("calendar-worked-out", time = made)) }
                    }
                }))

                section id="week" class={ "cal-week" @if is_this_week { " current" } } aria-label=(range) {
                    // On phones this week starts at today; its earlier days open with this.
                    @if is_this_week && shown.week.iter().any(|(day, items)| *day < today && !items.is_empty()) {
                        label class="cal-earlier" {
                            input id="cal-earlier" type="checkbox" autocomplete="off" class="size-5 accent-brand";
                            (tr!("calendar-earlier-this-week"))
                        }
                    }
                    @for (day, items) in &shown.week {
                        div class={ "cal-day" @if *day == today { " today" } @if *day < today { " past" } @if items.is_empty() { " empty" } }
                            data-day=(day.to_string()) {
                            h3 class="cal-date" {
                                span class="cal-number" { (day.day()) }
                                span class="cal-weekday" { @if *day == today { (tr!("calendar-today-heading")) } @else { (crate::i18n::weekday(i64::from(day.weekday().to_monday_one_offset()), true)) } }
                            }
                            @if items.is_empty() {
                                p class="cal-none" { @if *day == today { (tr!("calendar-nothing-due")) } }
                            }
                            ul {
                                @for item in items {
                                    li class={ "item " @if item.estimate.is_some() { "expected" } @else { "released" } } {
                                        a class="cal-item" href={ "/m/" (item.card.id) } title=(item.card.title) {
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

                @if empty {
                    (crate::ui::empty(icon!("calendar3"), &if is_this_week { tr!("calendar-nothing") } else { tr!("calendar-week-empty") }, None))
                }

                @if is_this_week && !shown.late.is_empty() {
                    section id="late" class="mt-8" aria-labelledby="late-title" {
                        h2 id="late-title" class="cal-heading" { (tr!("calendar-late")) }
                        ul class="cal-late" {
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
