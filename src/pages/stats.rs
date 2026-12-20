//! Reading statistics: how much was read, by day, week and month, and what was read most.
use crate::app::*;
use crate::settings::Settings;
use crate::stats::{self, Stats};
use crate::ui::*;
use axum::{
    extract::{Query, State},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use jiff::civil::Date;
use maud::{html, Html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/stats", get(stats_page))
}

#[derive(Deserialize, Default)]
pub struct StatsQuery {
    /// day, week or month.
    #[serde(default)]
    by: String,
}

pub async fn stats_page(State(app): Shared, settings: Settings, Query(query): Query<StatsQuery>) -> Result<Response, Failure> {
    let (read, cards) = tokio::try_join!(app.read_dates.get(&app.api, |api| async move { api.read_dates().await }), app.cards())?;
    let privacy = app.privacy(&settings).await;
    let zone = jiff::tz::TimeZone::system();
    let day_of = |seconds: i64| {
        jiff::Timestamp::from_second(seconds).ok().map(|t| t.to_zoned_datetime(zone.clone())).map(|z| (z.date(), z.hour() as u8))
    };
    let read: Vec<stats::Read> = read
        .iter()
        .filter(|(title, _)| !privacy.hides(*title))
        .filter_map(|(title, at)| day_of(*at).map(|(d, h)| (*title, d, h)))
        .collect();
    let titles: Vec<stats::Title> = privacy
        .cards(cards)
        .into_iter()
        .map(|c| stats::Title {
            id: c.id,
            source: c.source.as_ref().map(|s| s.display_name.clone()).unwrap_or_default(),
            is_complete: matches!(c.status.as_str(), "COMPLETED" | "PUBLISHING_FINISHED"),
            unread: c.unread_count,
            tags: c.genre,
            name: c.title,
        })
        .collect();
    let today = jiff::ZonedDateTime::now().date();
    let worked = stats::work_out(&read, &titles, today);
    let by = match query.by.as_str() {
        "week" => By::Week,
        "month" => By::Month,
        _ => By::Day,
    };
    Ok(stats_view(&worked, by, today, &app.frame(settings).await).into_response())
}

#[derive(Clone, Copy, PartialEq)]
enum By {
    Day,
    Week,
    Month,
}

/// A day in one of the `date-` forms.
fn on(form: &str, day: Date) -> String {
    day.to_zoned_datetime(jiff::tz::TimeZone::UTC).map(|day| crate::i18n::date(form, &day)).unwrap_or_default()
}

/// The bars of the chart: a short label under some, the words in the tooltip and table.
fn series(stats: &Stats, by: By, today: Date) -> (String, Vec<(String, String, usize)>) {
    match by {
        By::Day => (
            tr!("stats-chart-days", days = stats::DAYS),
            stats
                .days
                .iter()
                .map(|(d, n)| {
                    let name = if *d == today { tr!("stats-today") } else { on("wd-day-mon", *d) };
                    (on("day-mon", *d), tr!("stats-bar", name = name, count = *n), *n)
                })
                .collect(),
        ),
        By::Week => (
            tr!("stats-chart-weeks", weeks = stats::WEEKS),
            stats.weeks.iter().map(|(d, n)| (on("day-mon", *d), tr!("stats-bar-week", date = on("day-mon", *d), count = *n), *n)).collect(),
        ),
        By::Month => (
            tr!("stats-chart-months", months = stats::MONTHS),
            stats.months.iter().map(|(d, n)| (on("mon", *d), tr!("stats-bar", name = on("month-year", *d), count = *n), *n)).collect(),
        ),
    }
}

/// Columns from one baseline: the highest carries its number, every one says its own on hover, on
/// focus and to screen readers, and a table holds them all. `short` labels some under the axis.
fn bar_chart(bars: &[(String, String, usize)], column: &str, label_at: impl Fn(usize) -> bool, height: &str) -> Html {
    let most = bars.iter().map(|(_, _, n)| *n).max().unwrap_or(0);
    let peak = bars.iter().rposition(|(_, _, n)| *n == most && most > 0);
    html! {
        @if most == 0 {
            p class=(EMPTY) { (tr!("stats-nothing-in-time")) }
        } @else {
            div class="stat-chart mt-3" {
                div class={ "stat-bars " (height) } {
                    @for (i, (_, words, n)) in bars.iter().enumerate() {
                        div class="stat-slot" role="img" tabindex="0" data-tip=(words) aria-label=(words) {
                            @if Some(i) == peak { span class="stat-peak" { (n) } }
                            span class={ "stat-bar ph-" (if *n == 0 { 0 } else { (n * 100 / most).max(2) }) } {}
                        }
                    }
                }
                div class="stat-axis" aria-hidden="true" {
                    @for (i, (short, _, _)) in bars.iter().enumerate() { span { @if label_at(i) { (short) } } }
                }
            }
            details class="mt-2 text-sm" {
                summary class="cursor-pointer py-2 text-muted" { (tr!("stats-as-table")) }
                table class="stat-table" {
                    thead { tr { th scope="col" { (column) } th scope="col" { (tr!("stats-column-chapters")) } } }
                    tbody { @for (_, words, n) in bars { tr { td { (words.split(':').next().unwrap_or("")) } td { (n) } } } }
                }
            }
        }
    }
}

fn stats_view(stats: &Stats, by: By, today: Date, frame: &Frame) -> Html {
    let (title, bars) = series(stats, by, today);
    let hours: Vec<(String, String, usize)> = stats
        .hours
        .iter()
        .enumerate()
        .map(|(h, n)| {
            (format!("{h:02}"), tr!("stats-bar-hour", from = format!("{h:02}:00"), to = format!("{:02}:00", (h + 1) % 24), count = *n), *n)
        })
        .collect();
    let weekdays: Vec<(String, String, usize)> = stats
        .weekdays
        .iter()
        .zip(1..)
        .map(|(n, day)| (crate::i18n::weekday(day, true), tr!("stats-bar", name = crate::i18n::weekday(day, false), count = *n), *n))
        .collect();
    let tile = |number: usize, label: &str| {
        html! {
            div class="stat-tile" { p class="stat-number" { (number) } p class="stat-label" { (label) } }
        }
    };
    let ranked = |rows: &[(String, String, usize)]| {
        let top = rows.iter().map(|(_, _, n)| *n).max().unwrap_or(1).max(1);
        html! {
            ol class="ranked" {
                @for (name, href, n) in rows {
                    li {
                        @if href.is_empty() { span class="ranked-name" { (name) } } @else { a class="ranked-name hover:text-highlight" href=(href) { (name) } }
                        span class="ranked-bar" { span class={ "pw-" (n * 100 / top) } {} }
                        span class="ranked-count" { (n) }
                    }
                }
            }
        }
    };
    let titles: Vec<(String, String, usize)> = stats.titles.iter().map(|(id, name, n)| (name.clone(), format!("/m/{id}"), *n)).collect();
    let sources: Vec<(String, String, usize)> = stats.sources.iter().map(|(name, n)| (name.clone(), String::new(), *n)).collect();
    let tags: Vec<(String, String, usize)> = stats
        .tags
        .iter()
        .map(|(name, n)| (name.clone(), crate::library::View::default().with(|v| v.tag = crate::tags::key(name)), *n))
        .collect();
    layout(
        &tr!("stats-title"),
        Place::Stats,
        frame,
        &Default::default(),
        &[],
        html! {
            main class="max-w-4xl px-3 pb-12 pt-4 sm:px-6 md:pt-6" {
                h1 class="text-2xl font-bold tracking-tight" { (tr!("stats-title")) }
                div class="stat-tiles mt-4" {
                    (tile(stats.this_week, &tr!("stats-this-week", count = stats.this_week)))
                    (tile(stats.this_month, &tr!("stats-this-month", count = stats.this_month)))
                    (tile(stats.total, &tr!("stats-total", count = stats.total)))
                    (tile(stats.finished, &tr!("stats-finished", count = stats.finished)))
                }
                @if stats.streak > 1 { p class="mt-3 text-sm text-muted" { (tr!("stats-streak", count = stats.streak)) } }

                section class="mt-8" aria-labelledby="chart-title" {
                    div class="flex flex-wrap items-center gap-3" {
                        h2 id="chart-title" class="flex-[1_1_14rem] font-bold" { (title) }
                        nav class="choices text-sm" aria-label=(tr!("stats-group-by")) {
                            @for (key, label, value) in [("day", tr!("stats-by-day"), By::Day), ("week", tr!("stats-by-week"), By::Week), ("month", tr!("stats-by-month"), By::Month)] {
                                a href={ "/stats?by=" (key) } aria-current=[(by == value).then_some("true")] data-replace class="stat-choice" { (label) }
                            }
                        }
                    }
                    (bar_chart(&bars, &match by { By::Day => tr!("stats-column-day"), By::Week => tr!("stats-column-week"), By::Month => tr!("stats-column-month") }, |i| i == 0 || i + 1 == bars.len() || i == bars.len() / 2, "h-44"))
                }

                // When reading happens: from the time each chapter was last read.
                div class="mt-10 grid gap-10 md:grid-cols-2" {
                    section aria-labelledby="hours-title" {
                        h2 id="hours-title" class="font-bold" { (tr!("stats-by-hour")) }
                        (bar_chart(&hours, &tr!("stats-column-hour"), |i| i % 6 == 0 || i == 23, "h-32"))
                    }
                    section aria-labelledby="weekdays-title" {
                        h2 id="weekdays-title" class="font-bold" { (tr!("stats-by-weekday")) }
                        (bar_chart(&weekdays, &tr!("stats-column-day"), |_| true, "h-32"))
                    }
                }

                div class="mt-10 grid gap-10 md:grid-cols-3" {
                    section aria-labelledby="titles-title" {
                        h2 id="titles-title" class="font-bold" { (tr!("stats-top-titles")) }
                        @if titles.is_empty() { p class="mt-2 text-sm text-muted" { (tr!("stats-nothing-yet")) } } @else { (ranked(&titles)) }
                    }
                    section aria-labelledby="sources-title" {
                        h2 id="sources-title" class="font-bold" { (tr!("stats-top-sources")) }
                        @if sources.is_empty() { p class="mt-2 text-sm text-muted" { (tr!("stats-nothing-yet")) } } @else { (ranked(&sources)) }
                    }
                    section aria-labelledby="tags-title" {
                        h2 id="tags-title" class="font-bold" { (tr!("stats-top-tags")) }
                        @if tags.is_empty() { p class="mt-2 text-sm text-muted" { (tr!("stats-nothing-yet")) } } @else { (ranked(&tags)) }
                    }
                }
                p class="mt-10 max-w-prose text-xs text-muted" {
                    (tr!("stats-only-last-reading"))
                }
            }
        },
    )
}
