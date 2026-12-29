//! Moving many titles to other sources at once. For each title the chosen sources are asked in
//! order, in the background, and the best match is suggested; nothing moves before it is accepted.
//! The list is kept in the data folder, so it carries on after a restart.
use crate::app::App;
use crate::browse::{Listed, Request};
use crate::suwayomi::{Chapter, Manga};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::Mutex;

/// Titles looked for at the same time; each asks its sources one after another.
const AT_ONCE: usize = 2;
/// Matches per title that are looked at closely (their chapters are fetched).
const CANDIDATES: usize = 3;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case", tag = "state", content = "why")]
pub enum State {
    Waiting,
    Looking,
    /// A match is suggested; it waits to be accepted, changed or skipped.
    Found,
    NotFound(String),
    Accepted,
    Moving,
    Moved,
    Failed(String),
    Skipped,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Candidate {
    pub id: i64,
    pub title: String,
    pub source: String,
    pub author: Option<String>,
    pub chapters: usize,
    /// Same name, not only a similar one.
    pub exact: bool,
    /// Chapters of the old title that the new one does not have.
    pub missing: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Item {
    pub old: i64,
    pub title: String,
    pub source: String,
    pub chapters: usize,
    pub read: usize,
    pub state: State,
    /// Best first; the first one is the suggestion.
    pub candidates: Vec<Candidate>,
}

impl Item {
    /// Still to be looked for or moved. One that is moving right now is finished, never left halfway.
    pub fn is_pending(&self) -> bool {
        matches!(self.state, State::Waiting | State::Looking | State::Accepted)
    }

    pub fn can_be_skipped(&self) -> bool {
        self.is_pending() || matches!(self.state, State::Found | State::NotFound(_) | State::Failed(_))
    }

    /// What "Accept all" takes: the same name, and no chapter lost.
    pub fn is_sure(&self) -> bool {
        self.state == State::Found && self.candidates.first().is_some_and(|c| c.exact && c.missing == 0)
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Job {
    /// Source ids to look in, in this order.
    pub sources: Vec<String>,
    pub items: Vec<Item>,
}

impl Job {
    pub fn is_busy(&self) -> bool {
        self.items.iter().any(|i| matches!(i.state, State::Waiting | State::Looking | State::Accepted | State::Moving))
    }
}

pub struct Moves {
    file: PathBuf,
    job: Mutex<Option<Job>>,
    running: std::sync::atomic::AtomicBool,
}

impl Moves {
    pub fn new(file: PathBuf) -> Self {
        let mut job: Option<Job> = crate::store::read(&file, &crate::store::PLAIN);
        // Work cut short by a restart starts again.
        if let Some(job) = &mut job {
            for item in &mut job.items {
                item.state = match &item.state {
                    State::Looking => State::Waiting,
                    State::Moving => State::Accepted,
                    other => other.clone(),
                };
            }
        }
        Self { file, job: Mutex::new(job), running: Default::default() }
    }

    pub async fn job(&self) -> Option<Job> {
        self.job.lock().await.clone()
    }

    async fn save(&self, job: &Option<Job>) {
        if let Err(cause) = crate::store::write(&self.file, job) {
            eprintln!("{cause}");
        }
    }

    /// Changes the job and keeps it.
    pub async fn edit<T>(&self, change: impl FnOnce(&mut Option<Job>) -> T) -> T {
        let mut job = self.job.lock().await;
        let result = change(&mut job);
        self.save(&job).await;
        result
    }

    /// Starts working if there is work and nobody is at it. Its words, such as why a title was not
    /// found, are in the language of the reader who started it: they are kept with the job.
    pub fn wake(app: Arc<App>) {
        if app.moves.running.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let language = crate::i18n::current().code;
        tokio::spawn(crate::i18n::within(language, async move {
            loop {
                let next = app.moves.edit(take_next).await;
                match next {
                    Some(Work::Look(batch)) => {
                        // Side by side: each mostly waits on its sources.
                        let tasks: Vec<_> =
                            batch.iter().map(|old| tokio::spawn(crate::i18n::within(language, look(app.clone(), *old)))).collect();
                        for (old, task) in batch.into_iter().zip(tasks) {
                            let (state, candidates) = task.await.unwrap_or_else(|e| (State::NotFound(e.to_string()), vec![]));
                            app.moves.edit(|job| set(job, old, state, Some(candidates))).await;
                        }
                    }
                    Some(Work::Move(old, new)) => {
                        let state = match move_one(&app, old, new).await {
                            Ok(()) => State::Moved,
                            Err(cause) => State::Failed(crate::failure::said(&cause)),
                        };
                        app.moves.edit(|job| set(job, old, state, None)).await;
                        app.forget();
                        app.updates.forget();
                    }
                    None => break,
                }
            }
            app.moves.running.store(false, std::sync::atomic::Ordering::SeqCst);
        }));
    }
}

enum Work {
    Look(Vec<i64>),
    Move(i64, i64),
}

/// Accepted titles move first, so a long search does not hold them up.
fn take_next(job: &mut Option<Job>) -> Option<Work> {
    let job = job.as_mut()?;
    if let Some(item) = job.items.iter_mut().find(|i| i.state == State::Accepted) {
        item.state = State::Moving;
        return Some(Work::Move(item.old, item.candidates.first()?.id));
    }
    let batch: Vec<i64> = job
        .items
        .iter_mut()
        .filter(|i| i.state == State::Waiting)
        .take(AT_ONCE)
        .map(|i| {
            i.state = State::Looking;
            i.old
        })
        .collect();
    (!batch.is_empty()).then_some(Work::Look(batch))
}

fn set(job: &mut Option<Job>, old: i64, state: State, candidates: Option<Vec<Candidate>>) {
    // One skipped meanwhile stays skipped.
    let at_it = |i: &&mut Item| i.old == old && matches!(i.state, State::Looking | State::Moving);
    if let Some(item) = job.as_mut().and_then(|j| j.items.iter_mut().find(at_it)) {
        item.state = state;
        if let Some(candidates) = candidates {
            item.candidates = candidates;
        }
    }
}

/// Looks for a title in the chosen sources, in order, and ranks what it finds.
async fn look(app: Arc<App>, old: i64) -> (State, Vec<Candidate>) {
    let app = &*app;
    let Ok(manga) = app.api.manga(old).await else { return (State::NotFound(tr!("moving-gone")), vec![]) };
    let sources = app.moves.job().await.map(|j| j.sources).unwrap_or_default();
    let names: std::collections::HashMap<String, String> =
        app.source_list().await.map(|list| list.into_iter().map(|s| (s.id, s.display_name)).collect()).unwrap_or_default();
    let mut errors = Vec::new();
    // Its own name first, then its other names on AniList, for a source that lists it under one of those.
    let anilist = if app.automation.config().await.anilist { app.anilist.names_of(&manga.meta) } else { Vec::new() };
    let mut seen = std::collections::HashSet::new();
    let titles: Vec<String> = [manga.title.clone()]
        .into_iter()
        .chain(anilist)
        .filter(|name| seen.insert(crate::search::key(name)))
        .take(1 + crate::pages::browse::MOVE_NAMES)
        .collect();
    'sources: for source in sources.iter().filter(|s| manga.source.as_ref().is_none_or(|own| own.id != **s)) {
        let mut same = Vec::new();
        for title in &titles {
            let request =
                Request { source: source.clone(), listed: Listed::Popular, search: title.clone(), filters: Default::default(), page: 1 };
            let found = match tokio::time::timeout(std::time::Duration::from_secs(60), app.api.browse(&request)).await {
                Ok(Ok(listing)) => listing.mangas,
                Ok(Err(cause)) => {
                    errors.push(format!("{}: {}", names.get(source).unwrap_or(source), crate::failure::said(&cause)));
                    continue 'sources;
                }
                Err(_) => {
                    errors.push(tr!("moving-source-no-answer", source = names.get(source).unwrap_or(source)));
                    continue 'sources;
                }
            };
            same = found.into_iter().filter(|f| crate::search::key(&f.title) == crate::search::key(title)).take(CANDIDATES).collect();
            if !same.is_empty() {
                break;
            }
        }
        if same.is_empty() {
            continue;
        }
        let mut candidates = Vec::new();
        for f in same {
            if let Some(details) = details(app, f.id).await {
                let source_name = names.get(source).cloned().unwrap_or_else(|| source.clone());
                candidates.push(candidate(&manga, &details, source_name));
            }
        }
        if !candidates.is_empty() {
            rank(&mut candidates, manga.author.as_deref());
            return (State::Found, candidates);
        }
    }
    let why = if errors.is_empty() { tr!("moving-not-in-sources") } else { tr!("moving-not-found", errors = errors.join("; ")) };
    (State::NotFound(why), vec![])
}

/// A title with its chapters, which a title fresh from a search does not have yet.
async fn details(app: &App, id: i64) -> Option<Manga> {
    let manga = app.api.manga(id).await.ok()?;
    if !manga.chapters.nodes.is_empty() {
        return Some(manga);
    }
    app.api.refresh(id).await.ok()?;
    app.api.manga(id).await.ok()
}

fn candidate(old: &Manga, new: &Manga, source: String) -> Candidate {
    Candidate {
        id: new.id,
        title: new.title.clone(),
        source,
        author: new.author.clone(),
        chapters: new.chapters.nodes.len(),
        exact: new.title.trim() == old.title.trim() || crate::search::key(&new.title) == crate::search::key(&old.title),
        missing: missing(&old.chapters.nodes, &new.chapters.nodes),
    }
}

/// Chapters of the old title whose number the new one does not have.
pub fn missing(old: &[Chapter], new: &[Chapter]) -> usize {
    old.iter().filter(|c| c.chapter_number >= 0.0 && !new.iter().any(|n| n.chapter_number == c.chapter_number)).count()
}

/// Same author first, then the fewest missing and the most chapters.
pub fn rank(candidates: &mut [Candidate], author: Option<&str>) {
    let same_author =
        |c: &Candidate| author.is_some_and(|a| c.author.as_deref().is_some_and(|b| crate::search::key(a) == crate::search::key(b)));
    candidates.sort_by_key(|c| (!c.exact, !same_author(c), c.missing, std::cmp::Reverse(c.chapters)));
}

async fn move_one(app: &App, old: i64, new: i64) -> Result<(), String> {
    let (from, to) = tokio::try_join!(app.api.manga(old), app.api.manga(new))?;
    if to.chapters.nodes.is_empty() {
        return Err("The new source has no chapters for it".into());
    }
    crate::migrate::run(&app.api, &from, &to).await
}

/// The items for a list of titles, with what is known about them now.
pub fn item(manga: &Manga) -> Item {
    Item {
        old: manga.id,
        title: manga.title.clone(),
        source: manga.source.as_ref().map_or("Source not installed".into(), |s| s.display_name.clone()),
        chapters: manga.chapters.nodes.len(),
        read: manga.chapters.nodes.iter().filter(|c| c.is_read).count(),
        state: State::Waiting,
        candidates: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(id: i64, author: &str, chapters: usize, missing: usize) -> Candidate {
        Candidate { id, title: "T".into(), source: "S".into(), author: Some(author.into()), chapters, exact: true, missing }
    }

    #[test]
    fn the_same_author_then_the_fewest_missing_and_most_chapters_win() {
        let mut list =
            [found(1, "Other", 90, 0), found(2, "Mira Tanaka", 40, 2), found(3, "Mira Tanaka", 50, 0), found(4, "Mira Tanaka", 60, 0)];
        rank(&mut list, Some("mira tanaka"));
        assert_eq!(list.iter().map(|c| c.id).collect::<Vec<_>>(), [4, 3, 2, 1]);
    }

    #[test]
    fn accept_all_takes_only_exact_matches_that_lose_nothing() {
        let mut item = Item {
            old: 1,
            title: "T".into(),
            source: "S".into(),
            chapters: 3,
            read: 1,
            state: State::Found,
            candidates: vec![found(2, "A", 3, 0)],
        };
        assert!(item.is_sure());
        item.candidates[0].missing = 1;
        assert!(!item.is_sure());
        item.candidates[0].missing = 0;
        item.candidates[0].exact = false;
        assert!(!item.is_sure());
    }

    #[test]
    fn work_cut_short_by_a_restart_starts_again() {
        let file = std::env::temp_dir().join(format!("moves-{}.json", std::process::id()));
        let job = Job {
            sources: vec!["1".into()],
            items: vec![
                Item { old: 1, title: "A".into(), source: "S".into(), chapters: 1, read: 0, state: State::Looking, candidates: vec![] },
                Item { old: 2, title: "B".into(), source: "S".into(), chapters: 1, read: 0, state: State::Moving, candidates: vec![] },
            ],
        };
        std::fs::write(&file, serde_json::to_vec(&Some(job)).unwrap()).unwrap();
        let moves = Moves::new(file.clone());
        let states: Vec<State> = moves.job.try_lock().unwrap().as_ref().unwrap().items.iter().map(|i| i.state.clone()).collect();
        assert_eq!(states, [State::Waiting, State::Accepted]);
        let _ = std::fs::remove_file(file);
    }
}
