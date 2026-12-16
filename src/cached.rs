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
}

pub struct Cached<T> {
    state: Arc<Mutex<State<T>>>,
}

impl<T: Clone + Send + 'static> Cached<T> {
    pub fn new() -> Self {
        Self { state: Arc::new(Mutex::new(State { value: None, version: 0 })) }
    }

    pub async fn get<F, Fut>(&self, api: &Suwayomi, fetch: F) -> Res<T>
    where
        F: FnOnce(Suwayomi) -> Fut,
        Fut: Future<Output = Res<T>> + Send + 'static,
    {
        let (known, version) = {
            let state = self.state.lock().unwrap();
            (state.value.clone(), state.version)
        };
        let (state, job) = (self.state.clone(), fetch(api.clone()));
        let refresh = async move {
            let value = job.await?;
            let mut state = state.lock().unwrap();
            if state.version == version {
                state.value = Some((Instant::now(), value.clone()));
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

    /// After a change made here: the next visit must show it.
    pub fn forget(&self) {
        let mut state = self.state.lock().unwrap();
        state.value = None;
        state.version += 1;
    }
}
