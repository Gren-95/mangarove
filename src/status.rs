//! Whether each source still answers. Now and then every source is asked for the first page of
//! its popular list, as opening it does, so a broken one shows before a title fails to open.
//! One source at a time, with a time limit: sources behind a browser check go through a solver
//! that must not be flooded.
use crate::app::App;
use crate::browse::{Listed, Request};
use crate::locked::Locked;
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

/// Longer than this to answer counts as slow.
pub const SLOW: Duration = Duration::from_secs(10);
/// A source that has not answered by then has failed.
const LIMIT: Duration = Duration::from_secs(30);
/// Between two sources.
const PAUSE: Duration = Duration::from_secs(5);
/// The first round after the server starts, so the dots are not grey for long.
const FIRST_ROUND: Duration = Duration::from_secs(120);
/// How long to wait for Suwayomi to finish a check for new chapters, or extension updates.
const WAIT_AT_MOST: Duration = Duration::from_secs(15 * 60);
pub const EVERY_CHOICES: [u32; 5] = [0, 1, 3, 6, 24];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Health {
    #[default]
    Unknown,
    Answering,
    Slow,
    /// It failed once: one bad answer does not make a source red.
    Unsure,
    Failing,
}

#[derive(Clone, Debug, Default)]
pub struct Status {
    pub health: Health,
    /// When it was last asked (seconds).
    pub checked: Option<i64>,
    pub took: Option<Duration>,
    pub error: Option<String>,
    failures: u32,
}

impl Status {
    /// The state after one more answer, or a failure.
    fn after(&self, result: Result<Duration, String>) -> Status {
        let checked = Some(jiff::Timestamp::now().as_second());
        match result {
            Ok(took) => Status {
                health: if took > SLOW { Health::Slow } else { Health::Answering },
                checked,
                took: Some(took),
                error: None,
                failures: 0,
            },
            Err(cause) => {
                let failures = self.failures + 1;
                let health = if failures >= 2 { Health::Failing } else { Health::Unsure };
                Status { health, checked, took: None, error: Some(crate::failure::short(&cause)), failures }
            }
        }
    }
}

#[derive(Default)]
pub struct Statuses {
    map: Mutex<HashMap<String, Status>>,
    running: AtomicBool,
}

impl Statuses {
    pub fn of(&self, source: &str) -> Status {
        self.map.locked().get(source).cloned().unwrap_or_default()
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Keeps the answer. True when the source has just started failing.
    fn record(&self, source: &str, result: Result<Duration, String>) -> bool {
        let mut map = self.map.locked();
        let before = map.get(source).cloned().unwrap_or_default();
        let next = before.after(result);
        let starts_failing = before.health != Health::Failing && next.health == Health::Failing;
        map.insert(source.to_string(), next);
        starts_failing
    }

    /// Checks every source, or only one, in the background. Nothing happens if a round runs.
    pub fn start(app: Arc<App>, only: Option<String>) {
        if app.source_status.running.swap(true, Ordering::SeqCst) {
            return;
        }
        tokio::spawn(async move {
            // What it tells webhooks is in the language of messages.
            let language = app.automation.config().await.language;
            if let Err(cause) = crate::i18n::within(&language, round(&app, only.as_deref())).await {
                eprintln!("source status: {cause}");
            }
            app.source_status.running.store(false, Ordering::SeqCst);
        });
    }

    /// Runs a round as often as the automation settings say.
    pub async fn watch(app: Arc<App>) {
        tokio::time::sleep(FIRST_ROUND).await;
        loop {
            let hours = app.automation.config().await.source_checks;
            if hours > 0 {
                Statuses::start(app.clone(), None);
            }
            tokio::time::sleep(Duration::from_secs(u64::from(hours.max(1)) * 3600)).await;
        }
    }
}

async fn round(app: &App, only: Option<&str>) -> Result<(), String> {
    let sources = app.source_list().await?;
    for (i, source) in sources.iter().filter(|s| only.is_none_or(|id| id == s.id)).enumerate() {
        if i > 0 {
            tokio::time::sleep(PAUSE).await;
        }
        wait_until_free(app).await?;
        let request =
            Request { source: source.id.clone(), listed: Listed::Popular, search: String::new(), filters: Default::default(), page: 1 };
        let started = Instant::now();
        let result = match tokio::time::timeout(LIMIT, app.api.browse(&request)).await {
            Ok(Ok(_)) => Ok(started.elapsed()),
            Ok(Err(cause)) => Err(cause),
            Err(_) => Err(tr!("message-source-no-answer", seconds = LIMIT.as_secs())),
        };
        let why = result.as_ref().err().map(|e| crate::failure::short(e));
        if app.source_status.record(&source.id, result) {
            let event = crate::webhooks::Event::new(
                "failing",
                tr!("message-source-failing", source = &source.display_name, why = why.unwrap_or_default()),
            )
            .with(serde_json::json!({ "source": { "id": source.id, "name": source.display_name } }));
            app.emit(event).await;
        }
    }
    Ok(())
}

/// Never while Suwayomi checks for new chapters, or while extensions are updated.
async fn wait_until_free(app: &App) -> Result<(), String> {
    let started = Instant::now();
    loop {
        if !app.api.check().await?.is_running && !app.source_updates.is_busy() {
            return Ok(());
        }
        if started.elapsed() > WAIT_AT_MOST {
            return Err("Suwayomi stayed busy".into());
        }
        tokio::time::sleep(PAUSE).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_failure_is_unsure_two_are_failing_and_an_answer_clears_them() {
        let start = Status::default();
        let fast = start.after(Ok(Duration::from_secs(1)));
        assert_eq!(fast.health, Health::Answering);
        assert_eq!(start.after(Ok(Duration::from_secs(12))).health, Health::Slow);
        let once = fast.after(Err("timeout".into()));
        assert_eq!(once.health, Health::Unsure);
        let twice = once.after(Err("timeout".into()));
        assert_eq!((twice.health, twice.error.as_deref()), (Health::Failing, Some("timeout")));
        assert_eq!(twice.after(Ok(Duration::from_secs(2))).health, Health::Answering);
    }
}
