//! Work that goes on after the page that started it is closed: refreshing titles from their
//! sources, moving a title to another source, and asking the repositories for new sources. The
//! menu shows what runs (`ui::work_status`), and a page waiting for it loads again once it is done.
//! Kept in memory: a restart forgets it, as it forgets a page that was loading.
use crate::App;
use crate::locked::Locked;
use serde::Serialize;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

/// Titles asked of their sources at the same time: sources behind a browser check are slow and
/// heavy for the server.
const AT_ONCE: usize = 3;
/// How long finished work stays in sight; with failures, longer, so they are read.
const KEEP_DONE: Duration = Duration::from_secs(30);
const KEEP_FAILED: Duration = Duration::from_secs(300);
/// The most an ask of the repositories may take.
const LOOK_LIMIT: Duration = Duration::from_secs(30);
/// Finished work shown at most, the latest.
const FINISHED_SHOWN: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Details and chapters from the titles' sources.
    Refresh,
    /// Read chapters, bookmarks and categories to the title in another source (`migrate`).
    Move,
    /// New sources and versions from the extension repositories.
    Look,
}

#[derive(Clone, Debug)]
pub struct Task {
    pub id: u64,
    pub kind: Kind,
    /// The titles it is about; for a move, the old one and the new one.
    pub titles: Vec<i64>,
    /// The name of the title, when there is one.
    pub name: String,
    pub done: usize,
    /// Why each one that failed did.
    pub failed: Vec<String>,
    pub finished: Option<Instant>,
    /// Put away by the reader. One that fails after that shows again.
    pub is_dismissed: bool,
}

impl Task {
    pub fn total(&self) -> usize {
        match self.kind {
            Kind::Refresh => self.titles.len(),
            Kind::Move | Kind::Look => 1,
        }
    }

    pub fn is_running(&self) -> bool {
        self.finished.is_none()
    }

    fn is_kept(&self, now: Instant) -> bool {
        self.finished.is_none_or(|at| now - at < if self.failed.is_empty() { KEEP_DONE } else { KEEP_FAILED })
    }
}

#[derive(Default)]
pub struct Work {
    tasks: Mutex<Vec<Task>>,
    next: AtomicU64,
}

impl Work {
    /// What is running, and what finished a short while ago.
    pub fn shown(&self) -> Vec<Task> {
        let now = Instant::now();
        let mut tasks = self.tasks.locked();
        tasks.retain(|t| t.is_kept(now));
        tasks.clone()
    }

    /// The latest work of this kind about this title, running or finished a short while ago.
    pub fn about(&self, kind: Kind, title: i64) -> Option<Task> {
        self.shown().into_iter().rev().find(|t| t.kind == kind && t.titles.contains(&title))
    }

    fn step(&self, id: u64, result: Result<(), String>) {
        if let Some(task) = self.tasks.locked().iter_mut().find(|t| t.id == id) {
            task.done += 1;
            if let Err(cause) = result {
                task.failed.push(cause);
            }
        }
    }

    fn finish(&self, id: u64) {
        if let Some(task) = self.tasks.locked().iter_mut().find(|t| t.id == id) {
            task.finished = Some(Instant::now());
            task.is_dismissed &= task.failed.is_empty();
        }
    }

    /// Puts a line away. Its task goes on, and pages waiting for it still learn that it is done.
    pub fn dismiss(&self, id: u64) {
        if id == DOWNLOADS_LINE {
            DOWNLOADS_DISMISSED.store(true, Ordering::Relaxed);
        } else if let Some(task) = self.tasks.locked().iter_mut().find(|t| t.id == id) {
            task.is_dismissed = true;
        }
    }

    /// Starts work, or gives the same work already running, so a page opened twice asks once.
    pub fn start(app: &Arc<App>, kind: Kind, titles: Vec<i64>, name: String) -> u64 {
        let id = {
            let mut tasks = app.work.tasks.locked();
            if let Some(running) = tasks.iter().find(|t| t.is_running() && t.kind == kind && t.titles == titles) {
                return running.id;
            }
            let id = app.work.next.fetch_add(1, Ordering::Relaxed) + 1;
            tasks.push(Task { id, kind, titles: titles.clone(), name, done: 0, failed: vec![], finished: None, is_dismissed: false });
            id
        };
        let (app, language) = (app.clone(), crate::i18n::current().code);
        tokio::spawn(crate::i18n::within(language, async move {
            run(&app, id, kind, titles).await;
            app.forget();
            app.updates.forget();
            app.work.finish(id);
        }));
        id
    }
}

async fn run(app: &Arc<App>, id: u64, kind: Kind, titles: Vec<i64>) {
    match kind {
        Kind::Refresh => {
            let turns = Arc::new(tokio::sync::Semaphore::new(AT_ONCE));
            let mut asks = tokio::task::JoinSet::new();
            for title in titles {
                let (app, turns) = (app.clone(), turns.clone());
                asks.spawn(crate::i18n::within(crate::i18n::current().code, async move {
                    let _turn = turns.acquire().await.map_err(|e| e.to_string());
                    let result = app.api.refresh(title).await;
                    app.work.step(id, result);
                }));
            }
            while asks.join_next().await.is_some() {}
        }
        Kind::Move => {
            let result = match titles[..] {
                [from, to] => match crate::pages::moving::move_pair(app, from, to, true).await {
                    Ok((_, to)) if to.chapters.nodes.is_empty() => Err(tr!("moving-no-chapters-short")),
                    Ok((from, to)) => crate::migrate::run(&app.api, &from, &to).await,
                    Err(cause) => Err(cause),
                },
                _ => Err("a move needs two titles".into()),
            };
            app.work.step(id, result);
        }
        Kind::Look => {
            let result = match tokio::time::timeout(LOOK_LIMIT, app.source_updates.look(app)).await {
                Ok(result) => result,
                Err(_) => Err(tr!("sources-look-timeout")),
            };
            app.work.step(id, result);
        }
    }
}

/// One piece of work as the menu shows it.
#[derive(Serialize, Clone)]
pub struct Line {
    pub id: u64,
    pub text: String,
    pub done: usize,
    pub total: usize,
    pub running: bool,
    pub failed: bool,
    /// The titles it is about, for a page of one of them to load again once it is done.
    pub titles: Vec<i64>,
    /// Where to see more, for downloads.
    pub link: Option<&'static str>,
    /// Put away: in the page for what waits for it, but not in sight.
    pub is_dismissed: bool,
}

/// The id of its line; tasks count from 1.
const DOWNLOADS_LINE: u64 = 0;
/// Put away, until chapters are queued again after the queue was empty.
static DOWNLOADS_DISMISSED: AtomicBool = AtomicBool::new(false);
/// Downloads as one line of work: how many of the chapters queued since the queue was last empty
/// are done, and for a while after, that they are. (most queued, waiting now, when it emptied)
static DOWNLOADS: Mutex<(usize, usize, Option<Instant>)> = Mutex::new((0, 0, None));

/// `waiting`: chapters in the queue, or None when Suwayomi did not say in time; then the line
/// stays as it was.
pub fn download_line(waiting: Option<usize>) -> Option<Line> {
    let mut seen = DOWNLOADS.locked();
    let (most, last, finished) = &mut *seen;
    let waiting = waiting.unwrap_or(*last);
    *last = waiting;
    let line = |text: String, done: usize, total: usize, running: bool| Line {
        id: DOWNLOADS_LINE,
        text,
        done,
        total,
        running,
        failed: false,
        titles: vec![],
        link: Some("/downloads"),
        is_dismissed: DOWNLOADS_DISMISSED.load(Ordering::Relaxed),
    };
    if waiting > 0 {
        if *most == 0 {
            DOWNLOADS_DISMISSED.store(false, Ordering::Relaxed);
        }
        *most = (*most).max(waiting);
        *finished = None;
        return Some(line(tr!("work-downloading", done = *most - waiting, total = *most), *most - waiting, *most, true));
    }
    if *most > 0 {
        *finished = Some(Instant::now());
        *most = 0;
    }
    finished.filter(|at| at.elapsed() < KEEP_DONE).map(|_| line(tr!("work-downloaded"), 1, 1, false))
}

/// The work in sight, without names or titles out of sight.
pub fn lines(work: &Work, privacy: &crate::privacy::Privacy) -> Vec<Line> {
    // Everything that runs, and the two last to finish, so a phone's line stays small.
    let shown = work.shown();
    let finished: Vec<u64> = shown.iter().rev().filter(|t| !t.is_running() && !t.is_dismissed).take(FINISHED_SHOWN).map(|t| t.id).collect();
    shown
        .iter()
        .filter(|t| t.is_running() || t.is_dismissed || finished.contains(&t.id))
        .map(|task| {
            let hidden = task.titles.iter().any(|t| privacy.hides(*t));
            Line {
                id: task.id,
                text: describe(task, (!hidden).then_some(task.name.as_str())),
                done: task.done,
                total: task.total(),
                running: task.is_running(),
                failed: !task.failed.is_empty(),
                titles: if hidden { vec![] } else { task.titles.clone() },
                link: None,
                is_dismissed: task.is_dismissed,
            }
        })
        .collect()
}

/// What the menu says about one piece of work, in the reader's language. `name` is left out for a
/// title out of sight.
pub fn describe(task: &Task, name: Option<&str>) -> String {
    let (done, total, failed) = (task.done, task.total(), task.failed.len());
    let name = name.filter(|n| !n.is_empty());
    // In words, as sources report in code.
    let why = task.failed.first().map(|cause| crate::failure::said(cause)).unwrap_or_default();
    match (task.kind, task.is_running()) {
        (Kind::Refresh, true) if total == 1 => match name {
            Some(name) => tr!("work-refreshing-one", title = name),
            None => tr!("work-refreshing", done = done, total = total),
        },
        (Kind::Refresh, true) => tr!("work-refreshing", done = done, total = total),
        (Kind::Refresh, false) if failed == 0 => tr!("work-refreshed", count = total),
        (Kind::Refresh, false) if total == 1 => match name {
            Some(name) => tr!("work-refresh-failed-named", title = name, reason = why),
            None => tr!("work-refresh-failed-one", reason = why),
        },
        (Kind::Refresh, false) => tr!("work-refresh-failed", count = failed, total = total, reason = why),
        (Kind::Move, true) => match name {
            Some(name) => tr!("work-moving", title = name),
            None => tr!("work-moving-a-title"),
        },
        (Kind::Move, false) if failed == 0 => tr!("work-moved"),
        (Kind::Move, false) => tr!("work-move-failed", reason = why),
        (Kind::Look, true) => tr!("work-looking"),
        (Kind::Look, false) if failed == 0 => tr!("work-looked"),
        (Kind::Look, false) => tr!("work-look-failed", reason = why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finished_work_stays_a_while_and_failures_longer() {
        let now = Instant::now();
        let task = |failed: Vec<String>, ago: u64| Task {
            id: 1,
            kind: Kind::Refresh,
            titles: vec![1, 2],
            name: String::new(),
            done: 2,
            failed,
            finished: now.checked_sub(Duration::from_secs(ago)),
            is_dismissed: false,
        };
        assert!(task(vec![], 10).is_kept(now));
        assert!(!task(vec![], 40).is_kept(now));
        assert!(task(vec!["no answer".into()], 40).is_kept(now));
        assert!(!task(vec!["no answer".into()], 400).is_kept(now));
        assert_eq!(task(vec![], 0).total(), 2);
    }
}
