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
    /// The AniList title it is linked to, if any.
    pub anilist: Option<i64>,
    /// Its names on AniList, as far as they are known.
    pub names: &'a [String],
}

#[derive(Debug, PartialEq, Clone)]
pub struct Group {
    /// In the order of the library.
    pub ids: Vec<i64>,
    /// Every title has the same name; otherwise they only look alike.
    pub is_sure: bool,
    /// Found through AniList: linked to the same title there, or one is called the other's name.
    pub by_anilist: bool,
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
const EXTRAS: &[&str] =
    &["official", "colored", "coloured", "color", "colour", "full", "remastered", "uncensored", "digital", "manhwa", "manhua", "webtoon"];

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
    let is_latin = |text: &str| text.is_ascii();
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

/// What AniList says about two titles: Some(true) when they are linked to the same title there,
/// Some(false) when linked to two different ones, None when it does not know.
fn anilist_says(a: &Item, b: &Item) -> Option<bool> {
    Some(a.anilist? == b.anilist?)
}

/// The keys an item is found under: its name, and its other names on AniList.
fn name_keys(item: &Item) -> Vec<String> {
    let mut keys = vec![key(item.title)];
    for name in item.names {
        let k = key(name);
        if !k.is_empty() && !keys.contains(&k) {
            keys.push(k);
        }
    }
    keys.retain(|k| !k.is_empty());
    keys
}

/// Titles that are probably the same, grouped; groups in `dismissed` are left out. Linear in the
/// size of the library, apart from titles that share a name.
pub fn groups(items: &[Item], dismissed: &HashSet<String>) -> Vec<Group> {
    let keys: Vec<String> = items.iter().map(|i| key(i.title)).collect();
    let mut parent: Vec<usize> = (0..items.len()).collect();
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    let mut by_core: HashMap<String, Vec<usize>> = HashMap::new();
    let mut by_anilist: HashMap<i64, Vec<usize>> = HashMap::new();
    let near: Vec<Option<(String, String)>> = items.iter().map(|i| names(i.title)).collect();
    for (i, names) in near.iter().enumerate() {
        for name in name_keys(&items[i]) {
            by_name.entry(name).or_default().push(i);
        }
        if let Some((_, core)) = names {
            by_core.entry(core.clone()).or_default().push(i);
        }
        if let Some(anilist) = items[i].anilist {
            by_anilist.entry(anilist).or_default().push(i);
        }
    }
    // Titles that joined a group only through what AniList knows.
    let mut through_anilist: HashSet<usize> = HashSet::new();
    let by_name = by_name.into_values().map(|b| (b, true));
    let by_core = by_core.into_values().map(|b| (b, false));
    let by_anilist = by_anilist.into_values().map(|b| (b, true));
    for (bucket, is_same_name) in by_name.chain(by_core).chain(by_anilist).filter(|(b, _)| b.len() > 1) {
        for (n, &a) in bucket.iter().enumerate() {
            for &b in &bucket[n + 1..] {
                let is_alike = match anilist_says(&items[a], &items[b]) {
                    // Linked to the same title there, whatever the names and authors say.
                    Some(true) => true,
                    // Two titles there: two works, however alike their names.
                    Some(false) => false,
                    None => {
                        let is_alike = is_same_name || matches!((&near[a], &near[b]), (Some(x), Some(y)) if alike(x, y));
                        is_alike && may_be_same_work(items[a].author, items[b].author)
                    }
                };
                if is_alike {
                    if keys[a] != keys[b] && !matches!((&near[a], &near[b]), (Some(x), Some(y)) if alike(x, y)) {
                        through_anilist.extend([a, b]);
                    }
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
        .map(|members| {
            let is_sure = members.iter().all(|&i| keys[i] == keys[members[0]]);
            Group {
                is_sure,
                by_anilist: !is_sure && members.iter().any(|i| through_anilist.contains(i)),
                ids: members.iter().map(|&i| items[i].id).collect(),
            }
        })
        .filter(|group| !dismissed.contains(&group.mark()))
        .collect();
    let first_index: HashMap<i64, usize> = items.iter().enumerate().map(|(i, item)| (item.id, i)).collect();
    found.sort_by_key(|g| (!g.is_sure, first_index[&g.ids[0]]));
    found
}

/// Titles of the library that are probably `title`, for a title about to be added: their ids,
/// and whether the name is the same. A title of the library that AniList knows by this name
/// counts too.
pub fn likely(items: &[Item], id: i64, title: &str, author: Option<&str>) -> Vec<(i64, bool)> {
    let (name, near) = (key(title), names(title));
    items
        .iter()
        .filter(|item| item.id != id)
        .filter_map(|item| {
            let is_sure = !name.is_empty() && key(item.title) == name;
            let is_alike = matches!((&near, names(item.title)), (Some(x), Some(y)) if alike(x, &y));
            let is_other_name = !name.is_empty() && item.names.iter().any(|n| key(n) == name);
            ((is_sure || is_alike || is_other_name) && may_be_same_work(item.author, author)).then_some((item.id, is_sure))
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
        Item { id, title, author, anilist: None, names: &[] }
    }

    fn linked(id: i64, title: &'static str, author: Option<&'static str>, anilist: i64, names: &'static [String]) -> Item<'static> {
        Item { id, title, author, anilist: Some(anilist), names }
    }

    #[test]
    fn finds_the_same_name_from_two_sources() {
        let items = [item(1, "Solo Leveling", Some("Chugong")), item(2, "Other", None), item(3, "SOLO LEVELING!", Some("Chugong, DUBU"))];
        assert_eq!(groups(&items, &HashSet::new()), [Group { ids: vec![1, 3], is_sure: true, by_anilist: false }]);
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
        assert_eq!(
            found,
            [Group { ids: vec![1, 2], is_sure: false, by_anilist: false }, Group { ids: vec![3, 4], is_sure: false, by_anilist: false }]
        );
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
        let with_whole = [
            item(1, "Questionably Possible - In Sync", None),
            item(2, "Questionably Possible - Bonding", None),
            item(5, "Questionably Possible", None),
        ];
        // The whole series may be either part: each is offered with it, less certain.
        assert_eq!(groups(&with_whole, &HashSet::new()), [Group { ids: vec![1, 2, 5], is_sure: false, by_anilist: false }]);
    }

    #[test]
    fn words_many_authors_share_say_nothing() {
        let items =
            [item(1, "Kim", Some("Harbor Comics")), item(2, "Kim", Some("Lantern Comics")), item(3, "Kim", Some("Lantern Studio Comics"))];
        assert_eq!(groups(&items, &HashSet::new()), [Group { ids: vec![2, 3], is_sure: true, by_anilist: false }]);
    }

    #[test]
    fn authors_tell_different_works_apart() {
        let items =
            [item(1, "Monster", Some("Naoki Urasawa")), item(2, "Monster", Some("Someone Else")), item(3, "Monster", Some("浦沢直樹"))];
        // The one written in another script may be either.
        assert_eq!(groups(&items, &HashSet::new()), [Group { ids: vec![1, 2, 3], is_sure: true, by_anilist: false }]);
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
        let items = [
            item(1, "Omniscient Reader", Some("Sing Shong")),
            item(2, "Omniscient Reader's Viewpoint", None),
            item(3, "Omniscient Reader", Some("Another")),
        ];
        assert_eq!(likely(&items, 9, "Omniscient Reader (Official)", Some("singshong, Sing Shong")), [(1, false)]);
        assert_eq!(likely(&items, 1, "Omniscient Reader", None), [(3, true)]);
    }

    #[test]
    fn anilist_names_and_links_find_more_and_tell_works_apart() {
        static NAMES: std::sync::LazyLock<Vec<String>> =
            std::sync::LazyLock::new(|| vec!["Shingeki no Kyojin".into(), "Attack on Titan".into()]);
        static NONE: Vec<String> = Vec::new();
        // One source calls it by its English name, another by its romanised one.
        let items = [
            linked(1, "Shingeki no Kyojin", Some("Isayama Hajime"), 50, &NAMES),
            item(2, "Attack on Titan", Some("Hajime Isayama")),
            item(3, "Other", None),
        ];
        assert_eq!(groups(&items, &HashSet::new()), [Group { ids: vec![1, 2], is_sure: false, by_anilist: true }]);
        // Linked to the same title: the same, whatever the names.
        let same = [linked(1, "AoT", None, 50, &NONE), linked(2, "Titans", None, 50, &NONE)];
        assert_eq!(groups(&same, &HashSet::new()), [Group { ids: vec![1, 2], is_sure: false, by_anilist: true }]);
        // Linked to two titles: two works, even with the same name.
        let two = [linked(1, "Monster", None, 7, &NONE), linked(2, "Monster", None, 8, &NONE)];
        assert!(groups(&two, &HashSet::new()).is_empty());
        // A title about to be added under the other name.
        assert_eq!(likely(&items, 9, "Attack on Titan!", None), [(1, false), (2, true)]);
    }

    #[test]
    fn a_thousand_titles_take_no_time() {
        let names: Vec<String> = (0..1000).map(|n| format!("Title number {n}")).collect();
        let items: Vec<Item> =
            names.iter().enumerate().map(|(i, n)| Item { id: i as i64, title: n, author: None, anilist: None, names: &[] }).collect();
        let start = std::time::Instant::now();
        assert!(groups(&items, &HashSet::new()).is_empty());
        assert!(start.elapsed().as_millis() < 100);
    }
}
