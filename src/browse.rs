//! Looking for new titles in the installed sources.
use crate::locked::Locked;
use crate::search;
use crate::suwayomi::{Card, Found, Listing, Res, SourceInfo, Suwayomi};
use serde::Deserialize;
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Lists kept at most; the oldest go first.
const MAX_REMEMBERED: usize = 300;

#[derive(Deserialize, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Listed {
    #[default]
    Popular,
    Latest,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Request {
    pub source: String,
    pub listed: Listed,
    pub search: String,
    pub filters: crate::filters::Chosen,
    pub page: u32,
}

impl Request {
    /// The first page of a source's latest titles.
    pub fn latest(source: &str) -> Self {
        Self { source: source.into(), listed: Listed::Latest, search: String::new(), filters: Default::default(), page: 1 }
    }

    /// The address of another page of the same list.
    pub fn address(&self, page: u32) -> String {
        let mut address = format!("/browse/{}?page={page}", self.source);
        if self.listed == Listed::Latest {
            address += "&listed=latest";
        }
        if !self.search.is_empty() {
            address += &format!("&q={}", crate::library::encode(&self.search));
        }
        for (name, value) in &self.filters {
            address += &format!("&{name}={}", crate::library::encode(value));
        }
        address
    }
}

/// A source's results, kept: shown at once for a long while, and asked of the source again in
/// the background once they are older than `FRESH`. Lists of popular and latest titles change
/// slowly, and a source can take many seconds to answer.
#[derive(Default)]
pub struct Results {
    known: Arc<Mutex<HashMap<Request, (Instant, Listing)>>>,
    /// Requests being asked of their source now: whoever wants the same waits for that answer,
    /// so each is asked once (the page after, asked ahead, and then scrolled to).
    asking: Arc<Mutex<HashMap<Request, Asking>>>,
    /// Goes up when an extension changes: answers asked before are not kept.
    generation: Arc<std::sync::atomic::AtomicU64>,
}

type Asking = Arc<tokio::sync::OnceCell<Res<Listing>>>;

/// Results younger than this are shown as they are.
const FRESH: Duration = Duration::from_secs(600);
/// Older ones are still shown, while fresh ones are fetched, up to this age.
const KEPT: Duration = Duration::from_secs(6 * 3600);

impl Results {
    /// After an extension changed, its results may differ.
    pub fn clear(&self) {
        self.generation.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.known.locked().clear();
    }

    /// What is known for this request, fresh or not too old, without asking the source.
    pub fn peek(&self, request: &Request) -> Option<Listing> {
        self.known.locked().get(request).filter(|(at, _)| at.elapsed() < KEPT).map(|(_, listing)| listing.clone())
    }

    /// What is known for this request, if the source was asked only just now.
    pub fn peek_fresh(&self, request: &Request) -> Option<Listing> {
        self.known.locked().get(request).filter(|(at, _)| at.elapsed() < FRESH).map(|(_, listing)| listing.clone())
    }

    pub async fn get(&self, api: &Suwayomi, request: Request) -> Res<Listing> {
        let known = self.known.locked().get(&request).cloned();
        match known {
            Some((at, listing)) if at.elapsed() < FRESH => Ok(listing),
            Some((at, listing)) if at.elapsed() < KEPT => {
                self.ask_later(api, request);
                Ok(listing)
            }
            _ => self.ask_once(api, request).await,
        }
    }

    /// Asks the source in the background, unless it is being asked already or the answer is fresh:
    /// for results shown old, and for the page after the one shown.
    pub fn ask_later(&self, api: &Suwayomi, request: Request) {
        if self.known.locked().get(&request).is_some_and(|(at, _)| at.elapsed() < FRESH) {
            return;
        }
        if self.asking.locked().contains_key(&request) {
            return;
        }
        let (api, results) = (api.clone(), self.clone_handles());
        tokio::spawn(async move {
            if let Err(cause) = results.ask_once(&api, request.clone()).await {
                eprintln!("source {} in the background: {cause}", request.source);
            }
        });
    }

    fn clone_handles(&self) -> Self {
        Self { known: self.known.clone(), asking: self.asking.clone(), generation: self.generation.clone() }
    }

    /// The source's answer: asked now, or the one already being asked for.
    async fn ask_once(&self, api: &Suwayomi, request: Request) -> Res<Listing> {
        let cell = self.asking.locked().entry(request.clone()).or_default().clone();
        let generation = self.generation.load(std::sync::atomic::Ordering::Relaxed);
        let answer = cell
            .get_or_init(|| async {
                let answer = api.browse(&request).await;
                if let Ok(listing) = &answer
                    && self.generation.load(std::sync::atomic::Ordering::Relaxed) == generation
                {
                    keep(&self.known, request.clone(), listing.clone());
                }
                answer
            })
            .await
            .clone();
        let mut asking = self.asking.locked();
        if asking.get(&request).is_some_and(|kept| Arc::ptr_eq(kept, &cell)) {
            asking.remove(&request);
        }
        answer
    }
}

fn keep(known: &Mutex<HashMap<Request, (Instant, Listing)>>, request: Request, listing: Listing) {
    let mut known = known.locked();
    if known.len() >= MAX_REMEMBERED {
        known.retain(|_, (at, _)| at.elapsed() < FRESH);
    }
    if known.len() >= MAX_REMEMBERED {
        known.clear();
    }
    known.insert(request, (Instant::now(), listing));
}

/// The sources switched on in Suwayomi, the most used first.
pub fn usable(mut sources: Vec<SourceInfo>, languages: &[String], library: &[Card]) -> Vec<SourceInfo> {
    let mut titles: HashMap<&str, usize> = HashMap::new();
    for card in library {
        *titles.entry(card.source_name()).or_default() += 1;
    }
    sources.retain(|s| s.is_enabled() && (languages.is_empty() || languages.contains(&s.lang)));
    sources.sort_by_cached_key(|s| (Reverse(titles.get(s.display_name.as_str()).copied().unwrap_or(0)), s.display_name.to_lowercase()));
    sources
}

/// Results ready to show.
#[derive(Default)]
pub struct Shown<'a> {
    /// Each title, and whether it is already in the library.
    pub titles: Vec<(&'a Found, bool)>,
    /// Results left out because they do not match exactly.
    pub hidden: usize,
    /// Results kept because they have another name of the title looked for.
    pub other_name: HashSet<i64>,
    /// Results that are a title of the library by name, from another source: probably the same.
    pub elsewhere: HashSet<i64>,
}

/// The names of the library's titles, and the other names AniList gave linked ones, in the form
/// searches compare: to tell a result that is a title one has already, from another source.
pub fn library_names(library: &[Card], linked: &crate::pages::duplicates::Linked) -> HashSet<String> {
    let own = library.iter().map(|card| search::key(&card.title));
    let other = linked.values().flat_map(|(_, names)| names.iter().map(|name| search::key(name)));
    own.chain(other).filter(|key| !key.is_empty()).collect()
}

/// `exact` is the text that titles have to contain, if any. A title whose whole name is one of
/// `also`, other names of the same title, matches too.
pub fn show<'a>(found: &'a [Found], exact: Option<&str>, also: &[String], library: &[Card], known: &HashSet<String>) -> Shown<'a> {
    let owned: HashSet<i64> = library.iter().map(|card| card.id).collect();
    let also: HashSet<String> = also.iter().map(|name| search::key(name)).filter(|k| !k.is_empty()).collect();
    let mut other_name = HashSet::new();
    let matching = found.iter().filter(|title| match exact {
        None => true,
        Some(text) if search::is_match(&title.title, text, false) => true,
        Some(_) => also.contains(&search::key(&title.title)) && other_name.insert(title.id),
    });
    let titles: Vec<_> = matching.map(|title| (title, owned.contains(&title.id))).collect();
    let elsewhere =
        titles.iter().filter(|(title, is_owned)| !is_owned && known.contains(&search::key(&title.title))).map(|(t, _)| t.id).collect();
    Shown { hidden: found.len() - titles.len(), titles, other_name, elsewhere }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suwayomi::Meta;

    fn source(name: &str, lang: &str, enabled: Option<&str>) -> SourceInfo {
        let meta = enabled.map(|value| Meta { key: "webUI_isEnabled".into(), value: value.into() });
        SourceInfo {
            id: "1".into(),
            display_name: name.into(),
            lang: lang.into(),
            supports_latest: true,
            meta: meta.into_iter().collect(),
            extension: None,
        }
    }

    #[test]
    fn exact_results_are_kept_and_the_rest_counted() {
        let found = |id, title: &str| Found { id, title: title.into() };
        let all = [found(1, "Solo Leveling"), found(2, "Leveling Up"), found(3, "Solo")];
        let shown = show(&all, Some("solo leveling"), &[], &[], &HashSet::new());
        assert_eq!((shown.titles.len(), shown.hidden), (1, 2));
        assert_eq!(show(&all, None, &[], &[], &HashSet::new()).titles.len(), 3);
    }

    #[test]
    fn a_title_of_the_library_from_another_source_is_marked() {
        let found = |id, title: &str| Found { id, title: title.into() };
        let all = [found(50, "Ember Station"), found(51, "Another Story"), found(2, "Ember Station")];
        let card: Card =
            serde_json::from_value(serde_json::json!({"id": 2, "title": "Ember Station", "unreadCount": 0, "downloadCount": 0,
            "lastReadChapter": null, "inLibraryAt": "0", "categories": {"nodes": []}, "status": "ONGOING", "source": null}))
            .expect("a card");
        let known = library_names(std::slice::from_ref(&card), &crate::pages::duplicates::Linked::new());
        let shown = show(&all, None, &[], std::slice::from_ref(&card), &known);
        assert!(shown.elsewhere.contains(&50), "same name, another source");
        assert!(!shown.elsewhere.contains(&51));
        assert!(!shown.elsewhere.contains(&2), "the title itself is in the library, not elsewhere");
    }

    #[test]
    fn another_name_of_the_title_matches_whole() {
        let found = |id, title: &str| Found { id, title: title.into() };
        let all = [found(1, "Na Honjaman Level Up"), found(2, "Solo Leveling"), found(3, "Na Honjaman Level Up Ragnarok")];
        let also = ["Solo Leveling".to_string(), "Na Honjaman Level Up".to_string()];
        let shown = show(&all, Some("solo leveling"), &also, &[], &HashSet::new());
        assert_eq!(shown.titles.iter().map(|(t, _)| t.id).collect::<Vec<_>>(), [1, 2]);
        assert!(shown.other_name.contains(&1) && !shown.other_name.contains(&2));
    }

    #[test]
    fn hides_disabled_sources_and_other_languages() {
        let all =
            vec![source("b", "en", None), source("a", "en", Some("true")), source("off", "en", Some("false")), source("c", "fr", None)];
        let names = |languages: &[String]| usable(all.clone(), languages, &[]).into_iter().map(|s| s.display_name).collect::<Vec<_>>();
        assert_eq!(names(&["en".into()]), ["a", "b"]);
        assert_eq!(names(&[]), ["a", "b", "c"]);
    }
}
