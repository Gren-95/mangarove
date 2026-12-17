//! Progress that is still being saved. Lists wait for it briefly, so a page opened right after
//! leaving the reader already shows what was just read.
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
use tokio::sync::Notify;

/// The longest a page waits for progress to be saved.
pub const LIMIT: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Saving {
    count: AtomicUsize,
    done: Notify,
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

        let _stuck = saving.start();
        let started = tokio::time::Instant::now();
        saving.settle(Duration::from_millis(100)).await;
        assert!(started.elapsed() < Duration::from_millis(300));
    }
}
