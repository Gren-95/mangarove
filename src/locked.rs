//! Locks that keep working after a panic.
use std::sync::{Mutex, MutexGuard, PoisonError};

/// `lock()` fails only when another thread panicked while it held the lock. What Mangarove keeps
/// behind its locks are caches, queues and what it last saw, so it carries on with them as they are
/// rather than failing every request that touches them from then on.
pub trait Locked<T> {
    fn locked(&self) -> MutexGuard<'_, T>;
}

impl<T> Locked<T> for Mutex<T> {
    fn locked(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn a_panic_while_locked_does_not_stop_the_next_one() {
        let shared = Arc::new(Mutex::new(vec![1]));
        let other = shared.clone();
        let _ = std::thread::spawn(move || {
            let mut list = other.lock().unwrap();
            list.push(2);
            panic!("while locked");
        })
        .join();
        assert!(shared.lock().is_err(), "the lock is poisoned");
        assert_eq!(*shared.locked(), vec![1, 2]);
    }
}
