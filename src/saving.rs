//! Progress that is still being saved. Lists wait for it briefly, so a page opened right after
//! leaving the reader already shows what was just read.
use std::{
    sync::atomic::{AtomicU64, AtomicUsize, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Notify;

/// The longest a page waits for progress to be saved.
pub const LIMIT: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Saving {
    count: AtomicUsize,
    done: Notify,
    /// When reading progress or chapters last changed (ms since 1970, the server's clock).
    changed: AtomicU64,
}

/// Now, in the unit of the page stamps (`data-made`).
pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

/// Held while one save runs.
pub struct Turn<'a>(&'a Saving);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.count.fetch_sub(1, Ordering::SeqCst);
        self.0.done.notify_waiters();
    }
}

impl Saving {
    pub fn start(&self) -> Turn<'_> {
        self.count.fetch_add(1, Ordering::SeqCst);
        Turn(self)
    }

    /// Something was saved: pages made before now are out of date.
    pub fn mark_changed(&self) {
        self.changed.fetch_max(now_ms(), Ordering::SeqCst);
    }

    /// Whether a page made at `made` (ms) misses a change. Waits for saves still running first.
    pub async fn is_stale(&self, made: u64) -> bool {
        self.settle(LIMIT).await;
        self.changed.load(Ordering::SeqCst) >= made
    }

    /// Returns once nothing is being saved, or after `limit`: a slow server must not hold pages up.
    pub async fn settle(&self, limit: Duration) {
        let deadline = tokio::time::Instant::now() + limit;
        loop {
            let notified = self.done.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.count.load(Ordering::SeqCst) == 0 {
                return;
            }
            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[tokio::test]
    async fn waits_for_saves_but_not_forever() {
        let saving = Arc::new(Saving::default());
        let started = tokio::time::Instant::now();
        saving.settle(LIMIT).await;
        assert!(started.elapsed() < Duration::from_millis(50));

        let other = saving.clone();
        let save = tokio::spawn(async move {
            let _turn = other.start();
            tokio::time::sleep(Duration::from_millis(150)).await;
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        let started = tokio::time::Instant::now();
        saving.settle(LIMIT).await;
        let waited = started.elapsed();
        assert!(waited >= Duration::from_millis(100) && waited < Duration::from_millis(400), "{waited:?}");
        save.await.unwrap();

        let made = now_ms();
        assert!(!saving.is_stale(made + 1).await);
        tokio::time::sleep(Duration::from_millis(2)).await;
        saving.mark_changed();
        assert!(saving.is_stale(made).await);
        assert!(!saving.is_stale(now_ms() + 1).await);

        let _stuck = saving.start();
        let started = tokio::time::Instant::now();
        saving.settle(Duration::from_millis(100)).await;
        assert!(started.elapsed() < Duration::from_millis(300));
    }
}
