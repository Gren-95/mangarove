//! Favourites: a mark on a title, kept by Mangarove among the title's metadata in Suwayomi, so every
//! device shares it while the title stays in its categories. Suwayomi and its other apps do not
//! show it. Off until chosen, in the setup walkthrough or in Settings.
use crate::suwayomi::Meta;
use std::sync::atomic::{AtomicBool, Ordering};

/// The metadata key of a favourite: "1".
pub const META: &str = "mangarove_favourite";

/// From the server's settings; read wherever titles are shown, so it is kept here rather than
/// passed through every page.
static ON: AtomicBool = AtomicBool::new(false);

pub fn set_on(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub fn is_on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Marked as a favourite, whether or not favourites are switched on.
pub fn is_marked(meta: &[Meta]) -> bool {
    meta.iter().any(|m| m.key == META && m.value == "1")
}

/// Shown as a favourite: marked, with favourites switched on.
pub fn shows(meta: &[Meta]) -> bool {
    is_on() && is_marked(meta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_favourite_is_a_mark_of_one() {
        let meta = |value: &str| vec![Meta { key: META.into(), value: value.into() }];
        assert!(is_marked(&meta("1")));
        assert!(!is_marked(&meta("")));
        assert!(!is_marked(&[]));
    }
}
