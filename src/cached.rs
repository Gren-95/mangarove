//! A value kept in memory so pages do not wait for Suwayomi. An old value is still shown
//! while a fresh one is fetched in the background.
use crate::suwayomi::{Res, Suwayomi};
use std::{
    future::Future,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const FRESH: Duration = Duration::from_secs(20);

struct State<T> {
    value: Option<(Instant, T)>,
    /// Goes up on every change, so a fetch that started earlier cannot bring old data back.
    version: u64,
    /// The value is older than a change made here: good enough for side information only.
    is_stale: bool,
}

pub struct Cached<T> {
    state: Arc<Mutex<State<T>>>,
}

impl<T: Clone + Send + 'static> Cached<T> {
    pub fn new() -> Self {
        Self { state: Arc::new(Mutex::new(State { value: None, version: 0, is_stale: false })) }
    }

    pub async fn get<F, Fut>(&self, api: &Suwayomi, fetch: F) -> Res<T>
    where
        F: FnOnce(Suwayomi) -> Fut,
        Fut: Future<Output = Res<T>> + Send + 'static,
    {
        let (known, version) = {
            let state = self.state.lock().unwrap();
            (state.value.clone().filter(|_| !state.is_stale), state.version)
        };
        let (state, job) = (self.state.clone(), fetch(api.clone()));
        let refresh = async move {
            let value = job.await?;
            let mut state = state.lock().unwrap();
            if state.version == version {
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
        self.state.lock().unwrap().value.as_ref().map(|(_, value)| value.clone())
    }

    /// Applies a change made here without fetching everything again.
    pub fn edit(&self, change: impl FnOnce(&mut T)) {
        let mut state = self.state.lock().unwrap();
        state.version += 1;
        if let Some((_, value)) = &mut state.value {
            change(value);
        }
    }

    /// After a change made here: the next visit must show it.
    pub fn forget(&self) {
        let mut state = self.state.lock().unwrap();
        state.is_stale = true;
        state.version += 1;
    }
}

#[cfg(test)]
mod tests {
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
