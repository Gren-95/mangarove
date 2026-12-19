//! The feed of new chapters, grouped by day and title.
use crate::suwayomi::Update;
use jiff::{civil::Date, tz::TimeZone, Timestamp};

pub struct Day {
    pub label: String,
    pub groups: Vec<Vec<Update>>,
}

/// `updates` must be newest first. Chapters of one title on one day form one group.
pub fn by_day(updates: Vec<Update>, zone: &TimeZone, today: Date) -> Vec<Day> {
    let mut days: Vec<(Date, Day)> = Vec::new();
    for update in updates {
        let seconds = update.fetched_at.parse().unwrap_or(0);
        let date = Timestamp::from_second(seconds).unwrap_or_default().to_zoned_datetime(zone.clone()).date();
        if days.last().is_none_or(|(last, _)| *last != date) {
            days.push((date, Day { label: label(date, today), groups: Vec::new() }));
        }
        let groups = &mut days.last_mut().expect("just added").1.groups;
        match groups.iter_mut().find(|g| g[0].manga.id == update.manga.id) {
            Some(group) => group.push(update),
            None => groups.push(vec![update]),
        }
    }
    days.into_iter().map(|(_, day)| day).collect()
}

/// One group per title, in the order the titles first appear.
pub fn by_title(chapters: Vec<Update>) -> Vec<Day> {
    let mut groups: Vec<Vec<Update>> = Vec::new();
    for chapter in chapters {
        match groups.iter_mut().find(|g| g[0].manga.id == chapter.manga.id) {
            Some(group) => group.push(chapter),
            None => groups.push(vec![chapter]),
        }
    }
    if groups.is_empty() { Vec::new() } else { vec![Day { label: String::new(), groups }] }
}

fn label(date: Date, today: Date) -> String {
    let on = |form: &str| date.to_zoned_datetime(TimeZone::UTC).map(|day| crate::i18n::date(form, &day)).unwrap_or_default();
    if date == today {
        tr!("lists-today")
    } else if today.yesterday().is_ok_and(|y| y == date) {
        tr!("lists-yesterday")
    } else if date.year() == today.year() {
        on("weekday-day-month")
    } else {
        on("day-month-year")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::UpdateManga;
    use jiff::civil::date;

    fn update(manga: i64, time: &str) -> Update {
        let at: Timestamp = time.parse().unwrap();
        Update {
            id: 0,
            name: String::new(),
            fetched_at: at.as_second().to_string(),
            is_read: false,
            last_page_read: 0,
            manga: UpdateManga { id: manga, title: String::new(), in_library_at: "0".into() },
            chapter_number: 1.0,
            scanlator: None,
        }
    }

    #[test]
    fn groups_by_local_day_and_title() {
        let zone = TimeZone::get("Europe/Helsinki").unwrap();
        // 22:30 UTC on the 15th is already the 16th in Helsinki.
        let feed = vec![
            update(1, "2026-12-16T10:00:00Z"),
            update(2, "2026-12-16T09:00:00Z"),
            update(1, "2026-12-15T22:30:00Z"),
            update(1, "2026-12-15T12:00:00Z"),
            update(3, "2026-12-01T12:00:00Z"),
        ];
        let days = by_day(feed, &zone, date(2026, 12, 16));
        let shape: Vec<_> = days.iter().map(|d| (d.label.as_str(), d.groups.iter().map(Vec::len).collect::<Vec<_>>())).collect();
        assert_eq!(shape, [("Today", vec![2, 1]), ("Yesterday", vec![1]), ("Tuesday, 1 December", vec![1])]);
    }
}
