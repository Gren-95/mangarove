//! Reading statistics, for fun. Suwayomi keeps only the last time each chapter was read, so a
//! chapter read again counts on the later day and earlier readings are not known.
use jiff::ToSpan;
use jiff::civil::Date;
use std::collections::HashMap;

pub const DAYS: i64 = 30;
pub const WEEKS: i64 = 26;
pub const MONTHS: i64 = 12;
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

/// A chapter read: its title, the day and the hour (0 to 23), local time.
pub type Read = (i64, Date, u8);

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Stats {
    /// Chapters read on each of the last `DAYS` days, oldest first.
    pub days: Vec<(Date, usize)>,
    /// Each of the last `WEEKS` weeks, by their Monday.
    pub weeks: Vec<(Date, usize)>,
    /// Each of the last `MONTHS` months, by their first day.
    pub months: Vec<(Date, usize)>,
    pub this_week: usize,
    pub this_month: usize,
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

/// `read` are (title, day) for every chapter read. Titles not in `titles` count in the totals
/// and the charts, but not in the lists.
pub fn work_out(read: &[Read], titles: &[Title], today: Date) -> Stats {
    let mut per_day: HashMap<Date, usize> = HashMap::new();
    let mut per_title: HashMap<i64, usize> = HashMap::new();
    let (mut hours, mut weekdays) = ([0usize; 24], [0usize; 7]);
    for (title, day, hour) in read {
        *per_day.entry(*day).or_default() += 1;
        *per_title.entry(*title).or_default() += 1;
        hours[usize::from(*hour).min(23)] += 1;
        weekdays[day.weekday().to_monday_zero_offset() as usize] += 1;
    }
    let count_from = |from: Date, to: Date| per_day.iter().filter(|(d, _)| **d >= from && **d <= to).map(|(_, n)| n).sum::<usize>();
    let days =
        (0..DAYS).rev().filter_map(|i| today.checked_sub(i.days()).ok()).map(|d| (d, per_day.get(&d).copied().unwrap_or(0))).collect();
    let this_monday = monday(today);
    let weeks = (0..WEEKS)
        .rev()
        .filter_map(|i| this_monday.checked_sub((i * 7).days()).ok())
        .map(|m| (m, count_from(m, m.checked_add(6.days()).unwrap_or(m))))
        .collect();
    let this_month = first_of_month(today);
    let months =
        (0..MONTHS).rev().filter_map(|i| this_month.checked_sub(i.months()).ok()).map(|m| (m, count_from(m, m.last_of_month()))).collect();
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
        this_month: count_from(this_month, today),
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
            (1, today, 22),
            (1, today, 23),
            (2, date(2026, 12, 17), 8),
            (1, date(2026, 12, 16), 22),
            (2, date(2026, 12, 14), 12),
            (3, date(2026, 11, 30), 0),
            (3, date(2025, 12, 1), 22),
        ];
        let titles = [title(1, "A", true, 0), title(2, "B", true, 3), title(3, "A", false, 0)];
        let stats = work_out(&read, &titles, today);
        assert_eq!(stats.days.len(), 30);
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
        assert_eq!(work_out(&[(1, date(2026, 12, 17), 9), (1, date(2026, 12, 16), 9)], &[], today).streak, 2);
        let empty = work_out(&[], &[], today);
        assert_eq!((empty.total, empty.streak, empty.titles.len()), (0, 0, 0));
        assert!(empty.days.iter().all(|(_, n)| *n == 0));
    }
}
