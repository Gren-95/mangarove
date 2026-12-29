//! A value kept in memory so pages do not wait for Suwayomi. An old value is still shown
//! while a fresh one is fetched in the background.
use crate::locked::Locked;
use crate::suwayomi::{Res, Suwayomi};
use std::{
    future::Future,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const FRESH: Duration = Duration::from_secs(20);
/// How old a value may be that is only glanced at (`Cached::glance`).
const GLANCE: Duration = Duration::from_secs(300);

struct State<T> {
    value: Option<(Instant, T)>,
    /// Goes up on every change, so a fetch that started earlier cannot bring old data back.
    version: u64,
    /// The value is older than a change made here: good enough for side information only.
    is_stale: bool,
    /// Times a fetch brought something else than was known: a change made elsewhere, such as
    /// a download Suwayomi finished. Counted with `digest`, if given.
    seen_changes: u64,
    /// When a glance last asked for news.
    asked: Option<Instant>,
}

pub struct Cached<T> {
    state: Arc<Mutex<State<T>>>,
    /// What of the value matters to pages, in short: a fetch that gives another counts as a change.
    digest: Option<fn(&T) -> u64>,
}

impl<T: Clone + Send + 'static> Cached<T> {
    pub fn new() -> Self {
        Self { state: Arc::new(Mutex::new(State { value: None, version: 0, is_stale: false, seen_changes: 0, asked: None })), digest: None }
    }

    /// One whose changes from elsewhere are counted too (`version`), by what `digest` gives.
    pub fn watching(digest: fn(&T) -> u64) -> Self {
        Self { digest: Some(digest), ..Self::new() }
    }

    pub async fn get<F, Fut>(&self, api: &Suwayomi, fetch: F) -> Res<T>
    where
        F: FnOnce(Suwayomi) -> Fut,
        Fut: Future<Output = Res<T>> + Send + 'static,
    {
        let (known, version) = {
            let state = self.state.locked();
            (state.value.clone().filter(|_| !state.is_stale), state.version)
        };
        let (state, job, digest) = (self.state.clone(), fetch(api.clone()), self.digest);
        let refresh = async move {
            let value = job.await?;
            let mut state = state.locked();
            if state.version == version {
                if let (Some(digest), Some((_, old))) = (digest, &state.value)
                    && digest(old) != digest(&value)
                {
                    state.seen_changes += 1;
                }
                state.value = Some((Instant::now(), value.clone()));
                state.is_stale = false;
            }
            Ok(value)
        };
        match known {
            Some((at, value)) if at.elapsed() <= FRESH => Ok(value),
            Some((_, value)) => {
                tokio::spawn(refresh);
                Ok(value)
            }
            None => refresh.await,
        }
    }

    /// Whatever is known right now, without waiting.
    pub fn peek(&self) -> Option<T> {
        self.state.locked().value.as_ref().map(|(_, value)| value.clone())
    }

    /// Whatever is known right now, asking for news in the background when it is a while old: for
    /// side information on every page, which waits for nothing.
    pub fn glance<F, Fut>(&self, api: &Suwayomi, fetch: F) -> Option<T>
    where
        F: FnOnce(Suwayomi) -> Fut,
        Fut: Future<Output = Res<T>> + Send + 'static,
    {
        let mut state = self.state.locked();
        let patience = if state.is_stale { FRESH } else { GLANCE };
        let is_known_since = |at: Option<Instant>| at.is_some_and(|at| at.elapsed() < patience);
        let is_old = state.is_stale || !is_known_since(state.value.as_ref().map(|(at, _)| *at));
        if is_old && !is_known_since(state.asked) {
            state.asked = Some(Instant::now());
            let (kept, version, job) = (self.state.clone(), state.version, fetch(api.clone()));
            tokio::spawn(async move {
                let Ok(value) = job.await else { return };
                let mut state = kept.locked();
                if state.version == version {
                    state.value = Some((Instant::now(), value));
                    state.is_stale = false;
                }
            });
        }
        state.value.as_ref().map(|(_, value)| value.clone())
    }

    /// Applies a change made here without fetching everything again.
    pub fn edit(&self, change: impl FnOnce(&mut T)) {
        let mut state = self.state.locked();
        state.version += 1;
        if let Some((_, value)) = &mut state.value {
            change(value);
        }
    }

    /// Fetched again on the next visit, which still gets the value known now: for news that may
    /// have come (a check for new chapters is running), not for a change made here.
    pub fn expire(&self) {
        let mut state = self.state.locked();
        if let Some((at, _)) = &mut state.value {
            *at = Instant::now().checked_sub(FRESH * 2).unwrap_or(*at);
        }
    }

    /// How many times it was forgotten: it goes up with every change made here.
    pub fn version(&self) -> u64 {
        let state = self.state.locked();
        state.version + state.seen_changes
    }

    #[cfg(test)]
    fn expire_now_for_tests(&self) {
        if let Some((at, _)) = &mut self.state.locked().value {
            *at = Instant::now().checked_sub(FRESH * 2).unwrap_or(*at);
        }
    }

    /// After a change made here: the next visit must show it.
    pub fn forget(&self) {
        let mut state = self.state.locked();
        state.is_stale = true;
        state.version += 1;
    }
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn a_glance_waits_for_nothing_and_asks_once() {
        let cached = super::Cached::<i32>::new();
        let api = crate::suwayomi::Suwayomi::new(String::new(), None);
        assert_eq!(cached.glance(&api, |_| async { Ok(1) }), None);
        tokio::task::yield_now().await;
        assert_eq!(cached.glance(&api, |_| async { Ok(2) }), Some(1));
        tokio::task::yield_now().await;
        assert_eq!(cached.peek(), Some(1), "still new enough");
    }

    #[tokio::test]
    async fn a_fetch_that_brings_something_else_counts_as_a_change() {
        let cache: Cached<i32> = Cached::watching(|value| *value as u64);
        let api = Suwayomi::new(String::new(), None);
        cache.get(&api, |_| async { Ok(1) }).await.unwrap();
        let before = cache.version();
        cache.expire_now_for_tests();
        cache.get(&api, |_| async { Ok(1) }).await.unwrap();
        assert_eq!(cache.version(), before, "the same again is no change");
        cache.expire_now_for_tests();
        cache.get(&api, |_| async { Ok(2) }).await.unwrap();
        tokio::task::yield_now().await;
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert_eq!(cache.version(), before + 1);
    }

    use super::*;

    async fn get(cache: &Cached<i32>, fetched: i32) -> i32 {
        let api = Suwayomi::new(String::new(), None);
        cache.get(&api, |_| async move { Ok(fetched) }).await.unwrap()
    }

    #[tokio::test]
    async fn keeps_edits_and_fetches_again_only_when_told_to() {
        let cache = Cached::new();
        assert_eq!(get(&cache, 1).await, 1);
        cache.edit(|value| *value = 5);
        assert_eq!(get(&cache, 2).await, 5);
        cache.forget();
        assert_eq!(cache.peek(), Some(5));
        assert_eq!(get(&cache, 3).await, 3);
    }
}
