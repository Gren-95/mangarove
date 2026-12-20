//! When the next chapter of each title is likely to come. Sources publish no release dates, so
//! this is an estimate from earlier releases, and it says so.
use jiff::civil::{Date, Weekday};
use jiff::ToSpan;

/// Releases looked at, the most recent ones.
const RECENT: usize = 9;
/// At least this many gaps between releases.
const FEWEST_GAPS: usize = 3;
/// Gaps that vary more than this share of the usual one give no estimate.
const MOST_SPREAD: f64 = 0.4;
/// A title that missed this many usual gaps has stopped.
const MISSED_GAPS: i64 = 3;
/// Of the recent releases, at least this share on one weekday makes it "every Friday".
const SAME_WEEKDAY: f64 = 0.7;
/// Statuses that get no estimate.
const NO_MORE: [&str; 4] = ["COMPLETED", "PUBLISHING_FINISHED", "CANCELLED", "ON_HIATUS"];
/// How far the calendar looks back and ahead, in days.
pub const DAYS_BACK: i64 = 28;
pub const DAYS_AHEAD: i64 = 56;

#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    pub next: Date,
    /// The usual gap, in days.
    pub gap: i64,
    /// On one weekday, or with gaps that hardly vary.
    pub weekday: Option<Weekday>,
    pub is_certain: bool,
    /// The expected day has passed.
    pub is_late: bool,
}

impl Estimate {
    /// How it repeats, without the day: "every Friday", "every 2 weeks", "every 6 days"; or how
    /// rough it is.
    pub fn rhythm(&self) -> String {
        match (self.weekday, self.is_certain) {
            (_, false) => tr!("calendar-around-then"),
            (Some(day), true) if self.gap <= 8 => every_weekday(day),
            (_, true) if self.gap % 7 == 0 => tr!("calendar-every-weeks", count = self.gap / 7),
            _ => tr!("calendar-every-days", count = self.gap),
        }
    }

    /// "every Friday", "around 20 December", or "Tuesday, every 6 days".
    pub fn label(&self, today: Date) -> String {
        match (self.weekday, self.is_certain) {
            (Some(day), true) if self.gap <= 8 => every_weekday(day),
            (_, true) => tr!("calendar-on-day-every-days", day = day_label(self.next, today), count = self.gap),
            _ => tr!("calendar-around-day", day = day_label(self.next, today)),
        }
    }
}

/// "every Friday".
fn every_weekday(day: Weekday) -> String {
    let number = i64::from(day.to_monday_one_offset());
    tr!("calendar-every-weekday", weekday = weekday_name(day), day = number)
}

pub fn weekday_name(day: Weekday) -> String {
    crate::i18n::weekday(i64::from(day.to_monday_one_offset()), false)
}

/// "today", "tomorrow", "Friday" within a week, else "20 December".
pub fn day_label(day: Date, today: Date) -> String {
    let ahead = (day - today).get_days();
    match ahead {
        0 => tr!("calendar-today"),
        1 => tr!("calendar-tomorrow"),
        2..=6 => weekday_name(day.weekday()),
        _ => day.to_zoned_datetime(jiff::tz::TimeZone::UTC).map(|day| crate::i18n::date("day-month", &day)).unwrap_or_default(),
    }
}

fn median(values: &mut [i64]) -> f64 {
    values.sort_unstable();
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) as f64 / 2.0
    } else {
        values[middle] as f64
    }
}

/// The estimate from the days chapters came out (any order, repeats allowed: chapters released on
/// one day are one release). None when there are too few releases, the gaps vary too much, the
/// title is finished or paused, or it missed several usual gaps.
pub fn estimate(days: &[Date], status: &str, today: Date) -> Option<Estimate> {
    if NO_MORE.contains(&status) {
        return None;
    }
    let mut releases: Vec<Date> = days.to_vec();
    releases.sort_unstable();
    releases.dedup();
    let recent = &releases[releases.len().saturating_sub(RECENT)..];
    let gaps: Vec<i64> = recent.windows(2).map(|pair| (pair[1] - pair[0]).get_days().into()).collect();
    if gaps.len() < FEWEST_GAPS {
        return None;
    }
    let usual = median(&mut gaps.clone());
    let mut spread: Vec<i64> = gaps.iter().map(|g| (*g as f64 - usual).abs().round() as i64).collect();
    let spread = median(&mut spread);
    if usual < 1.0 || spread / usual > MOST_SPREAD {
        return None;
    }
    let gap = usual.round() as i64;
    let last = *recent.last()?;
    if (today - last).get_days() as i64 > gap * MISSED_GAPS + 7 {
        return None;
    }
    // One weekday for most releases: then the next one falls on it.
    let mut counts = [0usize; 7];
    for day in recent {
        counts[day.weekday().to_monday_zero_offset() as usize] += 1;
    }
    let (best, count) = counts.iter().enumerate().max_by_key(|(_, c)| **c).map(|(i, c)| (i, *c)).unwrap_or((0, 0));
    let weekday = (count as f64 >= SAME_WEEKDAY * recent.len() as f64)
        .then(|| Weekday::from_monday_zero_offset(best as i8).unwrap_or(Weekday::Monday));
    let mut next = last.checked_add(gap.days()).ok()?;
    if let Some(day) = weekday.filter(|_| gap % 7 == 0) {
        // On the usual weekday, the closest to the usual gap.
        while next.weekday() != day {
            next = next.checked_add(1.day()).ok()?;
        }
    }
    let is_certain = weekday.is_some() || spread == 0.0;
    Some(Estimate { next, gap, weekday, is_certain, is_late: next < today })
}

/* ---- the whole library ---- */

/// A chapter with its dates, as Suwayomi gives them for the calendar.
#[derive(serde::Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Dated {
    pub id: i64,
    pub manga_id: i64,
    pub name: String,
    pub chapter_number: f64,
    /// Milliseconds; "0" when the source gives none.
    #[serde(default)]
    pub upload_date: String,
    /// Seconds.
    #[serde(default)]
    pub fetched_at: String,
}

/// A chapter that came out, on its day.
#[derive(Clone, Debug)]
pub struct Released {
    pub day: Date,
    pub manga: i64,
    pub id: i64,
    pub name: String,
    pub number: f64,
}

/// Estimates for every title, and what came out lately. Worked out in the background.
#[derive(Default, Debug)]
pub struct Plan {
    pub made: i64,
    pub today: Option<Date>,
    pub estimates: std::collections::HashMap<i64, Estimate>,
    /// The highest chapter number of each title, for "chapter 43 expected".
    pub last_number: std::collections::HashMap<i64, f64>,
    pub released: Vec<Released>,
}

/// Seconds after adding a title in which its chapters arrived with it.
const ADDING: i64 = 300;

/// `titles` are (id, status, added at in seconds) of the library.
pub fn plan(chapters: &[Dated], titles: &[(i64, String, i64)], zone: &jiff::tz::TimeZone, now: i64) -> Plan {
    let day_of = |seconds: i64| jiff::Timestamp::from_second(seconds).ok().map(|t| t.to_zoned_datetime(zone.clone()).date());
    let today = day_of(now).unwrap_or(TODAY_FALLBACK);
    let first = today.checked_sub(DAYS_BACK.days()).unwrap_or(today);
    let mut by_title: std::collections::HashMap<i64, Vec<&Dated>> = std::collections::HashMap::new();
    for chapter in chapters {
        by_title.entry(chapter.manga_id).or_default().push(chapter);
    }
    let mut plan = Plan { made: now, today: Some(today), ..Plan::default() };
    for (id, status, added) in titles {
        let Some(own) = by_title.get(id) else { continue };
        let uploads: Vec<i64> = own.iter().map(|c| c.upload_date.parse::<i64>().unwrap_or(0) / 1000).collect();
        // Without real upload dates, the day each chapter was first seen, leaving out those that
        // came with the title.
        let has_uploads = uploads.iter().any(|u| *u > 0) && uploads.iter().any(|u| *u != uploads[0]);
        let dated: Vec<(i64, &Dated)> = if has_uploads {
            own.iter().zip(&uploads).filter(|(_, u)| **u > 0).map(|(c, u)| (*u, *c)).collect()
        } else {
            own.iter().filter_map(|c| c.fetched_at.parse::<i64>().ok().filter(|f| *f > added + ADDING).map(|f| (f, *c))).collect()
        };
        let days: Vec<Date> = dated.iter().filter_map(|(at, _)| day_of(*at)).collect();
        if let Some(made) = estimate(&days, status, today) {
            plan.estimates.insert(*id, made);
        }
        let top = own.iter().map(|c| c.chapter_number).fold(-1.0, f64::max);
        plan.last_number.insert(*id, top);
        for (at, chapter) in &dated {
            if let Some(day) = day_of(*at).filter(|d| *d >= first && *d <= today) {
                plan.released.push(Released {
                    day,
                    manga: *id,
                    id: chapter.id,
                    name: chapter.name.clone(),
                    number: chapter.chapter_number,
                });
            }
        }
    }
    plan.released.sort_by_key(|r| (r.day, r.manga, r.id));
    plan
}

const TODAY_FALLBACK: Date = Date::constant(2026, 1, 1);

/// The number the next chapter most likely has: one after the highest whole one.
pub fn next_number(last: f64) -> Option<f64> {
    (last >= 0.0).then(|| last.floor() + 1.0)
}

/* ---- the iCalendar feed ---- */

/// One whole day event.
pub struct Entry {
    /// Stays the same for the same chapter, expected or out, so calendars move it.
    pub uid: String,
    pub day: Date,
    pub summary: String,
    pub url: String,
}

/// Escapes text for iCalendar.
fn text(value: &str) -> String {
    value.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace(['\r', '\n'], " ")
}

/// Folds a line to at most 75 octets, as RFC 5545 asks, never inside a character.
fn fold(line: &str) -> String {
    let mut out = String::new();
    let mut width = 0;
    for c in line.chars() {
        let size = c.len_utf8();
        if width + size > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += size;
    }
    out.push_str("\r\n");
    out
}

/// The whole calendar, with `stamp` as when it was made (UTC, `20261218T100000Z`).
pub fn ics(name: &str, entries: &[Entry], host: &str, stamp: &str) -> String {
    let mut out = String::new();
    for line in ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//Mangarove//Calendar//EN", "CALSCALE:GREGORIAN", "METHOD:PUBLISH"] {
        out.push_str(&fold(line));
    }
    out.push_str(&fold(&format!("X-WR-CALNAME:{}", text(name))));
    for entry in entries {
        let end = entry.day.checked_add(1.day()).unwrap_or(entry.day);
        for line in [
            "BEGIN:VEVENT".to_string(),
            format!("UID:{}@{}", entry.uid, text(host)),
            format!("DTSTAMP:{stamp}"),
            format!("DTSTART;VALUE=DATE:{}", entry.day.strftime("%Y%m%d")),
            format!("DTEND;VALUE=DATE:{}", end.strftime("%Y%m%d")),
            format!("SUMMARY:{}", text(&entry.summary)),
            format!("URL:{}", entry.url),
            format!("DESCRIPTION:{}", text(&entry.url)),
            "TRANSP:TRANSPARENT".into(),
            "END:VEVENT".into(),
        ] {
            out.push_str(&fold(&line));
        }
    }
    out.push_str(&fold("END:VCALENDAR"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    /// Releases every `gap` days, ending on `last`.
    fn every(gap: i64, count: i64, last: Date) -> Vec<Date> {
        (0..count).map(|i| last.checked_sub((gap * i).days()).unwrap()).collect()
    }

    const TODAY: Date = date(2026, 12, 18); // a Friday

    #[test]
    fn weekly_titles_fall_on_their_weekday() {
        let days = every(7, 8, date(2026, 12, 11));
        let made = estimate(&days, "ONGOING", TODAY).unwrap();
        assert_eq!(
            (made.next, made.gap, made.weekday, made.is_certain, made.is_late),
            (date(2026, 12, 18), 7, Some(Weekday::Friday), true, false)
        );
        assert_eq!(made.label(TODAY), "every Friday");
        assert_eq!(made.rhythm(), "every Friday");
    }

    #[test]
    fn every_two_weeks_and_monthly() {
        let made = estimate(&every(14, 6, date(2026, 12, 10)), "ONGOING", TODAY).unwrap();
        assert_eq!((made.next, made.gap, made.rhythm().as_str()), (date(2026, 12, 24), 14, "every 2 weeks"));
        let monthly = [date(2026, 8, 3), date(2026, 9, 2), date(2026, 10, 3), date(2026, 11, 2), date(2026, 12, 2)];
        let made = estimate(&monthly, "ONGOING", TODAY).unwrap();
        assert!((30..=31).contains(&made.gap) && made.next.month() == 1, "{made:?}");
    }

    #[test]
    fn several_chapters_on_one_day_are_one_release() {
        let mut days = every(7, 6, date(2026, 12, 11));
        days.extend([date(2026, 12, 11), date(2026, 12, 11), date(2026, 12, 4)]);
        assert_eq!(estimate(&days, "ONGOING", TODAY).unwrap().gap, 7);
    }

    #[test]
    fn irregular_finished_and_too_few_give_none() {
        let irregular =
            [date(2026, 10, 1), date(2026, 10, 3), date(2026, 10, 20), date(2026, 10, 22), date(2026, 11, 30), date(2026, 12, 15)];
        assert_eq!(estimate(&irregular, "ONGOING", TODAY), None);
        assert_eq!(estimate(&every(7, 8, date(2026, 12, 11)), "COMPLETED", TODAY), None);
        assert_eq!(estimate(&every(7, 8, date(2026, 12, 11)), "ON_HIATUS", TODAY), None);
        assert_eq!(estimate(&every(7, 3, date(2026, 12, 11)), "ONGOING", TODAY), None);
        assert_eq!(estimate(&[], "ONGOING", TODAY), None);
    }

    #[test]
    fn late_titles_are_marked_and_stopped_ones_dropped() {
        let late = estimate(&every(7, 8, date(2026, 12, 4)), "ONGOING", TODAY).unwrap();
        assert!(late.is_late && late.next == date(2026, 12, 11));
        assert_eq!(estimate(&every(7, 8, date(2026, 11, 1)), "ONGOING", TODAY), None);
    }

    #[test]
    fn rough_estimates_say_around() {
        let days = [date(2026, 11, 2), date(2026, 11, 10), date(2026, 11, 17), date(2026, 11, 23), date(2026, 12, 2), date(2026, 12, 9)];
        let made = estimate(&days, "ONGOING", TODAY).unwrap();
        assert!(!made.is_certain && made.label(TODAY).starts_with("around ") && made.rhythm() == "around then", "{made:?}");
    }

    fn dated(id: i64, manga: i64, number: f64, upload: i64, fetched: i64) -> Dated {
        Dated {
            id,
            manga_id: manga,
            name: format!("Chapter {number}"),
            chapter_number: number,
            upload_date: (upload * 1000).to_string(),
            fetched_at: fetched.to_string(),
        }
    }

    #[test]
    fn missing_upload_dates_use_the_day_chapters_were_first_seen() {
        let zone = jiff::tz::TimeZone::UTC;
        let now = jiff::civil::date(2026, 12, 18).at(12, 0, 0, 0).to_zoned_datetime(zone.clone()).unwrap().timestamp().as_second();
        let week = 7 * 86400;
        // Title 1 has real dates; title 2 has none, and its first chapters came when it was added.
        let mut chapters: Vec<Dated> = (0..8).map(|i| dated(i, 1, i as f64, now - (8 - i) * week, now)).collect();
        chapters.extend((0..5).map(|i| dated(100 + i, 2, i as f64, 0, now - 40 * week)));
        chapters.extend((0..6).map(|i| dated(200 + i, 2, (5 + i) as f64, 0, now - (6 - i) * week)));
        let titles = [(1, "ONGOING".to_string(), now - 60 * week), (2, "ONGOING".to_string(), now - 40 * week)];
        let made = plan(&chapters, &titles, &zone, now);
        assert_eq!(made.estimates[&1].gap, 7);
        assert_eq!(made.estimates[&2].gap, 7, "the chapters that came with the title are left out");
        assert_eq!(made.last_number[&2], 10.0);
        assert!(made.released.iter().all(|r| r.day >= jiff::civil::date(2026, 11, 20)));
        assert_eq!(next_number(10.5), Some(11.0));
        assert_eq!(next_number(-1.0), None);
    }

    #[test]
    fn the_calendar_follows_the_rules_of_icalendar() {
        let long = "A very long title, with commas; semicolons and \\ backslashes, that goes on and on: 東京";
        let entries = [Entry {
            uid: "m1-ch43".into(),
            day: date(2026, 12, 25),
            summary: format!("{long}, chapter 43 expected"),
            url: "https://x/m/1".into(),
        }];
        let file = ics("Mangarove", &entries, "x", "20261218T100000Z");
        assert!(file.starts_with("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n") && file.ends_with("END:VCALENDAR\r\n"));
        assert!(file.split("\r\n").all(|line| line.len() <= 75), "{file}");
        assert!(!file.replace("\r\n", "").contains('\n'));
        assert!(file.contains("DTSTART;VALUE=DATE:20261225\r\nDTEND;VALUE=DATE:20261226") && file.contains("UID:m1-ch43@x"));
        let unfolded = file.replace("\r\n ", "");
        assert!(unfolded.contains("with commas\\; semicolons and \\\\ backslashes"), "{unfolded}");
        assert!(!file.contains("VALARM"));
    }
}
