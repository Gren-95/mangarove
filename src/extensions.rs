//! Updating sources. Sources break when their site changes, and an update of the extension
//! usually fixes that. Suwayomi installs them; this keeps track and does it one at a time.
use crate::locked::Locked;
use crate::suwayomi::{Card, Offered, Res, SourceOf};
use crate::App;
use serde::Deserialize;
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Extension {
    pub pkg_name: String,
    pub name: String,
    #[serde(default)]
    pub version_name: String,
    pub has_update: bool,
    pub is_obsolete: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Waiting,
    Updating,
    Failed(String),
}

/// How long an update waits for a check for new chapters or a download from its source.
const WAIT_AT_MOST: Duration = Duration::from_secs(15 * 60);
const LOOK_AGAIN: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct Updates {
    states: Mutex<HashMap<String, State>>,
    /// When Suwayomi was last asked for new versions (seconds).
    last_look: Mutex<Option<i64>>,
    running: AtomicBool,
}

impl Updates {
    pub fn states(&self) -> HashMap<String, State> {
        self.states.locked().clone()
    }

    pub fn last_look(&self) -> Option<i64> {
        *self.last_look.locked()
    }

    pub fn is_busy(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Asks the extension stores for new versions.
    pub async fn look(&self, app: &App) -> Res<()> {
        app.api.fetch_extensions().await?;
        *self.last_look.locked() = Some(jiff::Timestamp::now().as_second());
        Ok(())
    }

    /// Updates these extensions one after another, in the background. A second call while one
    /// runs only adds to the list.
    pub fn start(app: Arc<App>, ids: Vec<String>) {
        {
            let mut states = app.source_updates.states.locked();
            for id in &ids {
                states.insert(id.clone(), State::Waiting);
            }
        }
        if app.source_updates.running.swap(true, Ordering::SeqCst) {
            return;
        }
        tokio::spawn(async move {
            loop {
                let next = app.source_updates.states.locked().iter().find(|(_, s)| **s == State::Waiting).map(|(id, _)| id.clone());
                let Some(id) = next else { break };
                app.source_updates.states.locked().insert(id.clone(), State::Updating);
                let result = match wait_until_free(&app, &id).await {
                    Ok(()) => app.api.update_extensions(std::slice::from_ref(&id)).await,
                    Err(cause) => Err(cause),
                };
                let mut states = app.source_updates.states.locked();
                match result {
                    Ok(()) => drop(states.remove(&id)),
                    Err(cause) => {
                        eprintln!("update of {id}: {cause}");
                        states.insert(id, State::Failed(cause));
                    }
                }
            }
            // Filters, results and the list of sources can all change with an extension.
            app.sources.forget();
            app.filters.locked().clear();
            app.results.clear();
            app.forget();
            app.source_updates.running.store(false, Ordering::SeqCst);
        });
    }
}

/// Not while Suwayomi checks for new chapters, nor while it downloads from this source.
async fn wait_until_free(app: &App, id: &str) -> Res<()> {
    let started = tokio::time::Instant::now();
    loop {
        let (check, queue, cards) = tokio::try_join!(app.api.check(), app.api.downloads(), app.api.library())?;
        let from_this_source = queue.iter().any(|d| cards.iter().any(|c| c.id == d.manga.id && pkg_of(c) == Some(id)));
        if !check.is_running && !from_this_source {
            return Ok(());
        }
        if started.elapsed() > WAIT_AT_MOST {
            return Err(tr!("browse-update-busy"));
        }
        tokio::time::sleep(LOOK_AGAIN).await;
    }
}

pub fn pkg_of(card: &Card) -> Option<&str> {
    card.source.as_ref()?.extension.as_ref().map(|e| e.pkg_name.as_str())
}

/// Titles of the library whose source comes from this extension.
pub fn titles_of<'a>(cards: &'a [Card], pkg: &str) -> Vec<&'a Card> {
    cards.iter().filter(|c| pkg_of(c) == Some(pkg)).collect()
}

/* ---- finding and adding sources ---- */

/// What the list of extensions to add is narrowed to.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Wanted {
    pub search: String,
    pub language: Language,
    pub kept: Kept,
    /// Leave out extensions with a content warning.
    pub hide_warned: bool,
}

#[derive(Default, Clone, Debug, PartialEq)]
pub enum Language {
    /// The languages already in use: a first list that is not a thousand long.
    #[default]
    InUse,
    All,
    One(String),
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum Kept {
    #[default]
    Either,
    Installed,
    NotInstalled,
}

/// How many extensions one page lists; the rest are a page further.
pub const PER_PAGE: usize = 50;

/// Codes of extensions that hold sources in many languages.
const MANY: [&str; 2] = ["all", "multi"];

/// The languages chosen in Suwayomi's own page, or else those of the sources switched on.
pub fn languages_in_use(sources: &[SourceOf], chosen: &[String]) -> Vec<String> {
    let mut languages: Vec<String> = match chosen.is_empty() {
        false => chosen.to_vec(),
        // The local source has no extension, and its language is no language.
        true => sources.iter().filter(|s| s.extension.is_some() && s.info.is_enabled()).map(|s| s.info.lang.clone()).collect(),
    };
    languages.retain(|l| !MANY.contains(&l.as_str()));
    languages.sort();
    languages.dedup();
    languages
}

/// The extensions that fit, installed ones first, then by name.
pub fn find<'a>(offered: &'a [Offered], wanted: &Wanted, in_use: &[String]) -> Vec<&'a Offered> {
    let words = crate::search::key(&wanted.search);
    let words: Vec<&str> = words.split(' ').filter(|w| !w.is_empty()).collect();
    let mut found: Vec<&Offered> = offered
        .iter()
        .filter(|e| {
            let text = crate::search::key(&format!("{} {}", e.name, e.pkg_name));
            words.iter().all(|w| text.contains(w))
                && match &wanted.language {
                    Language::InUse => in_use.is_empty() || MANY.contains(&e.lang.as_str()) || in_use.contains(&e.lang),
                    Language::All => true,
                    Language::One(code) => e.lang == *code,
                }
                && match wanted.kept {
                    Kept::Either => true,
                    Kept::Installed => e.is_installed,
                    Kept::NotInstalled => !e.is_installed,
                }
                && !(wanted.hide_warned && e.is_warned())
        })
        .collect();
    found.sort_by_cached_key(|e| (!e.is_installed, e.name.to_lowercase()));
    found
}

/// Each language offered, with how many extensions are in it, by name.
pub fn languages(offered: &[Offered]) -> Vec<(String, usize)> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for e in offered {
        *counts.entry(e.lang.as_str()).or_default() += 1;
    }
    let mut list: Vec<(String, usize)> = counts.into_iter().filter(|(l, _)| !l.is_empty()).map(|(l, n)| (l.to_string(), n)).collect();
    list.sort_by_cached_key(|(l, _)| language_name(l).to_lowercase());
    list
}

/// The name of a language code as extensions use them; unknown codes as they are.
pub fn language_name(code: &str) -> String {
    match code {
        "all" | "multi" => tr!("sources-lang-many"),
        "en" => tr!("sources-lang-en"),
        "es" => tr!("sources-lang-es"),
        "es-419" => tr!("sources-lang-es-419"),
        "fr" => tr!("sources-lang-fr"),
        "de" => tr!("sources-lang-de"),
        "it" => tr!("sources-lang-it"),
        "pt" => tr!("sources-lang-pt"),
        "pt-BR" => tr!("sources-lang-pt-br"),
        "ru" => tr!("sources-lang-ru"),
        "uk" => tr!("sources-lang-uk"),
        "pl" => tr!("sources-lang-pl"),
        "tr" => tr!("sources-lang-tr"),
        "ar" => tr!("sources-lang-ar"),
        "ja" => tr!("sources-lang-ja"),
        "ko" => tr!("sources-lang-ko"),
        "zh" => tr!("sources-lang-zh"),
        "zh-Hans" => tr!("sources-lang-zh-hans"),
        "zh-Hant" => tr!("sources-lang-zh-hant"),
        "id" => tr!("sources-lang-id"),
        "vi" => tr!("sources-lang-vi"),
        "th" => tr!("sources-lang-th"),
        _ => code.to_string(),
    }
}

/// A repository's address, short enough to show next to an extension.
pub fn repo_label(address: &str) -> String {
    let short = address.split_once("://").map_or(address, |(_, rest)| rest);
    let short = short.trim_end_matches('/');
    let short = short.rsplit_once('/').filter(|(_, file)| file.ends_with(".json")).map_or(short, |(dir, _)| dir);
    short.to_string()
}

/// A repository address worth sending to Suwayomi, or why not.
pub fn check_address(text: &str) -> Result<String, String> {
    let text = text.trim();
    match reqwest::Url::parse(text) {
        Ok(url) if matches!(url.scheme(), "https" | "http") && url.host_str().is_some_and(|h| !h.is_empty()) => Ok(text.to_string()),
        _ => Err(tr!("sources-repo-not-address")),
    }
}

/// The sources of a new extension to keep switched on: those in a language in use, or all
/// when none is.
pub fn first_choice<'a>(sources: &[&'a SourceOf], in_use: &[String]) -> Vec<&'a str> {
    let fitting: Vec<&str> = sources.iter().filter(|s| in_use.contains(&s.info.lang)).map(|s| s.info.id.as_str()).collect();
    if fitting.is_empty() {
        sources.iter().map(|s| s.info.id.as_str()).collect()
    } else {
        fitting
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::{Nodes, Pkg, Source};

    fn card(id: i64, pkg: Option<&str>) -> Card {
        Card {
            id,
            title: format!("T{id}"),
            author: None,
            unread_count: 0,
            download_count: 0,
            last_read_chapter: None,
            in_library_at: "0".into(),
            categories: Nodes { nodes: vec![] },
            status: String::new(),
            source: Some(Source { id: String::new(), display_name: "S".into(), extension: pkg.map(|p| Pkg { pkg_name: p.into() }) }),
            genre: vec![],
            meta: vec![],
        }
    }

    #[test]
    fn finds_the_titles_of_an_extension() {
        let cards = [card(1, Some("a")), card(2, Some("b")), card(3, None), card(4, Some("a"))];
        assert_eq!(titles_of(&cards, "a").iter().map(|c| c.id).collect::<Vec<_>>(), [1, 4]);
        assert!(titles_of(&cards, "z").is_empty());
    }

    fn offered(pkg: &str, name: &str, lang: &str, installed: bool, warning: &str) -> Offered {
        Offered {
            pkg_name: pkg.into(),
            name: name.into(),
            lang: lang.into(),
            is_installed: installed,
            content_warning: warning.into(),
            ..Default::default()
        }
    }

    fn source(id: &str, lang: &str, pkg: Option<&str>, enabled: bool) -> SourceOf {
        let meta = if enabled { vec![] } else { vec![crate::suwayomi::Meta { key: "webUI_isEnabled".into(), value: "false".into() }] };
        SourceOf {
            info: crate::suwayomi::SourceInfo { id: id.into(), display_name: id.into(), lang: lang.into(), supports_latest: false, meta },
            is_configurable: false,
            extension: pkg.map(|p| Pkg { pkg_name: p.into() }),
        }
    }

    #[test]
    fn finds_extensions_by_words_language_and_state() {
        let all = [
            offered("org.example.kettle", "Kettle Comics", "en", false, "SAFE"),
            offered("org.example.atlas", "Atlas Reader", "all", false, "MIXED"),
            offered("org.example.fjord", "Fjord Scans", "es", false, "SAFE"),
            offered("org.example.harbor", "Harbor Comics", "en", true, "SAFE"),
        ];
        let names = |wanted: &Wanted, in_use: &[String]| find(&all, wanted, in_use).iter().map(|e| e.name.as_str()).collect::<Vec<_>>();
        let en = ["en".to_string()];
        assert_eq!(
            names(&Wanted::default(), &en),
            ["Harbor Comics", "Atlas Reader", "Kettle Comics"],
            "installed first, many languages kept"
        );
        assert_eq!(names(&Wanted::default(), &[]).len(), 4, "nothing in use yet: every language");
        assert_eq!(names(&Wanted { search: "comics".into(), ..Default::default() }, &en), ["Harbor Comics", "Kettle Comics"]);
        assert_eq!(names(&Wanted { search: "kett com".into(), ..Default::default() }, &en), ["Kettle Comics"], "every word, anywhere");
        assert_eq!(names(&Wanted { language: Language::One("es".into()), ..Default::default() }, &en), ["Fjord Scans"]);
        assert_eq!(names(&Wanted { language: Language::All, kept: Kept::NotInstalled, ..Default::default() }, &en).len(), 3);
        assert_eq!(names(&Wanted { kept: Kept::Installed, ..Default::default() }, &en), ["Harbor Comics"]);
        assert_eq!(names(&Wanted { hide_warned: true, ..Default::default() }, &en), ["Harbor Comics", "Kettle Comics"]);
    }

    #[test]
    fn languages_in_use_come_from_suwayomi_or_the_sources_switched_on() {
        let sources = [
            source("1", "en", Some("a"), true),
            source("2", "ja", Some("b"), false),
            source("3", "fr", Some("c"), true),
            source("0", "localsourcelang", None, true),
        ];
        assert_eq!(languages_in_use(&sources, &[]), ["en", "fr"]);
        assert_eq!(languages_in_use(&sources, &["ko".into(), "all".into()]), ["ko"]);
    }

    #[test]
    fn a_new_extension_keeps_the_languages_in_use() {
        let (en, es, de) = (source("1", "en", Some("a"), true), source("2", "es", Some("a"), true), source("3", "de", Some("a"), true));
        assert_eq!(first_choice(&[&en, &es, &de], &["es".into()]), ["2"]);
        assert_eq!(first_choice(&[&en, &es, &de], &["ko".into()]), ["1", "2", "3"], "none fits: all stay on");
    }

    #[test]
    fn repository_addresses() {
        assert_eq!(check_address(" https://example.org/repo/index.min.json "), Ok("https://example.org/repo/index.min.json".into()));
        assert!(check_address("example.org/index.min.json").is_err());
        assert!(check_address("ftp://example.org/index.min.json").is_err());
        assert!(check_address("not an address").is_err());
        assert_eq!(repo_label("https://example.org/repo/index.min.json"), "example.org/repo");
        assert_eq!(repo_label("https://example.org/"), "example.org");
    }

    #[test]
    fn names_languages() {
        assert_eq!(language_name("all"), "Many languages");
        assert_eq!(language_name("xx"), "xx");
        let list = languages(&[offered("a", "A", "es", false, ""), offered("b", "B", "en", false, ""), offered("c", "C", "en", false, "")]);
        assert_eq!(list, [("en".to_string(), 2), ("es".to_string(), 1)]);
    }
}
