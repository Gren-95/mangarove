//! Settings of one device. They live in cookies, so the server sends pages that already match
//! them and nothing moves after loading.
use crate::library::View;
use axum::{
    extract::{FromRequestParts, Query},
    http::request::Parts,
};
use std::convert::Infallible;

pub struct Setting {
    pub key: &'static str,
    pub default: &'static str,
    /// The values; the page names a setting `setting-<key>` and each value `setting-<key>-<value>`
    /// (locales/en/settings.ftl).
    pub options: &'static [(&'static str, ())],
    /// Shown in the reader's quick settings too.
    pub reader: bool,
}

/// The values of a setting, for `ALL`.
macro_rules! values {
    ($($value:literal),+ $(,)?) => { &[$(($value, ())),+] };
}

/// The reader's own accent colour, six hex digits, for the setting "accent" set to "own".
pub const ACCENT_OWN_COOKIE: &str = "mangarove_accentown";

/// When Updates was last opened on this device (src/pages/lists.rs).
pub const UPDATES_SEEN_COOKIE: &str = "mangarove_updatesseen";

/// The menu's switch for blurring covers by hand (setting "blur", manual).
pub const BLUR_NOW_COOKIE: &str = "mangarove_blurnow";

pub const ALL: [Setting; 28] = [
    // Automatic follows the browser's languages (src/i18n.rs). Each language of
    // `crate::i18n::LANGUAGES` goes in here too, with its `setting-lang-<code>` text.
    Setting {
        key: "lang",
        default: "auto",
        options: values!["auto", "en", "de", "ja", "et", "es", "pt-BR", "fr", "ru", "zh-Hans", "ko", "id"],
        reader: false,
    },
    Setting { key: "theme", default: "system", options: values!["system", "light", "dark", "black", "rustic", "emerald"], reader: false },
    // The ready colours of `crate::accent::READY`, then the reader's own (`ACCENT_OWN_COOKIE`).
    Setting {
        key: "accent",
        default: "yellow",
        options: values!["yellow", "orange", "red", "pink", "purple", "blue", "teal", "green", "own"],
        reader: false,
    },
    // Behind the pages (web/tailwind.css).
    Setting {
        key: "pattern",
        default: "mangrove",
        options: values!["mangrove", "manga", "cats", "night", "waves", "hemp", "dots", "cushion", "paper", "off"],
        reader: false,
    },
    // How strong the pattern is, in percent of its usual strength: a slider, in even steps.
    Setting { key: "strength", default: "100", options: values!["25", "50", "75", "100", "125", "150", "175", "200"], reader: false },
    Setting { key: "readerbg", default: "theme", options: values!["theme", "black", "grey", "white"], reader: true },
    Setting { key: "quality", default: "original", options: values!["original", "medium", "low", "grey"], reader: true },
    Setting { key: "mode", default: "strip", options: values!["strip", "single", "double"], reader: true },
    Setting { key: "direction", default: "rtl", options: values!["rtl", "ltr"], reader: true },
    Setting { key: "width", default: "normal", options: values!["narrow", "normal", "wide", "full"], reader: true },
    Setting { key: "gap", default: "none", options: values!["none", "small", "large"], reader: true },
    Setting { key: "ahead", default: "early", options: values!["early", "late"], reader: true },
    // In the long strip; paged reading always turns pages with a tap on a side.
    Setting { key: "tap", default: "bars", options: values!["bars", "scroll"], reader: true },
    Setting { key: "bars", default: "hide", options: values!["hide", "keep"], reader: true },
    Setting { key: "covers", default: "medium", options: values!["small", "medium", "large"], reader: false },
    Setting { key: "chapters", default: "new", options: values!["new", "old"], reader: false },
    Setting { key: "speed", default: "4", options: values!["2", "4", "6", "10", "16"], reader: true },
    Setting { key: "autostop", default: "never", options: values!["never", "chapter"], reader: true },
    Setting { key: "check", default: "off", options: values!["off", "30", "60", "300"], reader: false },
    // Manual: a switch in the menu blurs them for a while, as on a shared screen (`blur_now`).
    Setting { key: "blur", default: "off", options: values!["off", "on", "manual"], reader: false },
    Setting { key: "labels", default: "both", options: values!["both", "icons"], reader: false },
    Setting { key: "brightness", default: "100", options: values!["100", "80", "60", "40"], reader: true },
    Setting { key: "warm", default: "off", options: values!["off", "low", "high"], reader: true },
    Setting { key: "trim", default: "off", options: values!["off", "on"], reader: true },
    Setting { key: "awake", default: "on", options: values!["on", "off"], reader: true },
    // Speech input and some keyboards type letters by accident (WCAG 2.2, 2.1.4).
    Setting { key: "letters", default: "on", options: values!["on", "off"], reader: true },
    // Selecting in the reader: a long press on a phone otherwise marks the page and the bars blue.
    Setting { key: "select", default: "touch", options: values!["on", "touch", "off"], reader: true },
    // A button back to the top of long lists, once scrolled far down.
    Setting { key: "totop", default: "on", options: values!["on", "off"], reader: false },
];

impl Setting {
    /// The setting's name on the page.
    pub fn label(&self) -> String {
        crate::i18n::text_of(&format!("setting-{}", self.key))
    }

    /// A value's name on the page. A language that is not finished says so.
    pub fn option_label(&self, value: &str) -> String {
        let label = crate::i18n::text_of(&format!("setting-{}-{value}", self.key));
        match crate::i18n::LANGUAGES.iter().find(|language| self.key == "lang" && language.code == value) {
            Some(language) if !language.finished => tr!("settings-language-unfinished", language = label),
            _ => label,
        }
    }
}

/// Settings that can also be chosen for one title, kept in `LAYOUT_COOKIE`.
pub const PER_TITLE: [&str; 4] = ["width", "gap", "mode", "direction"];
/// Holds width and gap of titles that have their own: `12-wide-small.40-full-none`, newest first.
const LAYOUT_COOKIE: &str = "mangarove_layout";

/// Places in the sidebar after the library, in their first order: key and address. The page names
/// each `place-<key>` (locales/en/common.ftl).
pub const PLACES: [(&str, &str); 9] = [
    ("favourites", "/favourites"),
    ("browse", "/browse"),
    ("updates", "/updates"),
    ("history", "/history"),
    ("bookmarks", "/bookmarks"),
    ("downloads", "/downloads"),
    ("device", "/offline"),
    ("calendar", "/calendar"),
    ("stats", "/stats"),
];

pub fn place(key: &str) -> Option<(&'static str, &'static str)> {
    PLACES.iter().find(|(known, ..)| *known == key).copied()
}

/// Holds the order of `PLACES` and which are hidden: `updates.browse.-history`.
const SIDEBAR_COOKIE: &str = "mangarove_sidebar";
/// `closed` when the categories under Library are folded away.
const TREE_COOKIE: &str = "mangarove_tree";
/// The parts of pages left unfolded (`ui::fold`), joined with dots.
const FOLDS_COOKIE: &str = "mangarove_folds";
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
pub const START_PLACES: [&str; 7] = ["favourites", "browse", "updates", "history", "bookmarks", "device", "calendar"];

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
    /// The parts of pages left unfolded (`ui::fold`).
    folds: Vec<String>,
    pub start: Start,
    /// Titles with their own layout: title, then a value for each of `PER_TITLE` (None: the general one).
    layouts: Vec<(i64, [Option<&'static str>; PER_TITLE.len()])>,
    /// In the reader: the title being read, and whether it has its own width and gap.
    pub title: Option<(i64, bool)>,
    /// The cookie that shows private categories, still to be checked (see `privacy`).
    pub shown: Option<String>,
    /// The request came straight from the browser, not through a proxy.
    pub direct: bool,
    /// Who is signed in with this browser, with the built-in login (src/auth.rs).
    pub signed_in: Option<String>,
    /// The warning about a missing login was put away on this device.
    pub open_ok: bool,
    /// The reader's hints, what is where, were put away on this device.
    pub hints_seen: bool,
    /// The note about titles in the library twice was put away when it counted this many.
    pub dupes_seen: usize,
    /// When Updates was last opened on this device, in seconds.
    pub updates_seen: Option<i64>,
    /// With covers blurred by hand: whether the menu's switch is on now.
    pub blur_now: bool,
    /// The reader's own accent colour, six lower-case hex digits.
    pub accent_own: Option<String>,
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

/// Cookies the page's scripts write, without the prefix: the settings of `ALL`, and these.
const WRITTEN_BY_SCRIPTS: [&str; 10] = ["dupes", "accentown", "blurnow", "open_ok", "sidebar", "tree", "folds", "layout", "start", "hints"];

/// Says the cookies were sent again lately (`renew`).
const RENEWED_COOKIE: &str = "mangarove_renewed";

/// The cookies of `WRITTEN_BY_SCRIPTS` and `ALL` in a Cookie header, as Set-Cookie values that keep
/// them a year, once a day. Safari keeps a cookie a script wrote for 7 days at most, whatever it
/// asked for, so settings went back to their defaults a week after being chosen; the same cookie
/// sent by the server is kept as long as it asks.
pub fn renewed(header: &str, https: bool) -> Vec<String> {
    let pairs: Vec<(&str, &str)> = header.split(';').filter_map(|cookie| cookie.trim().split_once('=')).collect();
    if pairs.iter().any(|(name, _)| *name == RENEWED_COOKIE) {
        return Vec::new();
    }
    let secure = if https { "; Secure" } else { "" };
    let mut seen = std::collections::HashSet::new();
    let mut cookies: Vec<String> = pairs
        .into_iter()
        .filter(|(name, value)| !value.is_empty() && seen.insert(*name))
        .filter(|(name, _)| {
            name.strip_prefix(COOKIE_PREFIX)
                .is_some_and(|key| WRITTEN_BY_SCRIPTS.contains(&key) || ALL.iter().any(|setting| setting.key == key))
        })
        .map(|(name, value)| format!("{name}={value}; Path=/; Max-Age=31536000; SameSite=Lax{secure}"))
        .collect();
    if !cookies.is_empty() {
        cookies.push(format!("{RENEWED_COOKIE}=1; Path=/; Max-Age=86400; SameSite=Lax; HttpOnly{secure}"));
    }
    cookies
}

/// Sends the cookies the page's scripts wrote again with a page, once a day (`renewed`).
pub async fn renew(request: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    use axum::http::{HeaderValue, Method, header};
    let cookies = match request.method() == Method::GET {
        true => {
            request.headers().get(header::COOKIE).and_then(|v| v.to_str().ok()).map(|v| renewed(v, crate::app::is_https(request.headers())))
        }
        false => None,
    };
    let mut response = next.run(request).await;
    let is_page = response.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("text/html"));
    if is_page && response.status().is_success() {
        for cookie in cookies.unwrap_or_default() {
            if let Ok(value) = HeaderValue::from_str(&cookie) {
                response.headers_mut().append(header::SET_COOKIE, value);
            }
        }
    }
    response
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            chosen: ALL.map(|setting| setting.default),
            library: View::default(),
            sidebar: PLACES.iter().map(|(key, ..)| (*key, true)).collect(),
            tree_open: true,
            folds: Vec::new(),
            start: Start::default(),
            layouts: Vec::new(),
            title: None,
            shown: None,
            direct: false,
            signed_in: None,
            open_ok: false,
            hints_seen: false,
            dupes_seen: 0,
            updates_seen: None,
            blur_now: false,
            accent_own: None,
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
        let (name, is_shown) = match entry.strip_prefix('-') {
            Some(name) => (name, false),
            None => (entry, true),
        };
        if let Some((key, ..)) = place(name)
            && !order.iter().any(|(known, _)| *known == key)
        {
            order.push((key, is_shown));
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
    /// Whether a part of a page was left unfolded.
    pub fn is_unfolded(&self, part: &str) -> bool {
        self.folds.iter().any(|open| open == part)
    }

    /// Unknown names and values are ignored: cookies can hold anything.
    pub fn from_cookies(header: &str) -> Self {
        let mut settings = Self::default();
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
                FOLDS_COOKIE => settings.folds = value.split('.').map(str::to_string).collect(),
                START_COOKIE => settings.start = Start::parse(value),
                LAYOUT_COOKIE => settings.layouts = layouts(value),
                crate::privacy::SHOWN_COOKIE => settings.shown = Some(value.to_string()),
                "mangarove_open_ok" => settings.open_ok = value == "1",
                "mangarove_hints" => settings.hints_seen = value == "seen",
                "mangarove_dupes" => settings.dupes_seen = value.parse().unwrap_or(0),
                UPDATES_SEEN_COOKIE => settings.updates_seen = value.parse().ok(),
                BLUR_NOW_COOKIE => settings.blur_now = value == "on",
                ACCENT_OWN_COOKIE => {
                    settings.accent_own = crate::accent::Rgb::parse(value).map(|_| value.trim_start_matches('#').to_ascii_lowercase())
                }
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

    /// The accent's stylesheet key (`crate::accent::stylesheet`): a ready colour or the reader's
    /// own; none for yellow, or for their own before they have picked one.
    pub fn accent(&self) -> Option<String> {
        match self.get("accent") {
            "yellow" => None,
            "own" => self.accent_own.clone(),
            ready => Some(ready.to_string()),
        }
    }

    pub fn get(&self, key: &str) -> &'static str {
        ALL.iter().position(|setting| setting.key == key).map_or("", |index| self.chosen[index])
    }

    /// Places shown in the sidebar, in order.
    pub fn shown_places(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.sidebar.iter().filter(|(key, is_shown)| *is_shown && offered(key)).map(|(key, _)| *key)
    }
}

/// Places that exist now: Favourites only while favourites are on.
pub fn offered(key: &str) -> bool {
    key != "favourites" || crate::favourites::is_on()
}

impl<S: Sync> FromRequestParts<S> for Settings {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let cookies: Vec<_> = parts.headers.get_all("cookie").iter().filter_map(|c| c.to_str().ok()).collect();
        let mut settings = Self::from_cookies(&cookies.join(";"));
        // Proxies say they are there; a browser that comes straight in sends none of these.
        settings.direct = !["x-forwarded-for", "forwarded", "x-real-ip", "remote-user", "x-forwarded-user"]
            .iter()
            .any(|h| parts.headers.contains_key(*h));
        settings.signed_in = crate::auth::get().and_then(|auth| auth.name_of(&parts.headers));
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renews_what_scripts_wrote_once_a_day() {
        let cookies = renewed("mangarove_theme=dark; mangarove_hints=seen; mangarove_library=x; mangarove_session=s; other=1", true);
        assert_eq!(
            cookies,
            [
                "mangarove_theme=dark; Path=/; Max-Age=31536000; SameSite=Lax; Secure",
                "mangarove_hints=seen; Path=/; Max-Age=31536000; SameSite=Lax; Secure",
                "mangarove_renewed=1; Path=/; Max-Age=86400; SameSite=Lax; HttpOnly; Secure",
            ]
        );
        assert!(renewed("mangarove_theme=dark; mangarove_renewed=1", false).is_empty(), "already today");
        assert!(renewed("mangarove_library=x; other=1", false).is_empty(), "nothing a script wrote");
        assert_eq!(renewed("mangarove_tree=closed; mangarove_tree=open", false).len(), 2, "the first of a name twice");
    }

    #[test]
    fn hints_put_away() {
        assert!(Settings::from_cookies("mangarove_hints=seen").hints_seen);
        assert!(!Settings::from_cookies("").hints_seen);
    }

    #[test]
    fn reads_known_values_and_ignores_the_rest() {
        let settings =
            Settings::from_cookies("other=1; mangarove_gap=small; mangarove_width=\"><script>; mangarove_nope=1; mangarove_quality=low");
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
        assert_eq!(order[..5], ["updates", "-browse", "-history", "favourites", "bookmarks"]);
        assert_eq!(order.len(), PLACES.len());
        assert!(!settings.tree_open);
        let folds = Settings::from_cookies("mangarove_folds=sources.space");
        assert!(folds.is_unfolded("space") && !folds.is_unfolded("add"));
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
}
