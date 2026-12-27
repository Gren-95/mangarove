//! Reading statistics, for fun. Suwayomi keeps only the last time each chapter was read, so a
//! chapter read again counts on the later day and earlier readings are not known. Chapters marked read
//! many at once say nothing about when they were read, so they only count in the totals.
use jiff::ToSpan;
use jiff::civil::Date;
use std::collections::{HashMap, HashSet};

pub const DAYS: i64 = 14;
pub const WEEKS: i64 = 12;
pub const MONTHS: i64 = 12;
/// Weeks and months from before anything was read are left out, down to this many.
const FEWEST: usize = 6;
/// This many chapters of one title read within the same second were marked, not read.
const MARKED_TOGETHER: usize = 5;
const TOP: usize = 10;
const TOP_SOURCES: usize = 5;
const TOP_TAGS: usize = 8;

/// A title of the library, as the statistics need it.
pub struct Title {
    pub id: i64,
    pub name: String,
    pub source: String,
    pub is_complete: bool,
    pub unread: i64,
    pub tags: Vec<String>,
}

/// A chapter read: its title, and the day and the hour (0 to 23), local time; no time when it was
/// marked read together with others.
pub type Read = (i64, Option<(Date, u8)>);

/// The titles and moments (in seconds) at which many chapters were marked read at once.
pub fn marked_together(read: &[(i64, i64)]) -> HashSet<(i64, i64)> {
    let mut counts: HashMap<(i64, i64), usize> = HashMap::new();
    for moment in read {
        *counts.entry(*moment).or_default() += 1;
    }
    counts.into_iter().filter(|(_, n)| *n >= MARKED_TOGETHER).map(|(moment, _)| moment).collect()
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Stats {
    /// Chapters read on each of the last `DAYS` days, oldest first.
    pub days: Vec<(Date, usize)>,
    /// Each of the last `WEEKS` weeks, by their Monday.
    pub weeks: Vec<(Date, usize)>,
    /// Each of the last `MONTHS` months, by their first day.
    pub months: Vec<(Date, usize)>,
    pub this_week: usize,
    pub last_week: usize,
    pub this_month: usize,
    pub last_month: usize,
    pub total: usize,
    /// Complete titles with every chapter read.
    pub finished: usize,
    /// Days in a row up to today (or yesterday) with something read.
    pub streak: usize,
    pub titles: Vec<(i64, String, usize)>,
    pub sources: Vec<(String, usize)>,
    /// Chapters read in each hour of the day, 0 to 23.
    pub hours: [usize; 24],
    /// Chapters read on each day of the week, Monday first.
    pub weekdays: [usize; 7],
    pub tags: Vec<(String, usize)>,
}

fn monday(day: Date) -> Date {
    day.checked_sub(i64::from(day.weekday().to_monday_zero_offset()).days()).unwrap_or(day)
}

fn first_of_month(day: Date) -> Date {
    day.first_of_month()
}

/// `read` has every chapter read. Titles not in `titles` count in the totals
/// and the charts, but not in the lists.
pub fn work_out(read: &[Read], titles: &[Title], today: Date) -> Stats {
    let mut per_day: HashMap<Date, usize> = HashMap::new();
    let mut per_title: HashMap<i64, usize> = HashMap::new();
    let (mut hours, mut weekdays) = ([0usize; 24], [0usize; 7]);
    for (title, when) in read {
        *per_title.entry(*title).or_default() += 1;
        let Some((day, hour)) = when else { continue };
        *per_day.entry(*day).or_default() += 1;
        hours[usize::from(*hour).min(23)] += 1;
        weekdays[day.weekday().to_monday_zero_offset() as usize] += 1;
    }
    let count_from = |from: Date, to: Date| per_day.iter().filter(|(d, _)| **d >= from && **d <= to).map(|(_, n)| n).sum::<usize>();
    let days =
        (0..DAYS).rev().filter_map(|i| today.checked_sub(i.days()).ok()).map(|d| (d, per_day.get(&d).copied().unwrap_or(0))).collect();
    let this_monday = monday(today);
    let weeks: Vec<(Date, usize)> = (0..WEEKS)
        .rev()
        .filter_map(|i| this_monday.checked_sub((i * 7).days()).ok())
        .map(|m| (m, count_from(m, m.checked_add(6.days()).unwrap_or(m))))
        .collect();
    let this_month = first_of_month(today);
    let months: Vec<(Date, usize)> =
        (0..MONTHS).rev().filter_map(|i| this_month.checked_sub(i.months()).ok()).map(|m| (m, count_from(m, m.last_of_month()))).collect();
    // The first week or month with something read; everything, when that is longer ago.
    let since_first = |bars: Vec<(Date, usize)>, start: fn(Date) -> Date| {
        let first = per_day.keys().min().map(|day| start(*day));
        let before = bars.iter().take_while(|(from, _)| first.is_some_and(|first| *from < first)).count();
        let skip = before.min(bars.len().saturating_sub(FEWEST));
        bars.into_iter().skip(skip).collect::<Vec<_>>()
    };
    let (weeks, months) = (since_first(weeks, monday), since_first(months, first_of_month));
    let before = |from: Date, start: fn(Date) -> Date| from.yesterday().map(|end| count_from(start(end), end)).unwrap_or(0);
    let mut streak = 0;
    let mut day = if per_day.contains_key(&today) { today } else { today.yesterday().unwrap_or(today) };
    while per_day.contains_key(&day) {
        streak += 1;
        day = match day.yesterday() {
            Ok(before) => before,
            Err(_) => break,
        };
    }
    let names: HashMap<i64, &Title> = titles.iter().map(|t| (t.id, t)).collect();
    let mut top: Vec<(i64, String, usize)> =
        per_title.iter().filter_map(|(id, n)| names.get(id).map(|t| (*id, t.name.clone(), *n))).collect();
    top.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    let mut by_source: HashMap<&str, usize> = HashMap::new();
    for (id, n) in &per_title {
        if let Some(title) = names.get(id).filter(|t| !t.source.is_empty()) {
            *by_source.entry(&title.source).or_default() += n;
        }
    }
    let mut sources: Vec<(String, usize)> = by_source.into_iter().map(|(s, n)| (s.to_string(), n)).collect();
    sources.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    // A chapter counts for every tag of its title.
    let mut by_tag: HashMap<&str, usize> = HashMap::new();
    for (id, n) in &per_title {
        for tag in names.get(id).map(|t| t.tags.as_slice()).unwrap_or_default() {
            *by_tag.entry(tag).or_default() += n;
        }
    }
    let mut tags: Vec<(String, usize)> = by_tag.into_iter().map(|(t, n)| (t.to_string(), n)).collect();
    tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Stats {
        days,
        weeks,
        months,
        this_week: count_from(this_monday, today),
        last_week: before(this_monday, monday),
        this_month: count_from(this_month, today),
        last_month: before(this_month, first_of_month),
        total: read.len(),
        finished: titles.iter().filter(|t| t.is_complete && t.unread == 0 && per_title.contains_key(&t.id)).count(),
        streak,
        titles: top.into_iter().take(TOP).collect(),
        sources: sources.into_iter().take(TOP_SOURCES).collect(),
        hours,
        weekdays,
        tags: tags.into_iter().take(TOP_TAGS).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn title(id: i64, source: &str, is_complete: bool, unread: i64) -> Title {
        Title {
            id,
            name: format!("Title {id}"),
            source: source.into(),
            is_complete,
            unread,
            tags: vec!["Drama".into(), format!("Tag {id}")],
        }
    }

    #[test]
    fn counts_days_weeks_months_and_the_streak() {
        let today = date(2026, 12, 18); // a Friday
        let read = [
            (1, Some((today, 22))),
            (1, Some((today, 23))),
            (2, Some((date(2026, 12, 17), 8))),
            (1, Some((date(2026, 12, 16), 22))),
            (2, Some((date(2026, 12, 14), 12))),
            (3, Some((date(2026, 11, 30), 0))),
            (3, Some((date(2025, 12, 1), 22))),
        ];
        let titles = [title(1, "A", true, 0), title(2, "B", true, 3), title(3, "A", false, 0)];
        let stats = work_out(&read, &titles, today);
        assert_eq!(stats.days.len(), 14);
        assert_eq!((stats.weeks.len(), stats.months.len()), (12, 12));
        assert_eq!((stats.last_week, stats.last_month), (0, 1));
        assert_eq!(stats.days.last(), Some(&(today, 2)));
        assert_eq!((stats.this_week, stats.this_month, stats.total), (5, 5, 7));
        assert_eq!(stats.weeks.last(), Some(&(date(2026, 12, 14), 5)));
        assert_eq!(stats.months.last(), Some(&(date(2026, 12, 1), 5)));
        assert_eq!(stats.months[stats.months.len() - 2], (date(2026, 11, 1), 1));
        // Today, yesterday and the day before; the 15th is missing.
        assert_eq!(stats.streak, 3);
        // Only the complete title with nothing left counts as finished.
        assert_eq!(stats.finished, 1);
        assert_eq!(stats.titles[0], (1, "Title 1".to_string(), 3));
        assert_eq!(stats.sources, [("A".to_string(), 5), ("B".to_string(), 2)]);
        assert_eq!((stats.hours[22], stats.hours[23], stats.hours[0], stats.hours.iter().sum::<usize>()), (3, 1, 1, 7));
        // Friday the 18th twice, Monday the 14th, the 30th and 1 Dec 2025 (both Mondays).
        assert_eq!((stats.weekdays[4], stats.weekdays[0]), (2, 3));
        assert_eq!(stats.tags[0], ("Drama".to_string(), 7));
    }

    #[test]
    fn a_streak_can_end_yesterday_and_nothing_read_is_zero() {
        let today = date(2026, 12, 18);
        assert_eq!(work_out(&[(1, Some((date(2026, 12, 17), 9))), (1, Some((date(2026, 12, 16), 9)))], &[], today).streak, 2);
        let empty = work_out(&[], &[], today);
        assert_eq!((empty.total, empty.streak, empty.titles.len()), (0, 0, 0));
        assert!(empty.days.iter().all(|(_, n)| *n == 0));
    }

    #[test]
    fn chapters_marked_together_count_in_the_totals_only() {
        let marked: Vec<(i64, i64)> = [vec![(1, 100); 5], vec![(2, 100); 4], vec![(1, 101)]].concat();
        assert_eq!(marked_together(&marked), HashSet::from([(1, 100)]));
        let today = date(2026, 12, 18);
        let stats = work_out(&[(1, None), (1, None), (1, Some((today, 9)))], &[title(1, "A", true, 0)], today);
        assert_eq!((stats.total, stats.titles[0].2, stats.this_week, stats.hours.iter().sum::<usize>()), (3, 3, 1, 1));
    }

    #[test]
    fn weeks_and_months_before_the_first_reading_are_left_out() {
        let today = date(2026, 12, 18);
        let since = |day| work_out(&[(1, Some((day, 9)))], &[], today);
        let stats = since(date(2026, 5, 20));
        assert_eq!((stats.months.len(), stats.months[0]), (8, (date(2026, 5, 1), 1)));
        // Never fewer than six, so a new reader still sees a chart.
        assert_eq!((since(today).months.len(), since(today).weeks.len()), (6, 6));
    }
}
