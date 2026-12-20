//! Tags sources give titles (Suwayomi calls them genre). Sources spell the same tag in
//! different ways, so tags are compared by a key without case and punctuation, and a few known
//! spellings are joined. Nothing else is guessed: what a source calls a tag stays a tag.
use crate::suwayomi::{Card, Filter, FilterKind};
use std::collections::HashMap;

/// Other spellings of one tag, after `search::key`. Only spellings, never related tags.
const SPELLINGS: [(&str, &[&str]); 6] = [
    ("sci fi", &["science fiction", "scifi"]),
    ("shounen", &["shonen"]),
    ("shoujo", &["shojo"]),
    ("rom com", &["romcom", "romantic comedy"]),
    ("gender bender", &["genderbender", "gender swap", "genderswap"]),
    ("slice of life", &["sliceoflife"]),
];

/// The key two spellings of a tag share.
pub fn key(tag: &str) -> String {
    let plain = crate::search::key(tag);
    SPELLINGS.iter().find(|(_, others)| others.contains(&plain.as_str())).map_or(plain, |(main, _)| main.to_string())
}

/// One tag on offer: its key, how it is mostly written, and how many titles have it.
#[derive(Debug, PartialEq)]
pub struct Choice {
    pub key: String,
    pub label: String,
    pub count: usize,
}

/// Tags of these titles, most used first, each title counted once per tag.
pub fn choices<'a>(cards: impl Iterator<Item = &'a Card>) -> Vec<Choice> {
    let mut seen: HashMap<String, (usize, HashMap<&'a str, usize>)> = HashMap::new();
    for card in cards {
        let mut keys: Vec<(String, &str)> = card.genre.iter().map(|t| (key(t), t.trim())).filter(|(k, _)| !k.is_empty()).collect();
        keys.sort();
        keys.dedup_by(|a, b| a.0 == b.0);
        for (key, written) in keys {
            let entry = seen.entry(key).or_default();
            entry.0 += 1;
            *entry.1.entry(written).or_default() += 1;
        }
    }
    let mut list: Vec<Choice> = seen
        .into_iter()
        .map(|(key, (count, spellings))| {
            let label = spellings.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0))).map_or(key.clone(), |(s, _)| s.to_string());
            Choice { key, label, count }
        })
        .collect();
    list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.to_lowercase().cmp(&b.label.to_lowercase())));
    list
}

pub fn has(card: &Card, wanted: &str) -> bool {
    card.genre.iter().any(|tag| key(tag) == wanted)
}

/// `action,-romance`: keys to keep (true) or leave out (false), each once.
pub fn parse(text: &str) -> Vec<(String, bool)> {
    let mut tags: Vec<(String, bool)> = Vec::new();
    for part in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (name, keep) = match part.strip_prefix('-') {
            Some(name) => (name, false),
            None => (part, true),
        };
        let name = key(name);
        if !name.is_empty() && !tags.iter().any(|(t, _)| *t == name) {
            tags.push((name, keep));
        }
    }
    tags
}

pub fn format(tags: &[(String, bool)]) -> String {
    tags.iter().map(|(t, keep)| format!("{}{t}", if *keep { "" } else { "-" })).collect::<Vec<_>>().join(",")
}

/// The same tag as a filter of the source, as an address parameter, when the source has one.
pub fn source_filter(filters: &[Filter], tag: &str) -> Option<String> {
    let wanted = key(tag);
    let matches = |f: &Filter| key(&f.name) == wanted;
    for (i, filter) in filters.iter().enumerate() {
        match &filter.kind {
            FilterKind::Group { filters } => {
                for (j, inner) in filters.iter().enumerate() {
                    match inner.kind {
                        FilterKind::TriState { .. } if matches(inner) => return Some(format!("t{i}.{j}=1")),
                        FilterKind::CheckBox { .. } if matches(inner) => return Some(format!("c{i}.{j}=1")),
                        _ => {}
                    }
                }
            }
            FilterKind::TriState { .. } if matches(filter) => return Some(format!("t{i}=1")),
            FilterKind::CheckBox { .. } if matches(filter) => return Some(format!("c{i}=1")),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::Nodes;

    fn card(tags: &[&str]) -> Card {
        Card {
            id: 0,
            title: String::new(),
            author: None,
            unread_count: 0,
            download_count: 0,
            last_read_chapter: None,
            in_library_at: "0".into(),
            categories: Nodes { nodes: vec![] },
            status: String::new(),
            source: None,
            genre: tags.iter().map(|t| t.to_string()).collect(),
            meta: vec![],
        }
    }

    #[test]
    fn spellings_of_one_tag_meet() {
        assert_eq!(key("Sci-Fi"), "sci fi");
        assert_eq!(key("Science Fiction"), "sci fi");
        assert_eq!(key("SCI FI"), "sci fi");
        assert_eq!(key("Shōnen"), key("shonen"));
        assert_ne!(key("Yuri"), key("Girls' Love")); // related, not a spelling
    }

    #[test]
    fn counts_each_title_once_and_uses_the_common_spelling() {
        let cards = [card(&["Sci-Fi", "Action"]), card(&["Science Fiction", "Sci-Fi"]), card(&["Sci-Fi"]), card(&[])];
        let list = choices(cards.iter());
        assert_eq!(list[0], Choice { key: "sci fi".into(), label: "Sci-Fi".into(), count: 3 });
        assert_eq!(list[1].count, 1);
    }

    #[test]
    fn keeps_and_leaves_out() {
        let tags = parse("Action, -romance,action,,-");
        assert_eq!(tags, [("action".to_string(), true), ("romance".to_string(), false)]);
        assert_eq!(format(&tags), "action,-romance");
    }

    #[test]
    fn finds_the_tag_among_the_filters_of_a_source() {
        let filters: Vec<Filter> = serde_json::from_str(
            r#"[
            {"__typename":"HeaderFilter","name":"Note"},
            {"__typename":"GroupFilter","name":"Genres","filters":[
                {"__typename":"TriStateFilter","name":"Action","state":"IGNORE"},
                {"__typename":"TriStateFilter","name":"Sci Fi","state":"IGNORE"}]}]"#,
        )
        .unwrap();
        assert_eq!(source_filter(&filters, "Science Fiction").as_deref(), Some("t1.1=1"));
        assert_eq!(source_filter(&filters, "Horror"), None);
    }
}
