//! Why a chapter does not open, told apart so the page can offer what helps, and the last errors
//! for the maintenance page.
use crate::locked::Locked;
use std::{collections::VecDeque, sync::Mutex};

/// Errors where Suwayomi itself did not answer start with this; the rest came from it or a source.
pub const UNREACHABLE: &str = "Suwayomi did not answer: "; // not text

/// What a source said, without Suwayomi's wrapping and the Java stack trace that can follow.
pub fn short(cause: &str) -> String {
    let first = cause.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("");
    let plain = match first.split_once(") : ") {
        Some((wrapper, rest)) if wrapper.starts_with("Exception while fetching data") => rest, // not text
        _ => first,
    };
    plain.chars().take(200).collect()
}

/// One error kept for the maintenance page, already without addresses or secrets.
#[derive(Clone, Debug, PartialEq)]
pub struct Noted {
    /// Seconds, when it last happened.
    pub at: i64,
    /// Where it came from: Suwayomi, a page, an action.
    pub place: &'static str,
    pub text: String,
    /// The same error right after itself is counted, not listed again.
    pub times: u32,
}

/// The errors kept since the start, newest last. Only in memory: a restart starts afresh.
static NOTED: Mutex<VecDeque<Noted>> = Mutex::new(VecDeque::new());
const NOTED_MOST: usize = 30;

/// Keeps an error for the maintenance page.
pub fn remember(place: &'static str, cause: &str) {
    let text = scrub(&short(cause));
    if text.is_empty() {
        return;
    }
    let at = jiff::Timestamp::now().as_second();
    let mut noted = NOTED.locked();
    // A page that fails because Suwayomi failed tells of the same error twice.
    if let Some(last) = noted.back_mut().filter(|last| last.text == text) {
        last.at = at;
        last.times += 1;
        return;
    }
    if noted.len() == NOTED_MOST {
        noted.pop_front();
    }
    noted.push_back(Noted { at, place, text, times: 1 });
}

/// The errors kept, newest first.
pub fn noted() -> Vec<Noted> {
    NOTED.locked().iter().rev().cloned().collect()
}

/// Words after which a secret follows, compared without case.
const SECRET_NAMES: [&str; 8] = ["token", "key", "password", "passwd", "secret", "auth", "session", "cookie"];

/// The text without web addresses, IP addresses, tokens and keys, so the page can show it and a
/// screenshot of it can be shared.
pub fn scrub(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut hide_next = false;
    for word in text.split_whitespace() {
        let core = word.trim_matches(|c: char| "()[]{}<>,;\"'`".contains(c));
        let (start, end) = match word.find(core) {
            Some(i) if !core.is_empty() => (&word[..i], &word[i + core.len()..]),
            _ => ("", ""),
        };
        let lower = core.to_lowercase();
        let hidden = if hide_next {
            hide_next = false;
            Some("[hidden]".to_string())
        } else if core.contains("://") || is_address(core) {
            Some("[address]".to_string())
        } else if let Some((name, _)) = core.split_once(['=', ':']).filter(|(name, value)| !value.is_empty() && is_secret_name(name)) {
            // The name stays, with its = or :, so the error still says what was wrong.
            Some(format!("{}[hidden]", &core[..=name.len()]))
        } else if lower == "bearer" || lower == "basic" || (is_secret_name(core.trim_end_matches(':')) && core.ends_with(':')) {
            hide_next = true;
            None
        } else if looks_secret(core) {
            Some("[hidden]".to_string())
        } else {
            None
        };
        out.push(match hidden {
            Some(hidden) => format!("{start}{hidden}{end}"),
            None => word.to_string(),
        });
    }
    out.join(" ")
}

fn is_secret_name(name: &str) -> bool {
    let name = name.to_lowercase();
    // Also api_key, X-Auth-Token, accesstoken and the like.
    SECRET_NAMES.iter().any(|secret| name.ends_with(secret) && name.len() <= secret.len() + 8)
}

/// An IP address or a host with a port, such as 10.0.0.5, 10.0.0.5:4567 or suwayomi:4567.
fn is_address(word: &str) -> bool {
    let host = word
        .rsplit_once(':')
        .filter(|(_, port)| !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()))
        .map_or(word, |(host, _)| host);
    let parts: Vec<&str> = host.split('.').collect();
    let is_ipv4 = parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit()));
    let is_ipv6 = host.matches(':').count() >= 2 && host.chars().all(|c| c.is_ascii_hexdigit() || c == ':');
    let has_port = host.len() < word.len()
        && host.chars().any(|c| c.is_ascii_alphabetic() || c == '.')
        && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c));
    is_ipv4 || is_ipv6 || has_port
}

/// A long run of letters and digits mixed, as tokens and keys are; words and numbers are not.
fn looks_secret(word: &str) -> bool {
    let long = word.len() >= 20 && word.chars().all(|c| c.is_ascii_alphanumeric() || "-_.+/=".contains(c));
    long && word.chars().any(|c| c.is_ascii_digit()) && word.chars().any(|c| c.is_ascii_alphabetic())
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Why {
    /// Suwayomi is down or restarting: nothing else can be known.
    SuwayomiDown,
    /// Suwayomi asks for a login and refused the one Mangarove has.
    SuwayomiLogin,
    /// Suwayomi no longer knows the chapter, usually after the chapter list was refreshed.
    Unknown,
    /// The source removed or renumbered it: refreshing the chapter list helps.
    GoneAtSource,
    /// The source did not answer or failed: trying later, updating or moving the title helps.
    SourceFailed,
}

/// Words sources use when a chapter is not there any more. Compared without case.
const GONE: [&str; 10] = [
    "404",
    "not found",
    "refresh chapter list",
    "refresh the chapter list",
    "no pages",
    "page list is empty",
    "removed",
    "doesn't exist",
    "does not exist",
    "no longer available",
];

impl Why {
    pub fn of(cause: &str) -> Self {
        let lower = cause.to_lowercase();
        if cause.starts_with(UNREACHABLE) {
            Self::SuwayomiDown
        } else if cause.starts_with(crate::suwayomi::login::REFUSED) {
            Self::SuwayomiLogin
        } else if cause == "No such chapter" {
            Self::Unknown
        } else if GONE.iter().any(|words| lower.contains(words)) {
            Self::GoneAtSource
        } else {
            Self::SourceFailed
        }
    }

    pub fn title(self) -> &'static str {
        kept(match self {
            Self::SuwayomiDown => tr!("common-why-down"),
            Self::SuwayomiLogin => tr!("common-why-login"),
            Self::Unknown => tr!("common-why-unknown"),
            Self::GoneAtSource => tr!("common-why-gone"),
            Self::SourceFailed => tr!("common-why-source"),
        })
    }

    pub fn advice(self) -> &'static str {
        kept(match self {
            Self::SuwayomiDown => tr!("common-why-down-advice"),
            Self::SuwayomiLogin => tr!("common-why-login-advice"),
            Self::Unknown => tr!("common-why-unknown-advice"),
            Self::GoneAtSource => tr!("common-why-gone-advice"),
            Self::SourceFailed => tr!("common-why-source-advice"),
        })
    }
}

/// A text kept for as long as the server runs, so `title` and `advice` can stay `&'static str`.
/// Each text is kept once: a few per language.
fn kept(text: String) -> &'static str {
    static KEPT: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut all = KEPT.locked();
    if let Some(known) = all.iter().copied().find(|known| *known == text) {
        return known;
    }
    let text: &'static str = Box::leak(text.into_boxed_str());
    all.push(text);
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_what_the_source_said() {
        let raw = "Exception while fetching data (/fetchSourceManga) : HTTP error 404\n\neu.kanade.tachiyomi.network.HttpException: HTTP error 404\n\tat x.y(z)";
        assert_eq!(short(raw), "HTTP error 404");
        assert_eq!(short("Page list is empty"), "Page list is empty");
    }

    #[test]
    fn errors_lose_addresses_and_secrets() {
        assert_eq!(
            scrub("Suwayomi did not answer: error sending request for url (http://10.1.2.3:4567/api/graphql)"),
            "Suwayomi did not answer: error sending request for url ([address])"
        );
        assert_eq!(scrub("connect to 192.168.5.20:4567 failed"), "connect to [address] failed");
        assert_eq!(scrub("connect to suwayomi:4567 failed"), "connect to [address] failed");
        assert_eq!(scrub("refused token=abc123 and Bearer eyJhbGciOi.x"), "refused token=[hidden] and Bearer [hidden]");
        assert_eq!(scrub("feed key 3f9a8b7c6d5e4f3a2b1c0d9e8f7a6b5c"), "feed key [hidden]");
        assert_eq!(scrub("HTTP error 503 while refreshing 12"), "HTTP error 503 while refreshing 12");
        assert_eq!(
            scrub("Validation error (FieldUndefined@[createBackup]) : Field 'createBackup' in type 'Mutation' is undefined"),
            "Validation error (FieldUndefined@[createBackup]) : Field 'createBackup' in type 'Mutation' is undefined"
        );
    }

    #[test]
    fn the_same_error_twice_in_a_row_is_counted() {
        remember("Test", "first failure xyz");
        remember("Test", "first failure xyz");
        remember("Test", "second failure at http://example.org/a");
        let noted = noted();
        assert_eq!(noted[0].text, "second failure at [address]");
        assert_eq!((noted[1].text.as_str(), noted[1].times), ("first failure xyz", 2));
    }

    #[test]
    fn tells_the_causes_apart() {
        assert_eq!(Why::of(&format!("{UNREACHABLE}connection refused")), Why::SuwayomiDown);
        assert_eq!(Why::of("No such chapter"), Why::Unknown);
        assert_eq!(Why::of("HTTP error 404"), Why::GoneAtSource);
        assert_eq!(Why::of("Page list is empty"), Why::GoneAtSource);
        assert_eq!(Why::of("The source returned no pages"), Why::GoneAtSource);
        assert_eq!(Why::of("Refresh Chapter List"), Why::GoneAtSource);
        assert_eq!(Why::of("Exception while fetching data (/fetchChapterPages) : Refresh the chapter list\n\tat x"), Why::GoneAtSource);
        assert_eq!(Why::of("HTTP error 503"), Why::SourceFailed);
        assert_eq!(Why::of("timeout"), Why::SourceFailed);
    }
}
