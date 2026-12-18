//! Updating sources. Sources break when their site changes, and an update of the extension
//! usually fixes that. Suwayomi installs them; this keeps track and does it one at a time.
use crate::suwayomi::{Card, Res};
use crate::App;
use serde::Deserialize;
use std::{
    collections::HashMap,
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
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
        self.states.lock().unwrap().clone()
    }

    pub fn last_look(&self) -> Option<i64> {
        *self.last_look.lock().unwrap()
    }

    pub fn is_busy(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Asks the extension stores for new versions.
    pub async fn look(&self, app: &App) -> Res<()> {
        app.api.fetch_extensions().await?;
        *self.last_look.lock().unwrap() = Some(jiff::Timestamp::now().as_second());
        Ok(())
    }

    /// Updates these extensions one after another, in the background. A second call while one
    /// runs only adds to the list.
    pub fn start(app: Arc<App>, ids: Vec<String>) {
        {
            let mut states = app.source_updates.states.lock().unwrap();
            for id in &ids {
                states.insert(id.clone(), State::Waiting);
            }
        }
        if app.source_updates.running.swap(true, Ordering::SeqCst) {
            return;
        }
        tokio::spawn(async move {
            loop {
                let next = app.source_updates.states.lock().unwrap().iter().find(|(_, s)| **s == State::Waiting).map(|(id, _)| id.clone());
                let Some(id) = next else { break };
                app.source_updates.states.lock().unwrap().insert(id.clone(), State::Updating);
                let result = match wait_until_free(&app, &id).await {
                    Ok(()) => app.api.update_extensions(std::slice::from_ref(&id)).await,
                    Err(cause) => Err(cause),
                };
                let mut states = app.source_updates.states.lock().unwrap();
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
            app.filters.lock().unwrap().clear();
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
            return Err("Suwayomi stayed busy with this source; try again later".into());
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
}
