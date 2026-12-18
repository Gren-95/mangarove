//! Titles in the library that are probably the same, usually from two sources: progress is then
//! split, and both are checked for new chapters.
use crate::search::key;
use std::collections::{HashMap, HashSet};

/// Groups that were marked "not the same", in Suwayomi so every device shares them.
pub const DISMISSED_META: &str = "mangarove_not_duplicates";

pub struct Item<'a> {
    pub id: i64,
    pub title: &'a str,
    pub author: Option<&'a str>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Group {
    /// In the order of the library.
    pub ids: Vec<i64>,
    /// Every title has the same name; otherwise they only look alike.
    pub is_sure: bool,
}

impl Group {
    /// Names the group when it is dismissed. A title joining later makes it a new group.
    pub fn mark(&self) -> String {
        mark(&self.ids)
    }
}

pub fn mark(ids: &[i64]) -> String {
    let mut sorted = ids.to_vec();
    sorted.sort_unstable();
    sorted.iter().map(i64::to_string).collect::<Vec<_>>().join("-")
}

/// Words at the end that say how a title is published rather than what it is.
const EXTRAS: &[&str] = &["official", "colored", "coloured", "color", "colour", "full", "remastered", "uncensored", "digital", "manhwa", "manhua", "webtoon"];

/// The name without anything in brackets and words such as "Official" at the end, then also
/// without a subtitle: (base, core). None when too little is left to tell titles apart.
fn names(title: &str) -> Option<(String, String)> {
    let mut plain = String::new();
    let mut depth = 0;
    for c in title.chars() {
        match c {
            '(' | '[' | '{' | '【' | '「' => depth += 1,
            ')' | ']' | '}' | '】' | '」' => depth = (depth - 1).max(0),
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    // A subtitle after a colon or a dash, unless that would leave almost nothing ("Re:Zero").
    let cut = [":", " - ", " – ", " — ", " | "].iter().filter_map(|sep| plain.find(sep)).min();
    let head = cut.map(|at| &plain[..at]).filter(|head| key(head).chars().count() >= 4).unwrap_or(&plain);
    let trim = |text: &str| {
        let mut words: Vec<String> = key(text).split(' ').map(String::from).collect();
        while words.len() > 1 && words.last().is_some_and(|w| EXTRAS.contains(&w.as_str())) {
            words.pop();
        }
        words.join(" ")
    };
    let (base, core) = (trim(&plain), trim(head));
    let is_unspaced = core.chars().any(|c| c >= '\u{2E80}');
    (core.chars().count() >= if is_unspaced { 2 } else { 4 }).then_some((base, core))
}

/// Two titles with the same core are alike when they differ only in brackets and such words, or
/// one of them has no subtitle. Two different subtitles are two parts of a series.
fn alike(a: &(String, String), b: &(String, String)) -> bool {
    a.1 == b.1 && (a.0 == b.0 || a.0 == a.1 || b.0 == b.1)
}

/// Words in names of authors that many share.
const COMMON: &[&str] = &["comics", "comic", "studio", "studios", "team", "scans", "the", "and", "art", "works"];

/// Authors tell apart different works with the same name. Unknown authors, or names written in
/// different scripts, say nothing.
fn may_be_same_work(a: Option<&str>, b: Option<&str>) -> bool {
    let (Some(a), Some(b)) = (a.map(key).filter(|a| !a.is_empty()), b.map(key).filter(|b| !b.is_empty())) else { return true };
    let is_latin = |text: &str| text.chars().all(|c| c.is_ascii());
    if is_latin(&a) != is_latin(&b) {
        return true;
    }
    let telling = |w: &&str| w.chars().count() > 1 && !COMMON.contains(w);
    let words: HashSet<&str> = a.split(' ').filter(telling).collect();
    b.split(' ').filter(telling).any(|w| words.contains(w))
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// Titles that are probably the same, grouped; groups in `dismissed` are left out. Linear in the
/// size of the library, apart from titles that share a name.
pub fn groups(items: &[Item], dismissed: &HashSet<String>) -> Vec<Group> {
    let keys: Vec<String> = items.iter().map(|i| key(i.title)).collect();
    let mut parent: Vec<usize> = (0..items.len()).collect();
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut by_core: HashMap<String, Vec<usize>> = HashMap::new();
    let near: Vec<Option<(String, String)>> = items.iter().map(|i| names(i.title)).collect();
    for (i, names) in near.iter().enumerate() {
        if !keys[i].is_empty() {
            by_name.entry(&keys[i]).or_default().push(i);
        }
        if let Some((_, core)) = names {
            by_core.entry(core.clone()).or_default().push(i);
        }
    }
    let by_name = by_name.into_values().map(|b| (b, true));
    let by_core = by_core.into_values().map(|b| (b, false));
    for (bucket, is_same_name) in by_name.chain(by_core).filter(|(b, _)| b.len() > 1) {
        for (n, &a) in bucket.iter().enumerate() {
            for &b in &bucket[n + 1..] {
                let is_alike = is_same_name || matches!((&near[a], &near[b]), (Some(x), Some(y)) if alike(x, y));
                if is_alike && may_be_same_work(items[a].author, items[b].author) {
                    let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                    parent[ra.max(rb)] = ra.min(rb);
                }
            }
        }
    }
    let mut together: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..items.len() {
        let r = root(&mut parent, i);
        together.entry(r).or_default().push(i);
    }
    let mut found: Vec<Group> = together
        .into_values()
        .filter(|members| members.len() > 1)
        .map(|members| Group {
            is_sure: members.iter().all(|&i| keys[i] == keys[members[0]]),
            ids: members.iter().map(|&i| items[i].id).collect(),
        })
        .filter(|group| !dismissed.contains(&group.mark()))
        .collect();
    let first_index: HashMap<i64, usize> = items.iter().enumerate().map(|(i, item)| (item.id, i)).collect();
    found.sort_by_key(|g| (!g.is_sure, first_index[&g.ids[0]]));
    found
}

/// Titles of the library that are probably `title`, for a title about to be added: their ids,
/// and whether the name is the same.
pub fn likely(items: &[Item], id: i64, title: &str, author: Option<&str>) -> Vec<(i64, bool)> {
    let (name, near) = (key(title), names(title));
    items
        .iter()
        .filter(|item| item.id != id && may_be_same_work(item.author, author))
        .filter_map(|item| {
            let is_sure = !name.is_empty() && key(item.title) == name;
            let is_alike = matches!((&near, names(item.title)), (Some(x), Some(y)) if alike(x, &y));
            (is_sure || is_alike).then_some((item.id, is_sure))
        })
        .collect()
}

/// The dismissed groups as they are kept.
pub fn parse_dismissed(text: &str) -> HashSet<String> {
    text.split(',').map(str::trim).filter(|m| !m.is_empty()).map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: i64, title: &'static str, author: Option<&'static str>) -> Item<'static> {
        Item { id, title, author }
    }

    #[test]
    fn finds_the_same_name_from_two_sources() {
        let items = [item(1, "Solo Leveling", Some("Chugong")), item(2, "Other", None), item(3, "SOLO LEVELING!", Some("Chugong, DUBU"))];
        assert_eq!(groups(&items, &HashSet::new()), [Group { ids: vec![1, 3], is_sure: true }]);
    }

    #[test]
    fn near_matches_are_less_certain() {
        let items = [
            item(1, "Tower of God (Official)", None),
            item(2, "Tower of God", None),
            item(3, "The Beginning After the End: Remastered", None),
            item(4, "The Beginning After the End [Colored]", None),
            item(5, "Re:Zero", None),
            item(6, "Re:Monster", None),
        ];
        let found = groups(&items, &HashSet::new());
        assert_eq!(found, [Group { ids: vec![1, 2], is_sure: false }, Group { ids: vec![3, 4], is_sure: false }]);
    }

    #[test]
    fn two_parts_of_a_series_are_not_the_same() {
        let items = [
            item(1, "Questionably Possible - In Sync", None),
            item(2, "Questionably Possible - Bonding", None),
            item(3, "Mahou: Nine Schools", None),
            item(4, "Mahou: Memories", None),
        ];
        assert!(groups(&items, &HashSet::new()).is_empty());
        let with_whole = [item(1, "Questionably Possible - In Sync", None), item(2, "Questionably Possible - Bonding", None), item(5, "Questionably Possible", None)];
        // The whole series may be either part: each is offered with it, less certain.
        assert_eq!(groups(&with_whole, &HashSet::new()), [Group { ids: vec![1, 2, 5], is_sure: false }]);
    }

    #[test]
    fn words_many_authors_share_say_nothing() {
        let items = [item(1, "Kim", Some("Harbor Comics")), item(2, "Kim", Some("Lantern Comics")), item(3, "Kim", Some("Lantern Studio Comics"))];
        assert_eq!(groups(&items, &HashSet::new()), [Group { ids: vec![2, 3], is_sure: true }]);
    }

    #[test]
    fn authors_tell_different_works_apart() {
        let items = [item(1, "Monster", Some("Naoki Urasawa")), item(2, "Monster", Some("Someone Else")), item(3, "Monster", Some("浦沢直樹"))];
        // The one written in another script may be either.
        assert_eq!(groups(&items, &HashSet::new()), [Group { ids: vec![1, 2, 3], is_sure: true }]);
        let two = [item(1, "Monster", Some("Naoki Urasawa")), item(2, "Monster", Some("Someone Else"))];
        assert!(groups(&two, &HashSet::new()).is_empty());
    }

    #[test]
    fn dismissed_groups_stay_hidden_until_another_title_joins() {
        let items = [item(7, "Blue Box", None), item(3, "Blue Box", None)];
        let dismissed = parse_dismissed("3-7, 9-10");
        assert!(groups(&items, &dismissed).is_empty());
        let more = [item(7, "Blue Box", None), item(3, "Blue Box", None), item(5, "Blue Box (Official)", None)];
        assert_eq!(groups(&more, &dismissed)[0].ids, [7, 3, 5]);
    }

    #[test]
    fn a_title_about_to_be_added_is_compared_with_the_library() {
        let items = [item(1, "Omniscient Reader", Some("Sing Shong")), item(2, "Omniscient Reader's Viewpoint", None), item(3, "Omniscient Reader", Some("Another"))];
        assert_eq!(likely(&items, 9, "Omniscient Reader (Official)", Some("singshong, Sing Shong")), [(1, false)]);
        assert_eq!(likely(&items, 1, "Omniscient Reader", None), [(3, true)]);
    }

    #[test]
    fn a_thousand_titles_take_no_time() {
        let names: Vec<String> = (0..1000).map(|n| format!("Title number {n}")).collect();
        let items: Vec<Item> = names.iter().enumerate().map(|(i, n)| Item { id: i as i64, title: n, author: None }).collect();
        let start = std::time::Instant::now();
        assert!(groups(&items, &HashSet::new()).is_empty());
        assert!(start.elapsed().as_millis() < 100);
    }
}
