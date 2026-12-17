//! Settings of one device. They live in cookies, so the server sends pages that already match
//! them and nothing moves after loading.
use crate::library::View;
use axum::{extract::{FromRequestParts, Query}, http::request::Parts};
use std::convert::Infallible;

pub struct Setting {
    pub key: &'static str,
    pub label: &'static str,
    pub default: &'static str,
    /// Value and label.
    pub options: &'static [(&'static str, &'static str)],
    /// Shown in the reader's quick settings too.
    pub reader: bool,
}

pub const ALL: [Setting; 13] = [
    Setting {
        key: "theme", default: "system",
        label: "Theme",
        options: &[("system", "System"), ("light", "Light"), ("dark", "Dark"), ("black", "Black")], reader: false
    },
    Setting {
        key: "readerbg", default: "theme",
        label: "Background behind the pages",
        options: &[("theme", "As the theme"), ("black", "Black"), ("grey", "Grey"), ("white", "White")], reader: true
    },
    Setting {
        key: "quality", default: "original",
        label: "Image quality",
        options: &[("original", "Original"), ("medium", "Medium"), ("low", "Low")], reader: true
    },
    Setting {
        key: "width", default: "normal",
        label: "Page width on large screens",
        options: &[("narrow", "Narrow"), ("normal", "Normal"), ("wide", "Wide"), ("full", "Full")], reader: true
    },
    Setting { key: "gap", default: "none", label: "Gap between pages", options: &[("none", "None"), ("small", "Small"), ("large", "Large")], reader: true },
    Setting {
        key: "ahead", default: "early",
        label: "Load the next chapter",
        options: &[("early", "Early"), ("late", "Near the end")], reader: true
    },
    Setting { key: "bars", default: "hide", label: "Reader bars", options: &[("hide", "Hide while scrolling"), ("keep", "Always show")], reader: true },
    Setting { key: "covers", default: "medium", label: "Cover size", options: &[("small", "Small"), ("medium", "Medium"), ("large", "Large")], reader: false },
    Setting {
        key: "chapters", default: "new",
        label: "Chapter list of a title",
        options: &[("new", "Newest first"), ("old", "Oldest first")], reader: false
    },
    Setting {
        key: "speed", default: "4",
        label: "Scrolling by itself, screens a minute",
        options: &[("2", "2"), ("4", "4"), ("6", "6"), ("10", "10"), ("16", "16")], reader: true
    },
    Setting {
        key: "autostop", default: "never",
        label: "When scrolling by itself reaches the end of a chapter",
        options: &[("never", "Go on"), ("chapter", "Stop")], reader: true
    },
    Setting { key: "labels", default: "both", label: "Buttons", options: &[("both", "Icon and text"), ("icons", "Icon only")], reader: false },
    Setting { key: "progress", default: "off", label: "Progress bar in the reader", options: &[("off", "Off"), ("on", "On")], reader: true },
];

/// Places in the sidebar after the library, in their first order: key, label and address.
pub const PLACES: [(&str, &str, &str); 7] = [
    ("browse", "Browse", "/browse"),
    ("updates", "Updates", "/updates"),
    ("history", "History", "/history"),
    ("bookmarks", "Bookmarks", "/bookmarks"),
    ("downloads", "Downloads", "/downloads"),
    ("device", "On this device", "/offline"),
    ("categories", "Edit categories", "/categories"),
];

pub fn place(key: &str) -> Option<(&'static str, &'static str, &'static str)> {
    PLACES.iter().find(|(known, ..)| *known == key).copied()
}

/// Holds the order of `PLACES` and which are hidden: `updates.browse.-history`.
const SIDEBAR_COOKIE: &str = "mangarove_sidebar";
/// `closed` when the categories under Library are folded away.
const TREE_COOKIE: &str = "mangarove_tree";
/// The page the app opens on.
const START_COOKIE: &str = "mangarove_start";

/// Where the app opens: the library as it was last left, a category, or another place.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Start {
    #[default]
    Library,
    Category(i64),
    Place(&'static str),
}

/// Places that make sense to open on.
pub const START_PLACES: [&str; 5] = ["browse", "updates", "history", "bookmarks", "device"];

impl Start {
    fn parse(value: &str) -> Self {
        if let Some(id) = value.strip_prefix("cat-").and_then(|id| id.parse().ok()) {
            return Self::Category(id);
        }
        START_PLACES.iter().find(|place| **place == value).map_or(Self::Library, |place| Self::Place(place))
    }

    pub fn value(self) -> String {
        match self {
            Self::Library => "library".into(),
            Self::Category(id) => format!("cat-{id}"),
            Self::Place(place) => place.into(),
        }
    }
}

pub const COOKIE_PREFIX: &str = "mangarove_";
/// Cookies from before the rename to Mangarove. Still read, so nobody loses their settings.
const LEGACY_PREFIX: &str = "yomu_";

/// Holds the last library view: category, sorting and filters.
const LIBRARY_COOKIE: &str = "mangarove_library";

#[derive(Clone)]
pub struct Settings {
    /// The chosen value of each entry in `ALL`.
    chosen: [&'static str; ALL.len()],
    /// How the library was last looked at on this device.
    pub library: View,
    /// Keys of `PLACES` in sidebar order, and whether each is shown.
    pub sidebar: Vec<(&'static str, bool)>,
    /// The categories under Library are shown.
    pub tree_open: bool,
    pub start: Start,
}

/// The Set-Cookie value that remembers a library view. The search is left out: it is for once.
pub fn remember(view: &View) -> String {
    let address = view.with(|v| v.search.clear());
    let query = address.trim_start_matches("/?");
    format!("{LIBRARY_COOKIE}={query}; Path=/; Max-Age=31536000; SameSite=Lax; HttpOnly")
}

/// Removes the library cookie of the old name, which only the server can reach.
pub fn forget_legacy_library() -> String {
    format!("{LEGACY_PREFIX}library=; Path=/; Max-Age=0; SameSite=Lax; HttpOnly")
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            chosen: ALL.map(|setting| setting.default),
            library: View::default(),
            sidebar: PLACES.iter().map(|(key, ..)| (*key, true)).collect(),
            tree_open: true,
            start: Start::default(),
        }
    }
}

/// Known keys in the order given, each once; the ones left out follow, shown.
fn sidebar(value: &str) -> Vec<(&'static str, bool)> {
    let mut order: Vec<(&'static str, bool)> = Vec::new();
    for entry in value.split('.') {
        let (name, is_shown) = match entry.strip_prefix('-') { Some(name) => (name, false), None => (entry, true) };
        if let Some((key, ..)) = place(name) {
            if !order.iter().any(|(known, _)| *known == key) {
                order.push((key, is_shown));
            }
        }
    }
    for (key, ..) in PLACES {
        if !order.iter().any(|(known, _)| *known == key) {
            order.push((key, true));
        }
    }
    order
}

impl Settings {
    /// Unknown names and values are ignored: cookies can hold anything.
    fn from_cookies(header: &str) -> Self {
        let mut settings = Self::default();
        let pairs = header.split(';').filter_map(|cookie| cookie.trim().split_once('='));
        // Old names first, so a cookie of the new name wins over one left from before.
        let (legacy, current): (Vec<_>, Vec<_>) = pairs.partition(|(name, _)| name.starts_with(LEGACY_PREFIX));
        let renamed = legacy.into_iter().map(|(name, value)| (format!("{COOKIE_PREFIX}{}", &name[LEGACY_PREFIX.len()..]), value));
        for (name, value) in renamed.chain(current.into_iter().map(|(name, value)| (name.to_string(), value))) {
            let name = name.as_str();
            match name {
                SIDEBAR_COOKIE => settings.sidebar = sidebar(value),
                TREE_COOKIE => settings.tree_open = value != "closed",
                START_COOKIE => settings.start = Start::parse(value),
                _ => {}
            }
            if name == LIBRARY_COOKIE {
                let address = format!("/?{value}").parse().ok();
                settings.library = address.and_then(|a| Query::try_from_uri(&a).ok()).map(|Query(view)| view).unwrap_or_default();
                continue;
            }
            let Some(key) = name.strip_prefix(COOKIE_PREFIX) else { continue };
            let Some(index) = ALL.iter().position(|setting| setting.key == key) else { continue };
            if let Some((known, _)) = ALL[index].options.iter().find(|(option, _)| *option == value) {
                settings.chosen[index] = known;
            }
        }
        settings
    }

    pub fn get(&self, key: &str) -> &'static str {
        ALL.iter().position(|setting| setting.key == key).map_or("", |index| self.chosen[index])
    }

    /// Places shown in the sidebar, in order.
    pub fn shown_places(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.sidebar.iter().filter(|(_, is_shown)| *is_shown).map(|(key, _)| *key)
    }
}

impl<S: Sync> FromRequestParts<S> for Settings {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let cookies: Vec<_> = parts.headers.get_all("cookie").iter().filter_map(|c| c.to_str().ok()).collect();
        Ok(Self::from_cookies(&cookies.join(";")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_known_values_and_ignores_the_rest() {
        let settings = Settings::from_cookies("other=1; mangarove_gap=small; mangarove_width=\"><script>; mangarove_nope=1; mangarove_quality=low");
        assert_eq!((settings.get("gap"), settings.get("width"), settings.get("quality")), ("small", "normal", "low"));
    }

    #[test]
    fn remembers_the_library_view_without_the_search() {
        let view = View { category: Some(4), unread: true, source: "A & b; c".into(), search: "x".into(), ..View::default() };
        let cookie = remember(&view);
        let back = Settings::from_cookies(cookie.split(';').next().unwrap()).library;
        assert_eq!(back.address(), view.with(|v| v.search.clear()));
        assert_eq!(Settings::from_cookies("mangarove_library=sort=nonsense").library.address(), View::default().address());
    }

    #[test]
    fn sidebar_keeps_known_places_once_and_adds_missing_ones() {
        let settings = Settings::from_cookies("mangarove_sidebar=updates.-browse.nope.updates.-history; mangarove_tree=closed");
        let order: Vec<_> = settings.sidebar.iter().map(|(k, shown)| format!("{}{k}", if *shown { "" } else { "-" })).collect();
        assert_eq!(order[..4], ["updates", "-browse", "-history", "bookmarks"]);
        assert_eq!(order.len(), PLACES.len());
        assert!(!settings.tree_open);
        assert_eq!(settings.shown_places().next(), Some("updates"));
    }

    #[test]
    fn start_page_reads_places_and_categories() {
        assert_eq!(Settings::from_cookies("mangarove_start=cat-7").start, Start::Category(7));
        assert_eq!(Settings::from_cookies("mangarove_start=updates").start, Start::Place("updates"));
        assert_eq!(Settings::from_cookies("mangarove_start=automation").start, Start::Library);
        assert_eq!(Start::parse(&Start::Category(3).value()), Start::Category(3));
    }

    #[test]
    fn cookies_from_before_the_rename_still_count_unless_newer_ones_exist() {
        let settings = Settings::from_cookies("yomu_gap=large; yomu_quality=low; mangarove_quality=medium; yomu_library=sort=title&cat=4");
        assert_eq!((settings.get("gap"), settings.get("quality")), ("large", "medium"));
        assert_eq!(settings.library.category, Some(4));
    }

    #[test]
    fn starts_with_the_defaults() {
        let settings = Settings::from_cookies("");
        assert!(ALL.iter().all(|s| settings.get(s.key) == s.default));
        assert!(ALL.iter().all(|s| s.options.iter().any(|(value, _)| *value == s.default)));
    }
}
