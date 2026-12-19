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

/// The menu's switch for blurring covers by hand (setting "blur", manual).
pub const BLUR_NOW_COOKIE: &str = "mangarove_blurnow";

pub const ALL: [Setting; 23] = [
    Setting {
        key: "theme", default: "system",
        label: "Theme",
        options: &[("system", "System"), ("light", "Light"), ("dark", "Dark"), ("black", "Black"), ("paper", "Paper")], reader: false
    },
    Setting {
        key: "eink", default: "off",
        label: "E-ink screen",
        options: &[("off", "Off"), ("on", "On")], reader: false
    },
    Setting {
        key: "readerbg", default: "theme",
        label: "Background",
        options: &[("theme", "Theme"), ("black", "Black"), ("grey", "Grey"), ("white", "White")], reader: true
    },
    Setting {
        key: "quality", default: "original",
        label: "Image quality",
        options: &[("original", "Original"), ("medium", "Medium"), ("low", "Low"), ("grey", "Grey, screen size")], reader: true
    },
    Setting {
        key: "mode", default: "strip",
        label: "Reading mode",
        options: &[("strip", "Long strip"), ("single", "One page"), ("double", "Two pages")], reader: true
    },
    Setting {
        key: "direction", default: "rtl",
        label: "Direction",
        options: &[("rtl", "Right to left"), ("ltr", "Left to right")], reader: true
    },
    Setting {
        key: "width", default: "normal",
        label: "Page width",
        options: &[("narrow", "Narrow"), ("normal", "Normal"), ("wide", "Wide"), ("full", "Full")], reader: true
    },
    Setting { key: "gap", default: "none", label: "Gap between pages", options: &[("none", "None"), ("small", "Small"), ("large", "Large")], reader: true },
    Setting {
        key: "ahead", default: "early",
        label: "Load the next chapter",
        options: &[("early", "Early"), ("late", "Near the end")], reader: true
    },
    Setting { key: "bars", default: "hide", label: "Bars at the top and bottom", options: &[("hide", "Hide while scrolling"), ("keep", "Always show")], reader: true },
    Setting { key: "covers", default: "medium", label: "Cover size", options: &[("small", "Small"), ("medium", "Medium"), ("large", "Large")], reader: false },
    Setting {
        key: "chapters", default: "new",
        label: "Chapter list of a title",
        options: &[("new", "Newest first"), ("old", "Oldest first")], reader: false
    },
    Setting {
        key: "speed", default: "4",
        label: "Speed, in screens a minute",
        options: &[("2", "2"), ("4", "4"), ("6", "6"), ("10", "10"), ("16", "16")], reader: true
    },
    Setting {
        key: "autostop", default: "never",
        label: "At the end of a chapter",
        options: &[("never", "Go on"), ("chapter", "Stop")], reader: true
    },
    Setting {
        key: "check", default: "off",
        label: "Check the connection",
        options: &[("off", "Off"), ("30", "Every 30 seconds"), ("60", "Every minute"), ("300", "Every 5 minutes")], reader: false
    },
    // Manual: a switch in the menu blurs them for a while, as on a shared screen (`blur_now`).
    Setting { key: "blur", default: "off", label: "Blur covers", options: &[("off", "Off"), ("on", "On"), ("manual", "Switch in the menu")], reader: false },
    Setting { key: "labels", default: "both", label: "Buttons", options: &[("both", "Icon and text"), ("icons", "Icon only")], reader: false },
    Setting { key: "progress", default: "off", label: "Progress bar", options: &[("off", "Off"), ("on", "On")], reader: true },
    Setting {
        key: "brightness", default: "100",
        label: "Brightness",
        options: &[("100", "Full"), ("80", "80%"), ("60", "60%"), ("40", "40%")], reader: true
    },
    Setting { key: "warm", default: "off", label: "Warm filter", options: &[("off", "Off"), ("low", "Light"), ("high", "Strong")], reader: true },
    Setting {
        key: "trim", default: "off",
        label: "Cut off empty borders",
        options: &[("off", "Off"), ("on", "On")], reader: true
    },
    Setting {
        key: "awake", default: "on",
        label: "Keep the screen on",
        options: &[("on", "On"), ("off", "Off")], reader: true
    },
    // Speech input and some keyboards type letters by accident (WCAG 2.2, 2.1.4).
    Setting {
        key: "letters", default: "on",
        label: "Keys with one letter or sign, such as n and ?",
        options: &[("on", "On"), ("off", "Off")], reader: true
    },
];

/// What an e-ink screen changes, unless chosen on purpose: black on white, turning pages instead
/// of scrolling, and grey pages as wide as the screen.
pub const EINK: [(&str, &str); 3] = [("theme", "paper"), ("mode", "single"), ("quality", "grey")];

/// Settings that can also be chosen for one title, kept in `LAYOUT_COOKIE`.
pub const PER_TITLE: [&str; 4] = ["width", "gap", "mode", "direction"];
/// Holds width and gap of titles that have their own: `12-wide-small.40-full-none`, newest first.
const LAYOUT_COOKIE: &str = "mangarove_layout";

/// Places in the sidebar after the library, in their first order: key, label and address.
pub const PLACES: [(&str, &str, &str); 8] = [
    ("browse", "Browse", "/browse"),
    ("updates", "Updates", "/updates"),
    ("history", "History", "/history"),
    ("bookmarks", "Bookmarks", "/bookmarks"),
    ("downloads", "Downloads", "/downloads"),
    ("device", "On this device", "/offline"),
    ("calendar", "Calendar", "/calendar"),
    ("stats", "Statistics", "/stats"),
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
pub const START_PLACES: [&str; 6] = ["browse", "updates", "history", "bookmarks", "device", "calendar"];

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
    /// Titles with their own layout: title, then a value for each of `PER_TITLE` (None: the general one).
    layouts: Vec<(i64, [Option<&'static str>; PER_TITLE.len()])>,
    /// In the reader: the title being read, and whether it has its own width and gap.
    pub title: Option<(i64, bool)>,
    /// The cookie that shows private categories, still to be checked (see `privacy`).
    pub shown: Option<String>,
    /// The request came straight from the browser, not through a proxy.
    pub direct: bool,
    /// The warning about a missing login was put away on this device.
    pub open_ok: bool,
    /// With covers blurred by hand: whether the menu's switch is on now.
    pub blur_now: bool,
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
            layouts: Vec::new(),
            title: None,
            shown: None,
            direct: false,
            open_ok: false,
            blur_now: false,
        }
    }
}

/// The value of a known option of a setting, as the static string.
fn option(key: &str, value: &str) -> Option<&'static str> {
    let setting = ALL.iter().find(|setting| setting.key == key)?;
    setting.options.iter().find(|(known, _)| *known == value).map(|(known, _)| *known)
}

/// `12-wide-small-single-rtl.40-full-none`: entries from before paged reading have no mode and
/// direction, and use the general ones.
fn layouts(value: &str) -> Vec<(i64, [Option<&'static str>; PER_TITLE.len()])> {
    value
        .split('.')
        .filter_map(|entry| {
            let mut parts = entry.split('-');
            let id = parts.next()?.parse().ok()?;
            let mut values = [None; PER_TITLE.len()];
            for (i, key) in PER_TITLE.iter().enumerate() {
                match parts.next() {
                    Some(value) => values[i] = Some(option(key, value)?),
                    None if i >= 2 => break,
                    None => return None,
                }
            }
            Some((id, values))
        })
        .collect()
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
        // Settings chosen on purpose, which the e-ink screen leaves alone.
        let mut chosen = [false; ALL.len()];
        let pairs = header.split(';').filter_map(|cookie| cookie.trim().split_once('='));
        // Old names first, so a cookie of the new name wins over one left from before.
        let (mut legacy, mut current): (Vec<_>, Vec<_>) = pairs.partition(|(name, _)| name.starts_with(LEGACY_PREFIX));
        // A name twice: one for the whole site and one for the path Mangarove runs under. The
        // browser sends the one for the longer path first, and that one is Mangarove's.
        let mut seen = std::collections::HashSet::new();
        current.retain(|(name, _)| seen.insert(*name));
        legacy.retain(|(name, _)| seen.insert(*name));
        let renamed = legacy.into_iter().map(|(name, value)| (format!("{COOKIE_PREFIX}{}", &name[LEGACY_PREFIX.len()..]), value));
        for (name, value) in renamed.chain(current.into_iter().map(|(name, value)| (name.to_string(), value))) {
            let name = name.as_str();
            match name {
                SIDEBAR_COOKIE => settings.sidebar = sidebar(value),
                TREE_COOKIE => settings.tree_open = value != "closed",
                START_COOKIE => settings.start = Start::parse(value),
                LAYOUT_COOKIE => settings.layouts = layouts(value),
                crate::privacy::SHOWN_COOKIE => settings.shown = Some(value.to_string()),
                "mangarove_open_ok" => settings.open_ok = value == "1",
                BLUR_NOW_COOKIE => settings.blur_now = value == "on",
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
                chosen[index] = true;
            }
        }
        if settings.get("eink") == "on" {
            for (key, value) in EINK {
                if let Some(index) = ALL.iter().position(|setting| setting.key == key).filter(|i| !chosen[*i]) {
                    settings.chosen[index] = option(key, value).unwrap_or(ALL[index].default);
                }
            }
        }
        settings
    }

    /// For the reader of a title: its own width and gap, when it has them.
    pub fn for_title(mut self, id: i64) -> Self {
        let own = self.layouts.iter().find(|(title, _)| *title == id).map(|(_, values)| *values);
        if let Some(values) = own {
            for (key, value) in PER_TITLE.iter().zip(values) {
                if let (Some(index), Some(value)) = (ALL.iter().position(|setting| setting.key == *key), value) {
                    self.chosen[index] = value;
                }
            }
        }
        self.title = Some((id, own.is_some()));
        self
    }

    /// Whether covers are blurred: always, or by the menu's switch when it is set to manual.
    pub fn blurs(&self) -> bool {
        match self.get("blur") {
            "on" => true,
            "manual" => self.blur_now,
            _ => false,
        }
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
        let mut settings = Self::from_cookies(&cookies.join(";"));
        // Proxies say they are there; a browser that comes straight in sends none of these.
        settings.direct = !["x-forwarded-for", "forwarded", "x-real-ip", "remote-user", "x-forwarded-user"].iter().any(|h| parts.headers.contains_key(*h));
        Ok(settings)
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
    fn the_first_cookie_of_a_name_wins() {
        // The browser sends the one for the longer path first: Mangarove's, under BASE_PATH.
        assert_eq!(Settings::from_cookies("mangarove_quality=low; mangarove_quality=medium").get("quality"), "low");
    }

    #[test]
    fn cookies_from_before_the_rename_still_count_unless_newer_ones_exist() {
        let settings = Settings::from_cookies("yomu_gap=large; yomu_quality=low; mangarove_quality=medium; yomu_library=sort=title&cat=4");
        assert_eq!((settings.get("gap"), settings.get("quality")), ("large", "medium"));
        assert_eq!(settings.library.category, Some(4));
    }

    #[test]
    fn a_title_can_have_its_own_width_and_gap() {
        let cookies = "mangarove_width=narrow; mangarove_layout=12-wide-small.x-full-none.40-huge-none.7-full-large";
        let general = Settings::from_cookies(cookies);
        assert_eq!((general.get("width"), general.get("gap")), ("narrow", "none"));
        let own = general.clone().for_title(12);
        assert_eq!((own.get("width"), own.get("gap"), own.title), ("wide", "small", Some((12, true))));
        assert_eq!(general.clone().for_title(7).get("gap"), "large");
        // A broken entry counts as none.
        let other = general.for_title(40);
        assert_eq!((other.get("width"), other.title), ("narrow", Some((40, false))));
    }

    #[test]
    fn a_title_can_also_turn_its_pages_its_own_way() {
        let settings = Settings::from_cookies("mangarove_mode=strip; mangarove_layout=12-wide-small-double-ltr.7-full-large");
        let own = settings.clone().for_title(12);
        assert_eq!((own.get("mode"), own.get("direction"), own.get("width")), ("double", "ltr", "wide"));
        // An entry from before paged reading keeps the general way of turning pages.
        assert_eq!((settings.clone().for_title(7).get("mode"), settings.for_title(7).get("gap")), ("strip", "large"));
    }

    #[test]
    fn starts_with_the_defaults() {
        let settings = Settings::from_cookies("");
        assert!(ALL.iter().all(|s| settings.get(s.key) == s.default));
        assert!(ALL.iter().all(|s| s.options.iter().any(|(value, _)| *value == s.default)));
    }

    #[test]
    fn an_e_ink_screen_changes_only_what_was_not_chosen() {
        let plain = Settings::from_cookies("mangarove_eink=off");
        assert_eq!((plain.get("theme"), plain.get("mode"), plain.get("quality")), ("system", "strip", "original"));
        let eink = Settings::from_cookies("mangarove_eink=on");
        assert_eq!((eink.get("theme"), eink.get("mode"), eink.get("quality")), ("paper", "single", "grey"));
        let chosen = Settings::from_cookies("mangarove_eink=on; mangarove_mode=strip; mangarove_theme=dark");
        assert_eq!((chosen.get("theme"), chosen.get("mode"), chosen.get("quality")), ("dark", "strip", "grey"));
        // A title with its own way of turning pages keeps it.
        let own = Settings::from_cookies("mangarove_eink=on; mangarove_layout=12-wide-small-double-ltr").for_title(12);
        assert_eq!(own.get("mode"), "double");
        assert!(EINK.iter().all(|(key, value)| option(key, value).is_some()));
    }
}
