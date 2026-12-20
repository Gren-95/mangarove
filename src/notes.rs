//! In-between chapters (such as 45.5) and chapter 0 that are only notes: a break, a hiatus, a
//! teaser before the series started. Once a later chapter is out, or the title is finished, they
//! say nothing anymore, so they can be left out: not counted as unread, skipped when reading on,
//! not downloaded ahead. Nothing is marked read in Suwayomi, so turning this off brings them back.
use crate::suwayomi::{Chapter, Meta};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

/// A title that keeps all of them, whatever the setting: "keep".
pub const META: &str = "mangarove_notes";

#[derive(Serialize, Deserialize, Clone, Copy, Default, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Rule {
    #[default]
    Off,
    /// Only those that look like notes: few pages, or a name that says so.
    Notes,
    /// Every in-between chapter and chapter 0.
    All,
}

impl Rule {
    fn code(self) -> u8 {
        match self {
            Rule::Off => 0,
            Rule::Notes => 1,
            Rule::All => 2,
        }
    }
}

/// The setting for the whole library, from the automation settings; read wherever chapters are
/// counted, so it is kept here rather than passed through every page.
static RULE: AtomicU8 = AtomicU8::new(0);

pub fn set_rule(rule: Rule) {
    RULE.store(rule.code(), Ordering::Relaxed);
}

pub fn rule() -> Rule {
    match RULE.load(Ordering::Relaxed) {
        1 => Rule::Notes,
        2 => Rule::All,
        _ => Rule::Off,
    }
}

/// The rule for one title: off when it keeps them.
pub fn rule_for(meta: &[Meta]) -> Rule {
    rule_with(meta, rule())
}

fn rule_with(meta: &[Meta], general: Rule) -> Rule {
    if keeps(meta) {
        Rule::Off
    } else {
        general
    }
}

pub fn keeps(meta: &[Meta]) -> bool {
    meta.iter().any(|m| m.key == META && m.value == "keep")
}

/// Chapter 0, or a number between two whole ones.
pub fn is_in_between(number: f64) -> bool {
    number == 0.0 || (number > 0.0 && number.fract() != 0.0)
}

/// Words in the name of a note. Matched as whole words, case left aside.
const NOTE_WORDS: &[&str] =
    &["break", "hiatus", "notice", "announcement", "announcements", "delay", "delayed", "teaser", "trailer", "preview", "pause"];

/// Words that make it a real chapter, whatever else the name says.
const STORY_WORDS: &[&str] = &["prologue", "epilogue", "side", "extra", "extras", "special", "bonus", "oneshot", "story", "chapter"];

/// Whether a chapter looks like a note: one to three pages (when known), or a name that says so.
/// A name such as "Prologue" or "Side story" keeps it.
pub fn looks_like_note(name: &str, pages: i64) -> bool {
    let key = crate::search::key(name);
    let words: Vec<&str> = key.split(' ').collect();
    // "Chapter 45.5" alone says nothing either way: its name is just its number.
    let telling: Vec<&&str> =
        words.iter().filter(|w| !w.chars().all(|c| c.is_ascii_digit()) && **w != "chapter" && **w != "ch" && **w != "vol").collect();
    if telling.iter().any(|w| STORY_WORDS.contains(w) && **w != "chapter") {
        return false;
    }
    (1..=3).contains(&pages) || telling.iter().any(|w| NOTE_WORDS.contains(w))
}

/// Whether to leave this chapter out. `later` says whether a chapter after it is out already (or
/// the title is finished); before that, even a note is news.
pub fn left_out(rule: Rule, number: f64, name: &str, pages: i64, later: bool) -> bool {
    if rule == Rule::Off || !is_in_between(number) || !later {
        return false;
    }
    rule == Rule::All || looks_like_note(name, pages)
}

pub fn is_finished(status: &str) -> bool {
    matches!(status, "COMPLETED" | "PUBLISHING_FINISHED" | "CANCELLED")
}

/// The chapters of a title to leave out, by id.
pub fn left_out_of(list: &[Chapter], rule: Rule, status: &str) -> Vec<i64> {
    if rule == Rule::Off {
        return Vec::new();
    }
    let highest = list.iter().map(|c| c.chapter_number).fold(-1.0, f64::max);
    let finished = is_finished(status);
    list.iter()
        .filter(|c| left_out(rule, c.chapter_number, &c.name, c.page_count, finished || highest > c.chapter_number))
        .map(|c| c.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_between_means_chapter_0_or_a_part_number() {
        assert!(is_in_between(0.0) && is_in_between(45.5) && is_in_between(12.1));
        assert!(!is_in_between(1.0) && !is_in_between(-1.0) && !is_in_between(46.0));
    }

    #[test]
    fn notes_are_told_by_pages_or_by_name() {
        assert!(looks_like_note("Chapter 45.5", 2));
        assert!(looks_like_note("Hiatus notice", -1));
        assert!(looks_like_note("Ch. 0: Teaser", 14));
        assert!(looks_like_note("Season 1 end - Break announcement", 6));
        assert!(!looks_like_note("Chapter 45.5", 18));
        assert!(!looks_like_note("Chapter 45.5", -1), "unknown pages and a bare number: kept");
        assert!(!looks_like_note("Side story: Summer", 2), "a side story stays, however short");
        assert!(!looks_like_note("Prologue", 1));
        assert!(!looks_like_note("Breakthrough", 20), "whole words only");
    }

    #[test]
    fn only_once_something_follows() {
        assert!(!left_out(Rule::Notes, 45.5, "Break", 1, false), "the newest note is still news");
        assert!(left_out(Rule::Notes, 45.5, "Break", 1, true));
        assert!(!left_out(Rule::Notes, 45.5, "Chapter 45.5", 20, true));
        assert!(left_out(Rule::All, 45.5, "Chapter 45.5", 20, true));
        assert!(!left_out(Rule::Off, 45.5, "Break", 1, true));
        assert!(!left_out(Rule::All, 45.0, "Break", 1, true), "whole chapters always stay");
    }

    #[test]
    fn a_title_can_keep_them() {
        assert_eq!(rule_with(&[Meta { key: META.into(), value: "keep".into() }], Rule::All), Rule::Off);
        assert_eq!(rule_with(&[], Rule::All), Rule::All);
    }
}
