//! The texts themselves: every key used is there, every key there is used, other languages only
//! have keys English has, and no text is written into the code directly.
use super::*;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Keys made at run time, by prefix: dates, and labels from tables such as the settings.
const MADE_AT_RUN_TIME: [&str; 9] = ["month-", "weekday-", "date-", "setting-", "place-", "group-", "language-", "status-", "anilist-"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn files_in(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_in(&path, extension, out);
        } else if path.extension().is_some_and(|e| e == extension) {
            out.push(path);
        }
    }
}

/// Source files with what is not tests: a file's `#[cfg(test)]` part and its test files are left out.
fn sources(dir: &str, extension: &str) -> Vec<(String, String)> {
    let mut paths = Vec::new();
    files_in(&root().join(dir), extension, &mut paths);
    paths.sort();
    paths
        .into_iter()
        .filter(|p| !p.ends_with("i18n/tests.rs") && p.file_name().is_some_and(|n| n != "tests.rs"))
        .map(|p| {
            let text = std::fs::read_to_string(&p).unwrap();
            let text = text.split("#[cfg(test)]").next().unwrap_or_default().to_string();
            (p.strip_prefix(root()).unwrap().display().to_string(), text)
        })
        .collect()
}

/// The keys named after each of these openings, such as `tr!("`. Comments are left out: they hold
/// examples.
fn named_after(text: &str, openings: &[&str]) -> Vec<String> {
    let code: String = text
        .lines()
        .filter(|line| {
            let line = line.trim_start();
            !(line.starts_with("//") || line.starts_with('*') || line.starts_with("/*"))
        })
        .collect::<Vec<_>>()
        .join("\n");
    let text = code.as_str();
    let mut keys = Vec::new();
    for opening in openings {
        for (at, _) in text.match_indices(opening) {
            let rest = text[at + opening.len()..].trim_start();
            let Some(rest) = rest.strip_prefix(['"', '\'']) else { continue };
            let key: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
            if !key.is_empty() && rest[key.len()..].starts_with(['"', '\'']) {
                keys.push(key);
            }
        }
    }
    keys
}

fn english_keys() -> BTreeSet<&'static str> {
    LANGUAGES[0].files.iter().flat_map(|(_, text)| keys_in(text)).collect()
}

#[test]
fn every_language_reads_and_has_only_english_keys() {
    assert!(!BUNDLES.is_empty());
    let english = english_keys();
    for language in &LANGUAGES[1..] {
        for (area, text) in language.files {
            for key in keys_in(text) {
                assert!(english.contains(key), "locales/{}/{area}.ftl has \"{key}\", which English no longer has", language.code);
            }
        }
    }
    for area in AREAS {
        assert!(LANGUAGES.iter().all(|l| l.files.iter().any(|(a, _)| *a == area)), "every language has locales/*/{area}.ftl");
    }
}

#[test]
fn every_text_used_is_there_and_every_text_there_is_used() {
    let english = english_keys();
    let mut used = BTreeSet::new();
    let mut missing = Vec::new();
    for (file, text) in sources("src", "rs") {
        for key in named_after(&text, &["tr!(", "tr_html!(", "text_of("]) {
            if !english.contains(key.as_str()) {
                missing.push(format!("{file}: {key}"));
            }
            used.insert(key);
        }
    }
    for (file, text) in sources("web", "js") {
        for key in named_after(&text, &["tx("]) {
            if !english.contains(key.as_str()) {
                missing.push(format!("{file}: {key}"));
            }
            used.insert(key);
        }
    }
    assert!(missing.is_empty(), "texts used but not in locales/en: {missing:#?}");
    let unused: Vec<&&str> =
        english.iter().filter(|key| !used.contains(**key) && !MADE_AT_RUN_TIME.iter().any(|prefix| key.starts_with(prefix))).collect();
    assert!(unused.is_empty(), "texts in locales/en that nothing uses: {unused:#?}");
}

#[test]
fn texts_made_at_run_time_are_there() {
    let english = english_keys();
    for setting in crate::settings::ALL.iter() {
        let key = format!("setting-{}", setting.key);
        assert!(english.contains(key.as_str()), "locales/en has no \"{key}\"");
        for (value, _) in setting.options {
            let key = format!("setting-{}-{value}", setting.key);
            assert!(english.contains(key.as_str()), "locales/en has no \"{key}\"");
        }
    }
    for n in 1..=12 {
        assert!(english.contains(format!("month-{n}").as_str()) && english.contains(format!("month-short-{n}").as_str()));
    }
    for n in 1..=7 {
        assert!(english.contains(format!("weekday-{n}").as_str()) && english.contains(format!("weekday-short-{n}").as_str()));
    }
}

/* ---- text written into the code ---- */

/// Words that may stand in the code as they are: names, and what is the same in every language.
const AS_THEY_ARE: &[&str] = &[
    "Mangarove",
    // Browsers and systems, which name a device.
    "Edge",
    "Firefox",
    "Chrome",
    "Safari",
    "Android",
    "Windows",
    "Mac",
    "ChromeOS",
    "Linux",
    "Discord",
    "Suwayomi",
    "AniList",
    "MangaUpdates",
    "MyAnimeList",
    "Komga",
    "Kavita",
    "Telegram",
    "GitHub",
    "PayPal",
    "OPDS",
    "JSON",
    "OK",
    "PIN",
    // Names of keys, as scripts compare them.
    "Escape",
    "Enter",
    "Tab",
    "Backspace",
    "Delete",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "ArrowDown",
];

/// Lines that hold text for people who run the server, not for readers: logs, errors from deep
/// down, and checks.
fn is_for_the_log(line: &str) -> bool {
    let line = line.trim();
    // A literal that only looks like words is marked so at the end of its line.
    line.ends_with("// not text")
        || line.starts_with("//")
        || line.starts_with("///")
        || line.starts_with("//!")
        || line.starts_with('*')
        || line.starts_with("/*")
        || [
            "eprintln!",
            "println!",
            "panic!",
            "expect(",
            "unreachable!",
            "assert",
            "debug_assert",
            "console.",
            "Err(",
            "map_err",
            "ok_or",
            ".into()",
            "format!(\"{",
            "remember(",
            "#[",
        ]
        .iter()
        .any(|mark| line.contains(mark))
}

/// The string literals of a line of Rust or JavaScript.
fn literals(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut chars = line.chars().peekable();
    let mut previous = ' ';
    while let Some(c) = chars.next() {
        // A lifetime or a char such as 'a' in Rust is not text; JavaScript's quotes are.
        if c == '"' || ((c == '\'' || c == '`') && !previous.is_alphanumeric()) {
            let mut literal = String::new();
            let mut escaped = false;
            for d in chars.by_ref() {
                if escaped {
                    escaped = false;
                    literal.push(d);
                } else if d == '\\' {
                    escaped = true;
                } else if d == c {
                    break;
                } else {
                    literal.push(d);
                }
            }
            found.push(literal);
            previous = c;
        } else {
            previous = c;
        }
    }
    found
}

/// Whether a literal reads as words for people: letters in words, not a class list, a path, a
/// key or a selector.
fn is_words(literal: &str) -> bool {
    let trimmed = literal.trim();
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if words.is_empty() || trimmed.starts_with(['/', '#', '.', '[', '{', '<', '?', '&', '=', '%', '$', '@', ':']) || trimmed.contains("://")
    {
        return false;
    }
    if AS_THEY_ARE.contains(&trimmed) {
        return false;
    }
    // Code: queries, headers, policies and field lists.
    if trimmed.contains(['=', ';', '$', '[', ']'])
        || trimmed.contains("{{")
        || trimmed.contains("){")
        || trimmed.contains("(\"")
        || words.iter().any(|w| w.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && w.chars().any(|c| c.is_ascii_uppercase()))
    {
        return false;
    }
    let is_class_or_code =
        |w: &str| w.contains(['-', ':', '_', '[', '(', '/', '=', '.', '{', '$', '>', '#', '*']) && !w.ends_with(['.', ':', ',']);
    if words.iter().all(|w| is_class_or_code(w) || w.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
        && words.iter().any(|w| is_class_or_code(w))
    {
        return false;
    }
    let has_letters = |w: &str| w.chars().filter(|c| c.is_alphabetic()).count() >= 2;
    match words.as_slice() {
        // One word: text when it starts with a capital, as a label does.
        // One word: text when it starts with a capital, as a label does; all capitals is a name in code.
        [word] => {
            word.chars().next().is_some_and(char::is_uppercase)
                && has_letters(word)
                && word.chars().any(char::is_lowercase)
                && word.chars().all(|c| c.is_alphabetic() || ".,!?:…'’".contains(c))
        }
        // More: a sentence or a label, starting with a capital or ending as a sentence does.
        _ => {
            (trimmed.chars().next().is_some_and(char::is_uppercase) || trimmed.ends_with(['.', '?', '!', ':', '…']))
                && words.iter().filter(|w| has_letters(w) && w.chars().all(|c| c.is_alphabetic() || ".,!?:…'’()\"{}".contains(c))).count()
                    >= 2
        }
    }
}

/// The line without what it looks for or looks up, such as `.contains("Mac OS")`, `== "None"` and `["Page"]`.
fn without_patterns(line: &str) -> String {
    let mut line = line.to_string();
    for opening in [".contains(\"", ".starts_with(\"", ".ends_with(\"", "== \"", "[\""] {
        while let Some(at) = line.find(opening) {
            let start = at + opening.len();
            let end = line[start..].find('"').map_or(line.len(), |e| start + e + 1);
            line.replace_range(at..end, "");
        }
    }
    line
}

fn written_in(files: Vec<(String, String)>) -> Vec<String> {
    let mut found = Vec::new();
    for (file, text) in files {
        for (number, line) in text.lines().enumerate() {
            if is_for_the_log(line) || line.contains("tr!(") || line.contains("tr_html!(") || line.contains("tx(") {
                continue;
            }
            for literal in literals(&without_patterns(line)) {
                if is_words(&literal) {
                    found.push(format!("{file}:{}: {literal}", number + 1));
                }
            }
        }
    }
    found
}

#[test]
fn no_text_is_written_into_the_code() {
    let mut found = written_in(sources("src", "rs"));
    found.extend(written_in(sources("web", "js")));
    found.retain(|line| !line.starts_with("src/i18n"));
    assert!(
        found.is_empty(),
        "{} texts are written into the code; give each a key in locales/en and use tr! or tx:\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn words_are_told_from_code() {
    assert!(is_words("Show all") && is_words("Settings") && is_words("Nothing found. Try another name."));
    assert!(!is_words("mt-3 text-sm text-muted") && !is_words("/settings#trackers") && !is_words("theme") && !is_words("Suwayomi"));
    assert!(!is_words(" -ml-3") && !is_words("li[data-key]") && !is_words("application/json"));
    assert!(is_words("Chapter {} is missing") && !is_words("ERROR") && !is_words("id name chapterNumber") && !is_words("use strict"));
    assert!(!is_words("private, max-age=604800, immutable") && !is_words("query($id:Int!){manga(id:$id){id}}") && !is_words("Escape"));
}

#[test]
fn languages_are_chosen_from_the_setting_then_the_browser() {
    let code = |chosen: &str, browser: &str| LANGUAGES[choose(chosen, browser)].code;
    assert_eq!(code("en", "de-DE,de;q=0.9"), "en", "the setting wins");
    assert_eq!(code("auto", "fr-CA,fr;q=0.9,en;q=0.5"), "fr");
    assert_eq!(code("auto", "nl-NL,nl;q=0.9,de;q=0.5"), "de", "the first language there is");
    assert_eq!(code("auto", "nl-NL"), "en");
    assert_eq!(code("auto", ""), "en");
    assert_eq!(code("auto", "pt-PT"), "pt-BR", "the same language from another region");
    assert_eq!(code("auto", "zh-CN"), "zh-Hans");
    assert_eq!(code("auto", "zh-TW"), "en", "never Simplified Chinese for a reader of Traditional");
    assert_eq!(code("auto", "zh-Hant-HK,zh;q=0.5"), "zh-Hans", "unless the browser takes any Chinese too");
}

#[test]
fn scripts_get_their_texts_with_places_for_words() {
    let json: serde_json::Value = serde_json::from_str(&texts_json()).unwrap();
    assert!(json.is_object());
}

/// Each text of a Fluent file with the variables it uses (`{ $name }`, also inside plurals).
fn variables_by_key(text: &str) -> Vec<(String, BTreeSet<String>)> {
    let mut found: Vec<(String, BTreeSet<String>)> = Vec::new();
    for line in text.lines() {
        if line.starts_with('#') {
            continue;
        }
        if line.starts_with(|c: char| c.is_ascii_lowercase()) {
            if let Some((key, _)) = line.split_once('=') {
                found.push((key.trim().to_string(), BTreeSet::new()));
            }
        }
        let Some((_, names)) = found.last_mut() else { continue };
        for (at, _) in line.match_indices('$') {
            if line[..at].trim_end().ends_with('{') {
                names.insert(line[at + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect());
            }
        }
    }
    found
}

/// Variables the comment before each English text names for other languages, such as `$number`
/// beside `$count`: passed by the code, though English does not use them.
fn documented_by_key(text: &str) -> std::collections::HashMap<String, BTreeSet<String>> {
    let mut found = std::collections::HashMap::new();
    let mut named = BTreeSet::new();
    for line in text.lines() {
        if let Some(comment) = line.strip_prefix('#') {
            for (at, _) in comment.match_indices('$') {
                named.insert(comment[at + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>());
            }
        } else if line.starts_with(|c: char| c.is_ascii_lowercase()) {
            if let Some((key, _)) = line.split_once('=') {
                found.insert(key.trim().to_string(), std::mem::take(&mut named));
            }
        } else if line.trim().is_empty() {
            named.clear();
        }
    }
    found
}

#[test]
fn every_translation_keeps_the_variables_of_english() {
    let english: std::collections::HashMap<String, BTreeSet<String>> =
        LANGUAGES[0].files.iter().flat_map(|(_, text)| variables_by_key(text)).collect();
    let documented: std::collections::HashMap<String, BTreeSet<String>> =
        LANGUAGES[0].files.iter().flat_map(|(_, text)| documented_by_key(text)).collect();
    let mut wrong = Vec::new();
    for language in &LANGUAGES[1..] {
        for (area, text) in language.files {
            for (key, names) in variables_by_key(text) {
                let (Some(own), extra) = (english.get(&key), documented.get(&key).cloned().unwrap_or_default()) else { continue };
                // Only variables the code passes; and every one of English's, unless a variable
                // named for other languages takes its place.
                let unknown = names.iter().any(|n| !own.contains(n) && !extra.contains(n));
                let dropped = own.iter().any(|n| !names.contains(n)) && !names.iter().any(|n| extra.contains(n));
                if unknown || dropped {
                    wrong.push(format!("locales/{}/{area}.ftl: {key} has {names:?}, English {own:?} (or {extra:?})", language.code));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "translations must keep every variable: {wrong:#?}");
}

/// What each language still misses: `cargo test missing -- --nocapture` lists it. A finished
/// language misses nothing.
#[test]
fn missing_texts_of_each_language() {
    let english = english_keys();
    for language in &LANGUAGES[1..] {
        let has: BTreeSet<&str> = language.files.iter().flat_map(|(_, text)| keys_in(text)).collect();
        let missing: Vec<&&str> = english.iter().filter(|key| !has.contains(**key)).collect();
        println!("{} ({}): {} of {} texts missing {missing:?}", language.name, language.code, missing.len(), english.len());
        assert!(!language.finished || missing.is_empty(), "{} is finished but misses {missing:?}", language.code);
    }
}
