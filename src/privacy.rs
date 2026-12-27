//! Private categories, for a shared screen or when someone else takes a look: their titles stay
//! out of every page, list, feed and message until they are shown again. This keeps things out of
//! sight and is no protection: Suwayomi itself shows everything.
//!
//! Showing them sets a cookie with an end time, signed with a key only this server knows. A PIN
//! can be asked for first; it is kept in Suwayomi, salted and hashed.
use crate::locked::Locked;
use crate::suwayomi::{Card, Category, Res, Suwayomi};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;

/// Marks a category as private, in its metadata.
pub const PRIVATE_META: &str = "mangarove_private";
/// The PIN, as `salt:hash`, in Suwayomi's global metadata.
pub const PIN_META: &str = "mangarove_pin";
/// Holds `end.signature` while private titles are shown.
pub const SHOWN_COOKIE: &str = "mangarove_shown";
/// How long they may be shown, in minutes; 0 is "this visit", which still ends after `VISIT`.
pub const DURATIONS: [i64; 3] = [0, 15, 60];
const VISIT: i64 = 12 * 3600;
const PIN_ROUNDS: u32 = 50_000;
pub const LONGEST_PIN: usize = 32;
/// Wrong PINs allowed in `TRY_WINDOW` seconds.
const MOST_TRIES: usize = 5;
const TRY_WINDOW: i64 = 900;

pub fn is_private(category: &Category) -> bool {
    category.meta.iter().any(|m| m.key == PRIVATE_META && m.value == "1")
}

/// What is out of sight for one request.
#[derive(Default, Clone, Debug)]
pub struct Privacy {
    pub categories: HashSet<i64>,
    pub titles: HashSet<i64>,
    pub is_shown: bool,
    pub has_pin: bool,
}

impl Privacy {
    pub fn of(cards: &[Card], categories: &[Category], is_shown: bool, has_pin: bool) -> Self {
        let private: HashSet<i64> = categories.iter().filter(|c| is_private(c)).map(|c| c.id).collect();
        let titles = cards.iter().filter(|card| card.categories.nodes.iter().any(|c| private.contains(&c.id))).map(|c| c.id).collect();
        Self { categories: private, titles, is_shown, has_pin }
    }

    /// There are private categories, shown or not.
    pub fn exists(&self) -> bool {
        !self.categories.is_empty()
    }

    /// Tells web/sw.js, which keeps copies of pages, when what is private changed: "shown" while
    /// private titles are on the pages, and nothing without any.
    pub fn mark(&self) -> String {
        if !self.exists() {
            return String::new();
        }
        if self.is_shown {
            return "shown".into();
        }
        let sorted = |ids: &HashSet<i64>| {
            let mut ids: Vec<i64> = ids.iter().copied().collect();
            ids.sort_unstable();
            ids
        };
        let digest = Sha256::digest(format!("{:?}{:?}", sorted(&self.categories), sorted(&self.titles)));
        digest.iter().take(8).map(|byte| format!("{byte:02x}")).collect()
    }

    pub fn hides(&self, title: i64) -> bool {
        !self.is_shown && self.titles.contains(&title)
    }

    pub fn hides_category(&self, id: i64) -> bool {
        !self.is_shown && self.categories.contains(&id)
    }

    pub fn cards(&self, mut cards: Vec<Card>) -> Vec<Card> {
        cards.retain(|card| !self.hides(card.id));
        cards
    }

    pub fn categories(&self, mut categories: Vec<Category>) -> Vec<Category> {
        categories.retain(|c| !self.hides_category(c.id));
        categories
    }
}

/// The server's side of showing private titles: the signing key, the PIN and wrong tries.
pub struct Keeper {
    key: [u8; 32],
    /// The stored PIN, once read: `Some(None)` when there is none.
    pin: Mutex<Option<Option<String>>>,
    failures: Mutex<Vec<i64>>,
}

impl Keeper {
    /// Reads the key from `file`, or makes one. Without a key nothing can be shown.
    pub fn new(file: PathBuf) -> Self {
        let key = std::fs::read(&file).ok().filter(|k| k.len() == 32).or_else(|| {
            let mut bytes = vec![0u8; 32];
            use std::io::Read;
            std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes)).ok()?;
            crate::store::write_bytes(&file, &bytes).map_err(|e| eprintln!("privacy key: {e}")).ok()?;
            Some(bytes)
        });
        let key = key.and_then(|k| k.try_into().ok()).unwrap_or([0; 32]);
        Self { key, pin: Mutex::new(None), failures: Mutex::new(Vec::new()) }
    }

    fn can_sign(&self) -> bool {
        self.key != [0; 32]
    }

    /// The cookie value that shows private titles until `end`.
    pub fn token(&self, end: i64) -> String {
        format!("{end}.{}", hex(&hmac(&self.key, end.to_string().as_bytes())))
    }

    /// Whether the cookie value is one this server made, and has not ended.
    pub fn is_shown(&self, token: Option<&str>, now: i64) -> bool {
        let Some((end, _)) = token.and_then(|t| t.split_once('.')) else { return false };
        let Ok(end) = end.parse::<i64>() else { return false };
        self.can_sign() && end > now && same(token.unwrap_or(""), &self.token(end))
    }

    /// The cookie for showing private titles for these minutes; 0 for this visit.
    /// `secure` when the browser came over HTTPS: the cookie then never travels without it.
    pub fn cookie(&self, minutes: i64, now: i64, secure: bool) -> String {
        let end = now + if minutes > 0 { minutes * 60 } else { VISIT };
        let age = if minutes > 0 { format!("; Max-Age={}", minutes * 60) } else { String::new() };
        format!("{SHOWN_COOKIE}={}; Path=/; SameSite=Lax; HttpOnly{age}{}", self.token(end), if secure { "; Secure" } else { "" })
    }

    pub fn hidden_cookie() -> String {
        format!("{SHOWN_COOKIE}=; Path=/; Max-Age=0; SameSite=Lax; HttpOnly")
    }

    pub async fn pin(&self, api: &Suwayomi) -> Res<Option<String>> {
        if let Some(known) = self.pin.locked().clone() {
            return Ok(known);
        }
        let stored = api.global_meta(PIN_META).await?.filter(|v| !v.is_empty());
        *self.pin.locked() = Some(stored.clone());
        Ok(stored)
    }

    /// A new PIN, or none when empty.
    pub async fn set_pin(&self, api: &Suwayomi, pin: &str) -> Res<()> {
        let value = if pin.is_empty() { String::new() } else { stored_pin(pin, &salt()?) };
        api.set_global_meta(PIN_META, &value).await?;
        *self.pin.locked() = Some(Some(value).filter(|v| !v.is_empty()));
        Ok(())
    }

    /// Too many wrong PINs lately.
    /// Whether the PIN is right, or None while resting after too many wrong ones. The count is
    /// held while comparing, so tries sent side by side cannot pass the limit together.
    pub fn try_pin(&self, now: i64, stored: &str, given: &str) -> Option<bool> {
        let mut failures = self.failures.locked();
        failures.retain(|at| now - at < TRY_WINDOW);
        if failures.len() >= MOST_TRIES {
            return None;
        }
        let right = pin_matches(stored, given);
        if !right {
            failures.push(now);
        }
        Some(right)
    }
}

fn salt() -> Res<String> {
    let mut bytes = [0u8; 16];
    use std::io::Read;
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes)).map_err(|e| e.to_string())?;
    Ok(hex(&bytes))
}

fn stored_pin(pin: &str, salt: &str) -> String {
    let mut hash = Sha256::digest(format!("{salt}:{pin}").as_bytes());
    for _ in 0..PIN_ROUNDS {
        hash = Sha256::digest(hash);
    }
    format!("{salt}:{}", hex(&hash))
}

/// Whether `given` is the PIN stored as `stored`.
pub fn pin_matches(stored: &str, given: &str) -> bool {
    let Some((salt, _)) = stored.split_once(':') else { return false };
    same(stored, &stored_pin(given, salt))
}

/// Compared in constant time.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// HMAC-SHA256, as in RFC 2104.
pub fn hmac(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > block.len() {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let inner: Vec<u8> = block.iter().map(|b| b ^ 0x36).chain(message.iter().copied()).collect();
    let outer: Vec<u8> = block.iter().map(|b| b ^ 0x5c).chain(Sha256::digest(&inner)).collect();
    Sha256::digest(&outer).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG_KEY_MAC: &str = "246744db1b92fde5a79e3f247a79cda0568f4bf337d5b4c24a5e8cfa1969b8fd";

    fn keeper() -> Keeper {
        Keeper { key: [7; 32], pin: Mutex::new(None), failures: Mutex::new(Vec::new()) }
    }

    #[test]
    fn hmac_matches_the_published_example() {
        // The same as Python's hmac module gives for this key and message.
        let mac = hmac(&[0x0b; 32], b"Hi There");
        assert_eq!(hex(&mac), "198a607eb44bfbc69903a0f1cf2bbdc5ba0aa3f3d9ae3c1c7a3b1696a0b68cf7");
        // A key longer than a block is hashed first.
        assert_eq!(hex(&hmac(&[b'k'; 100], b"1700000000.{}")), LONG_KEY_MAC);
    }

    #[test]
    fn only_its_own_unexpired_tokens_show() {
        let keeper = keeper();
        let token = keeper.token(2000);
        assert!(keeper.is_shown(Some(&token), 1000));
        assert!(!keeper.is_shown(Some(&token), 2000));
        assert!(!keeper.is_shown(Some(&token.replace("2000.", "9000.")), 1000));
        assert!(!keeper.is_shown(Some("9999999999.00"), 1000));
        assert!(!keeper.is_shown(None, 1000));
        let other = Keeper { key: [8; 32], ..keeper };
        assert!(!other.is_shown(Some(&token), 1000));
    }

    #[test]
    fn a_pin_is_checked_against_its_salted_hash() {
        let stored = stored_pin("2468", "abc");
        assert!(pin_matches(&stored, "2468"));
        assert!(!pin_matches(&stored, "2469"));
        assert!(!pin_matches("junk", "2468"));
        assert_ne!(stored_pin("2468", "abd"), stored);
    }

    #[test]
    fn wrong_pins_are_limited() {
        let keeper = keeper();
        let stored = stored_pin("2468", "abc");
        for _ in 0..MOST_TRIES {
            assert_eq!(keeper.try_pin(100, &stored, "1111"), Some(false));
        }
        assert_eq!(keeper.try_pin(100, &stored, "2468"), None, "resting, even for the right one");
        assert_eq!(keeper.try_pin(100 + TRY_WINDOW, &stored, "2468"), Some(true));
    }

    #[test]
    fn this_visit_has_no_max_age_and_minutes_do() {
        let keeper = keeper();
        assert!(!keeper.cookie(0, 0, false).contains("Max-Age"));
        assert!(keeper.cookie(15, 0, false).contains("Max-Age=900") && !keeper.cookie(15, 0, false).contains("Secure"));
        assert!(keeper.cookie(15, 0, true).ends_with("; Secure"));
    }
}
