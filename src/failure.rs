//! Why a chapter does not open, told apart so the page can offer what helps.

/// Errors where Suwayomi itself did not answer start with this; the rest came from it or a source.
pub const UNREACHABLE: &str = "Suwayomi did not answer: ";

/// What a source said, without Suwayomi's wrapping and the Java stack trace that can follow.
pub fn short(cause: &str) -> String {
    let first = cause.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("");
    let plain = match first.split_once(") : ") {
        Some((wrapper, rest)) if wrapper.starts_with("Exception while fetching data") => rest,
        _ => first,
    };
    plain.chars().take(200).collect()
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
    "404", "not found", "refresh chapter list", "refresh the chapter list", "no pages", "page list is empty", "removed",
    "doesn't exist", "does not exist", "no longer available",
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
        match self {
            Self::SuwayomiDown => "Suwayomi did not answer",
            Self::SuwayomiLogin => "Suwayomi refused the login",
            Self::Unknown => "This chapter no longer exists",
            Self::GoneAtSource => "This chapter is gone at the source",
            Self::SourceFailed => "The source did not answer",
        }
    }

    pub fn advice(self) -> &'static str {
        match self {
            Self::SuwayomiDown => "Mangarove reads everything through Suwayomi, which may be restarting. Try again in a moment.",
            Self::SuwayomiLogin => "Suwayomi asks for a login, and did not accept the one Mangarove has. Check SUWAYOMI_AUTH, SUWAYOMI_USER and SUWAYOMI_PASSWORD on the server, then restart Mangarove.",
            Self::Unknown => "The chapter list of this title changed since this link was made. Open the title to find the chapter again.",
            Self::GoneAtSource => "The source removed or renumbered it. Refreshing the chapter list usually finds it again, under a new number.",
            Self::SourceFailed => "The site may be down, slow, or have changed. Try again later, or move the title to another source.",
        }
    }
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
