//! The frame around every page, its dialogs, and the parts pages share. Tailwind reads the class names here.
use crate::settings;
use crate::library::View;
use crate::settings::{Settings, Start};
use crate::suwayomi::*;
use maud::{html, Html, DOCTYPE};
use std::{collections::hash_map::DefaultHasher, hash::{Hash, Hasher}, sync::LazyLock};

/// Icons a category can have. Each needs its file in assets/icons.
macro_rules! icon_set {
    ($($name:literal),* $(,)?) => {
        pub const CATEGORY_ICONS: &[&str] = &[$($name),*];
        pub fn named_icon(name: &str) -> Option<Html> {
            match name { $($name => Some(icon!($name)),)* _ => None }
        }
    };
}

icon_set!(
    "book", "journal-bookmark", "bookmark", "heart", "star", "stars", "fire", "lightning", "hourglass-split", "check2-circle",
    "pause-circle", "archive", "emoji-smile", "emoji-laughing", "trophy", "flag", "tag", "palette", "rocket", "cup-hot",
    "droplet", "tree", "flower1", "gem", "moon-stars", "music-note-beamed", "controller", "globe2", "eye",
);

pub const CSS: &str = include_str!("../web/app.css");

pub const SW_JS: &str = include_str!("../web/sw.js");

pub const ICON_180: &[u8] = include_bytes!("../assets/icon-180.png");

pub const ICON_192: &[u8] = include_bytes!("../assets/icon-192.png");

pub const ICON_512: &[u8] = include_bytes!("../assets/icon-512.png");

/// Every script, by the name it is served under. Each page loads nav.js and offline.js, the
/// reader reader.js, and the other pages app.js and their own.
pub const SCRIPTS: [(&str, &str); 17] = [
    ("app.js", include_str!("../web/app.js")),
    ("nav.js", include_str!("../web/nav.js")),
    ("offline.js", include_str!("../web/offline.js")),
    ("reader.js", include_str!("../web/reader.js")),
    ("library.js", include_str!("../web/library.js")),
    ("title.js", include_str!("../web/title.js")),
    ("moving.js", include_str!("../web/moving.js")),
    ("downloads.js", include_str!("../web/downloads.js")),
    ("updates.js", include_str!("../web/updates.js")),
    ("categories.js", include_str!("../web/categories.js")),
    ("browse.js", include_str!("../web/browse.js")),
    ("sources.js", include_str!("../web/sources.js")),
    ("extensions.js", include_str!("../web/extensions.js")),
    ("automation.js", include_str!("../web/automation.js")),
    ("settings.js", include_str!("../web/settings.js")),
    ("duplicates.js", include_str!("../web/duplicates.js")),
    ("maintenance.js", include_str!("../web/maintenance.js")),
];

pub const MANIFEST: &str = include_str!("../web/manifest.json");

pub const FONT: &[u8] = include_bytes!("../assets/fonts/m-plus-2-latin.woff2");

pub const ICON: &str = include_str!("../assets/icons/book-half.svg");

/// Changes with the assets, so browsers can cache them forever.
pub static VERSION: LazyLock<String> = LazyLock::new(|| {
    let mut hasher = DefaultHasher::new();
    (CSS, SCRIPTS, SW_JS, env!("CARGO_PKG_VERSION")).hash(&mut hasher);
    format!("{:x}", hasher.finish())
});

/// Different for every page sent, so web/nav.js can tell a copy the browser kept from a new page.
pub fn made() -> String {
    static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    format!("{}-{}", crate::saving::now_ms(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

/// With the version inside, browsers notice a new release.
pub fn service_worker_js() -> String {
    format!("const VERSION = \"{}\";\n{SW_JS}", *VERSION)
}

/// The icon of a category, if it has one Mangarove knows.
pub fn shelf_icon(category: &Category) -> Option<Html> {
    category.icon().and_then(named_icon)
}

/// Icon and text of an action button. With "Icon only" chosen, the text is left to screen
/// readers and the tooltip, so give the button `title` too.
pub fn act(icon: Html, label: &str) -> Html {
    html! { (icon) span class="label" { (label) } }
}

pub const BUTTON: &str = "inline-flex min-h-11 min-w-11 items-center justify-center gap-2 rounded-md px-3 text-sm font-medium \
                      text-fg hover:bg-raised disabled:opacity-40";

pub const PRIMARY: &str = "inline-flex min-h-11 items-center justify-center gap-2 rounded-md bg-brand px-5 text-sm font-bold \
                       text-on-brand hover:brightness-110";

pub const FIELD: &str = "min-h-11 min-w-0 rounded-md border border-line bg-surface px-3 text-base text-fg placeholder:text-muted";

pub const EMPTY: &str = "py-10 text-muted";

#[derive(PartialEq, Clone, Copy)]
pub enum Place {
    Library,
    Browse,
    Updates,
    History,
    Bookmarks,
    Settings,
    Device,
    Downloads,
    Manga,
    Calendar,
    Stats,
}

/// What every page needs around its content: titles per category and this device's settings.
#[derive(Default)]
pub struct Frame {
    pub total: usize,
    /// Downloads waiting and failed, shown next to Downloads in the menu.
    pub downloads: (usize, usize),
    pub tabs: Vec<(usize, Category)>,
    pub settings: Settings,
    /// What is out of sight, for the switch that shows it.
    pub privacy: crate::privacy::Privacy,
}

pub fn document(title: &str, scripts: &[&str], body_class: &str, frame: &Frame, body: Html) -> Html {
    let settings = &frame.settings;
    html! {
        (DOCTYPE)
        html lang="en" data-quality=(settings.get("quality")) data-width=(settings.get("width")) data-gap=(settings.get("gap"))
            data-ahead=(settings.get("ahead")) data-bars=(settings.get("bars")) data-covers=(settings.get("covers"))
            data-labels=(settings.get("labels")) data-progress=(settings.get("progress")) data-speed=(settings.get("speed"))
            data-autostop=(settings.get("autostop")) data-brightness=(settings.get("brightness")) data-warm=(settings.get("warm"))
            data-trim=(settings.get("trim")) data-awake=(settings.get("awake")) data-letters=(settings.get("letters")) data-blur=(if settings.blurs() { "on" } else { "off" }) data-blur-mode=(settings.get("blur")) data-check=(settings.get("check")) data-mode=(settings.get("mode")) data-direction=(settings.get("direction")) data-theme=(settings.get("theme")) data-eink=(settings.get("eink")) data-reader-bg=(settings.get("readerbg")) data-made=(made()) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover";
                // The browser's bar follows the theme; System follows the device.
                @match settings.get("theme") {
                    "light" => { meta name="theme-color" content="#f5f4ef"; },
                    "paper" => { meta name="theme-color" content="#ffffff"; },
                    "black" => { meta name="theme-color" content="#000000"; },
                    "dark" => { meta name="theme-color" content="#171a27"; },
                    _ => {
                        meta name="theme-color" content="#f5f4ef" media="(prefers-color-scheme: light)";
                        meta name="theme-color" content="#171a27" media="(prefers-color-scheme: dark)";
                    },
                }
                title { (title) }
                link rel="preload" href="/static/m-plus-2.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href={ "/static/app.css?v=" (*VERSION) };
                link rel="manifest" href="/static/manifest.json" crossorigin="use-credentials";
                link rel="icon" href="/static/icon.svg";
                link rel="apple-touch-icon" href="/static/icon-180.png";
                script defer src={ "/static/nav.js?v=" (*VERSION) } {}
                script defer src={ "/static/offline.js?v=" (*VERSION) } {}
                @for script in scripts { script defer src={ "/static/" (script) "?v=" (*VERSION) } {} }
            }
            body class={ "min-h-dvh bg-canvas text-fg antialiased " (body_class) } {
                (body)
                // Elsewhere Settings is a page; the reader keeps a short dialog so reading goes on.
                @if scripts.contains(&"reader.js") { (reader_settings_dialog(frame)) }
                (ask_dialog())
                p id="toast" role="status" {}
                // Only when Mangarove can tell: an open address, and a request that came without a proxy.
                @if crate::app::LISTENS_OPENLY.load(std::sync::atomic::Ordering::Relaxed) && settings.direct && !settings.open_ok && !scripts.contains(&"reader.js") {
                    div id="open-warning" role="alert" {
                        p { b { "Anyone who can reach this address can use Mangarove." } " It has no login of its own: put a proxy that asks for one in front of it. docs/reverse-proxy.md in Mangarove's repository says how." }
                        button type="button" class=(BUTTON) data-open-ok { "I know" }
                    }
                }
                // The optional connection check (web/offline.js): says once what is missing, and what still works.
                p id="connection" role="status" hidden {}
            }
        }
    }
}

/// Address, icon and place of each entry in `settings::PLACES`.
pub fn place_link(key: &str) -> (&'static str, &'static str, Html, Place) {
    let (_, label, path) = settings::place(key).unwrap_or(settings::PLACES[0]);
    let (icon, place) = match key {
        "browse" => (icon!("compass"), Place::Browse),
        "updates" => (icon!("bell"), Place::Updates),
        "history" => (icon!("clock-history"), Place::History),
        "bookmarks" => (icon!("bookmark"), Place::Bookmarks),
        "downloads" => (icon!("download"), Place::Downloads),
        "device" => (icon!("phone"), Place::Device),
        "calendar" => (icon!("calendar3"), Place::Calendar),
        "stats" => (icon!("bar-chart"), Place::Stats),
        _ => (icon!("compass"), Place::Browse),
    };
    (label, path, icon, place)
}

/// Places in the phone's bottom bar after Library; the others are under More.
pub const TABS_ON_PHONES: usize = 3;

/// Every page except the reader: a sidebar on wide screens, a bottom bar on phones.
pub fn layout(title: &str, place: Place, frame: &Frame, view: &View, scripts: &[&str], body: Html) -> Html {
    let is_here = |target: Place| (place == target).then_some("page");
    let in_library = place == Place::Library;
    // Elsewhere the links lead to the library as it was last looked at.
    let view = if in_library { view } else { &frame.settings.library };
    let shown: Vec<_> = frame.settings.shown_places().map(place_link).collect();
    let tree_open = frame.settings.tree_open || (in_library && view.category.is_some());
    document(title, &[&["app.js"], scripts].concat(), "pb-20 md:pb-0 md:pl-60", frame, html! {
        // web/nav.js moves the focus to the page's main part.
        a class="skip" href="#main" data-skip { "Skip to content" }
        aside class="fixed inset-y-0 left-0 z-10 hidden w-60 flex-col overflow-y-auto bg-surface p-3 md:flex" {
            a href=(view.address()) class="flex items-center gap-3 px-3 py-4 text-xl font-extrabold tracking-tight" {
                span class="text-highlight" { (icon!("book-half")) } "Mangarove"
            }
            nav aria-label="Main" class="text-sm" {
                div class="flex items-center" {
                    a class="side-link flex-1" href=(view.with(|v| v.category = None)) aria-current=[(in_library && view.category.is_none()).then_some("page")] {
                        (icon!("collection")) span class="flex-1" { "Library" } span class="tabular-nums" { (frame.total) }
                    }
                    @if !frame.tabs.is_empty() {
                        button class="tree-toggle" data-tree aria-controls="shelves" aria-expanded=(tree_open)
                            aria-label="Show categories" title="Show or hide the categories" { (icon!("chevron-down")) }
                    }
                }
                div id="shelves" class="tree" hidden[!tree_open] {
                    @for (count, shelf) in &frame.tabs {
                        a class="side-link" href=(view.with(|v| v.category = Some(shelf.id)))
                            aria-current=[(in_library && view.category == Some(shelf.id)).then_some("page")] {
                            @if let Some(icon) = shelf_icon(shelf) { span class="text-muted" { (icon) } }
                            span class="flex-1 truncate" { (shelf.name) } span class="tabular-nums" { (count) }
                        }
                    }
                }
                div class="mt-4" {
                    @for (label, path, icon, target) in &shown {
                        a class="side-link" href=(path) aria-current=[is_here(*target)] {
                            (icon) span class="flex-1" { (label) }
                            @if *target == Place::Downloads && frame.downloads != (0, 0) {
                                span class="tabular-nums" title={ (frame.downloads.0) " waiting, " (frame.downloads.1) " failed" } {
                                    (frame.downloads.0) @if frame.downloads.1 > 0 { span class="text-highlight" { " · " (frame.downloads.1) " failed" } }
                                }
                            }
                        }
                    }
                }
            }
            div class="mt-auto pt-6 text-sm" {
                (privacy_switches(frame))
                a class="side-link" href="/settings" aria-current=[is_here(Place::Settings)] { (icon!("gear")) "Settings" }
                a class="side-link" href="/settings#about" { (icon!("info-circle")) "About" }
            }
        }
        (body)
        nav aria-label="Main" class="fixed inset-x-0 bottom-0 z-10 grid grid-cols-5 border-t border-line bg-surface pb-[env(safe-area-inset-bottom)] text-xs md:hidden" {
            (tab(&view.address(), "Library", icon!("collection"), is_here(Place::Library)))
            @for (label, path, icon, target) in shown.iter().take(TABS_ON_PHONES) {
                (tab(path, label, icon.clone(), is_here(*target)))
            }
            @for _ in shown.len().min(TABS_ON_PHONES)..TABS_ON_PHONES { span {} }
            button data-open="more" class=(TAB) { span class="text-base" { (icon!("three-dots")) } "More" }
        }
        // The places that do not fit in the bottom bar.
        (dialog("more", "More", html! {
            nav aria-label="More" class="-mx-2" {
                @for (label, path, icon, _) in shown.iter().skip(TABS_ON_PHONES) {
                    a class="side-link" href=(path) { (icon) (label) }
                }
                (privacy_switches(frame))
                a class="side-link" href="/settings" { (icon!("gear")) "Settings" }
                a class="side-link" href="/settings#about" { (icon!("info-circle")) "About" }
            }
        }))
        @if frame.privacy.exists() && !frame.privacy.is_shown { (show_private_dialog(frame)) }
    })
}

/// Quick switches for a shared screen: private categories, and blurred covers.
fn privacy_switches(frame: &Frame) -> Html {
    let item = "side-link w-full";
    html! {
        @if frame.privacy.exists() {
            @if frame.privacy.is_shown {
                button class=(item) data-privacy="hide" title="Put private categories out of sight again" { (icon!("eye-slash")) "Hide private" }
            } @else {
                button class=(item) data-open="show-private" title="Show private categories" { (icon!("eye")) "Show private" }
            }
        }
        // Only when blurring is set to be done by hand (Settings, Blur covers).
        button class=(item) data-blur-switch aria-pressed=(frame.settings.blur_now) hidden[frame.settings.get("blur") != "manual"] title="Blur every cover, or show them again" {
            span class="blur-mark" { (icon!("eye-slash")) } "Blur covers"
        }
    }
}

/// Shows private categories again, with the PIN when one is set.
fn show_private_dialog(frame: &Frame) -> Html {
    dialog("show-private", "Show private", html! {
        form id="show-private-form" {
            @if frame.privacy.has_pin {
                label class="grid gap-1 text-sm" {
                    "PIN"
                    input name="pin" type="password" inputmode="numeric" required maxlength=(crate::privacy::LONGEST_PIN) autocomplete="off" class={ (FIELD) " w-full" };
                }
            }
            fieldset class="mt-4" {
                legend class="mb-2 text-sm font-semibold" { "For" }
                div class="choices" {
                    @for (i, minutes) in crate::privacy::DURATIONS.iter().enumerate() {
                        label { input type="radio" name="minutes" value=(minutes) checked[i == 0]; span { @match minutes { 0 => "This visit", m => { (m) " minutes" } } } }
                    }
                }
            }
            p id="show-private-error" role="alert" hidden class="mt-3 text-sm text-highlight" {}
            div class="mt-5 flex justify-end gap-2" {
                button type="button" class=(BUTTON) data-close { "Cancel" }
                button class=(PRIMARY) { (icon!("eye")) "Show" }
            }
        }
    })
}

pub const TAB: &str = "flex min-h-14 flex-col items-center justify-center gap-1 text-muted aria-[current]:font-semibold aria-[current]:text-highlight";

pub fn tab(href: &str, label: &str, icon: Html, current: Option<&str>) -> Html {
    html! {
        a href=(href) aria-current=[current] class=(TAB) {
            span class="text-base" { (icon) } (label)
        }
    }
}

pub fn dialog(id: &str, title: &str, body: Html) -> Html {
    html! {
        dialog id=(id) aria-labelledby={ (id) "-title" } {
            div class="flex items-center justify-between pl-5 pr-2 pt-2" {
                h2 id={ (id) "-title" } class="text-lg font-bold" { (title) }
                button class=(BUTTON) data-close aria-label="Close" { (icon!("x-lg")) }
            }
            div class="px-5 pb-5" { (body) }
        }
    }
}

/// The site's own question, in place of the browser's alert, confirm and prompt: `sure()`,
/// `typed()` and `notice()` in web/nav.js fill it in.
fn ask_dialog() -> Html {
    html! {
        dialog id="ask" role="alertdialog" aria-labelledby="ask-text" {
            form method="dialog" class="p-5" {
                p id="ask-text" class="whitespace-pre-line" {}
                input id="ask-field" hidden aria-labelledby="ask-text" autocomplete="off" class={ (FIELD) " mt-3 w-full" };
                div class="mt-5 flex flex-wrap justify-end gap-2" {
                    button id="ask-no" type="button" class={ (BUTTON) " border border-line" } data-close { "Cancel" }
                    button id="ask-yes" value="yes" class=(PRIMARY) { "OK" }
                }
            }
        }
    }
}

/// A title from a private category, while those are out of sight. Says nothing about the title.
pub fn out_of_sight(frame: &Frame) -> Html {
    layout("Out of sight", Place::Manga, frame, &crate::library::View::default(), &[], html! {
        main class="max-w-xl px-3 pt-6 sm:px-6" {
            h1 class="text-xl font-bold" { "Out of sight" }
            p class="mt-2 text-muted" { "This is in a private category. Show private categories to open it." }
            div class="mt-4 flex gap-2" {
                button class=(PRIMARY) data-open="show-private" { (icon!("eye")) "Show private" }
                a class=(BUTTON) href=(frame.settings.library.address()) { (icon!("collection")) "Go to library" }
            }
        }
    })
}

/// The symbol of each setting of `settings::ALL`, so the list reads at a glance.
pub fn setting_icon(key: &str) -> Html {
    match key {
        "theme" => icon!("circle-half"), "eink" => icon!("tablet"), "readerbg" => icon!("palette"), "quality" => icon!("image"),
        "mode" => icon!("files"), "direction" => icon!("arrow-left-right"), "width" => icon!("arrows"), "gap" => icon!("distribute-vertical"),
        "ahead" => icon!("skip-forward"), "bars" => icon!("window"), "covers" => icon!("grid"), "chapters" => icon!("sort-down"),
        "speed" => icon!("speedometer2"), "autostop" => icon!("stopwatch"), "check" => icon!("wifi"), "blur" => icon!("eye-slash"),
        "labels" => icon!("type"), "progress" => icon!("align-bottom"), "brightness" => icon!("brightness-high"), "warm" => icon!("thermometer-sun"),
        "trim" => icon!("crop"), "awake" => icon!("display"), "letters" => icon!("keyboard"),
        _ => icon!("sliders"),
    }
}

/// The reader's settings in groups, each in a box of its own, folded until opened; a folded box
/// says what is chosen in it. Settings that do not apply to the reading mode are hidden by
/// web/tailwind.css (`data-setting`, `data-group`).
const READER_GROUPS: [(&str, &str, &[&str]); 5] = [
    ("pages", "Pages", &["mode", "direction", "width", "gap"]),
    ("light", "Light", &["brightness", "warm", "readerbg"]),
    ("images", "Image quality and loading", &["quality", "trim", "ahead"]),
    ("scroll", "Scrolling by itself", &["speed", "autostop"]),
    ("screen", "Screen and keys", &["bars", "progress", "awake", "letters"]),
];

/// A choice as a folded box names it: "Normal width", "No gap", "Full brightness".
fn summary_part(key: &str, value: &str, label: &str) -> String {
    let lower = label.to_lowercase();
    match (key, value) {
        ("width", _) => format!("{label} width"),
        ("gap", "none") => "No gap".into(),
        ("gap", _) => format!("{label} gap"),
        ("brightness", "100") => "Full brightness".into(),
        ("brightness", _) => format!("{label} brightness"),
        ("warm", "off") => "No warm filter".into(),
        ("warm", _) => format!("{label} warm filter"),
        ("readerbg", _) => format!("{label} background"),
        ("quality", _) => format!("{label} quality"),
        ("trim", "on") => "Borders cut off".into(),
        ("trim", _) => "Borders kept".into(),
        ("ahead", _) => format!("Next chapter {}", if value == "early" { "early" } else { "near the end" }),
        ("speed", _) => format!("{label} screens a minute"),
        ("autostop", "chapter") => "Stops at the end".into(),
        ("autostop", _) => "Goes on at the end".into(),
        ("bars", "keep") => "Bars always shown".into(),
        ("bars", _) => "Bars hide while scrolling".into(),
        ("progress", "on") => "Progress bar".into(),
        ("progress", _) => "No progress bar".into(),
        ("awake", "on") => "Screen stays on".into(),
        ("awake", _) => "Screen may sleep".into(),
        ("letters", "on") => "Letter keys on".into(),
        ("letters", _) => "Letter keys off".into(),
        _ => if lower.is_empty() { String::new() } else { label.to_string() },
    }
}

/// What is chosen in a group, for its folded box: "Long strip, Normal width, No gap".
fn group_summary(chosen: &settings::Settings, keys: &[&str]) -> String {
    let is_strip = chosen.get("mode") == "strip";
    keys.iter()
        .filter(|key| !(**key == "direction" && is_strip) && !(**key == "gap" && !is_strip))
        .filter_map(|key| settings::ALL.iter().find(|s| s.key == *key))
        .filter_map(|setting| setting.options.iter().find(|(value, _)| *value == chosen.get(setting.key)).map(|(value, label)| summary_part(setting.key, value, label)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn group_icon(key: &str) -> Html {
    match key {
        "pages" => icon!("files"), "light" => icon!("brightness-high"), "images" => icon!("image"),
        "scroll" => icon!("speedometer2"), _ => icon!("display"),
    }
}

/// The settings kept in this device's cookies. `reader_only`: the short set the reader offers.
pub fn device_settings(frame: &Frame, reader_only: bool) -> Html {
    let chosen = &frame.settings;
    let start = chosen.start.value();
    let field = |setting: &settings::Setting| html! {
        fieldset class="mt-4" data-setting=(setting.key) {
            legend class="setting-legend" { (setting_icon(setting.key)) (setting.label) }
            div class="choices" {
                @for (value, label) in setting.options {
                    label { input type="radio" name=(setting.key) value=(value) autocomplete="off" checked[chosen.get(setting.key) == *value]
                        data-summary=(summary_part(setting.key, value, label)); span { (label) } }
                }
            }
        }
    };
    let choices = |reader: bool| html! {
        @if !reader {
            @for setting in settings::ALL.iter().filter(|s| !s.reader) { (field(setting)) }
        } @else {
            @for (key, title, keys) in READER_GROUPS {
                @let body = html! {
                    @for setting in keys.iter().filter_map(|k| settings::ALL.iter().find(|s| s.key == *k)) { (field(setting)) }
                    // In the reader, how the pages of this title look can be kept for it alone.
                    @if let Some((title, own)) = chosen.title.filter(|_| reader_only && key == "pages") {
                        label class="mt-3 flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                            input id="own-layout" type="checkbox" autocomplete="off" data-title=(title) checked[own]
                                data-defaults=(settings::PER_TITLE.map(|key| settings::ALL.iter().find(|s| s.key == key).map_or("", |s| s.default)).join("-"));
                            span { "Keep these for this title only" }
                        }
                    }
                };
                details class="setting-group" data-group=(key) {
                    summary {
                        (group_icon(key))
                        span class="min-w-0 flex-1" {
                            span class="block" { (title) }
                            span class="group-summary block truncate text-xs font-normal text-muted" { (group_summary(chosen, keys)) }
                        }
                        (icon!("chevron-down"))
                    }
                    div class="pb-4" { (body) }
                }
            }
        }
    };
    html! {
        form id="settings-form" {
            @if !reader_only {
                details id="device" class="settings-section" {
                    (section_head(icon!("phone"), "This device"))
                    p class="text-sm text-muted" { "Kept on this device only, in its cookies." }
                    fieldset class="mt-5" {
                        legend class="setting-legend" { (icon!("house")) "Open the app on" }
                        select name="start" class={ (FIELD) " w-full" } autocomplete="off" aria-label="Open the app on" {
                            option value="library" selected[chosen.start == Start::Library] { "Library, as last left" }
                            @for (_, shelf) in &frame.tabs {
                                option value=(Start::Category(shelf.id).value()) selected[start == Start::Category(shelf.id).value()] { "Library: " (shelf.name) }
                            }
                            @if let Start::Category(id) = chosen.start {
                                @if !frame.tabs.iter().any(|(_, c)| c.id == id) { option value=(start) selected { "A category" } }
                            }
                            @for key in settings::START_PLACES {
                                option value=(key) selected[start == key] { (place_link(key).0) }
                            }
                        }
                    }
                    (choices(false))
                }
            }
            @if reader_only {
                section id="reader" { (choices(true)) }
            } @else {
                details id="reader" class="settings-section" {
                    (section_head(icon!("book"), "Reader"))
                    p class="text-sm text-muted" { "Also on this device only." }
                    (choices(true))
                }
            }
        }
    }
}

/// The head of a part of Settings: it folds, and starts folded (web/settings.js opens the one an
/// address points at, and the ones searching finds).
pub fn section_head(symbol: Html, title: &str) -> Html {
    html! { summary { h2 { (symbol) span { (title) } } (icon!("chevron-down")) } }
}

/// The reader's short settings, so changing one does not leave the chapter.
pub fn reader_settings_dialog(frame: &Frame) -> Html {
    dialog("settings", "Reader settings", html! {
        // Bookmark, keep and full screen, on phones (web/reader.js moves them here).
        div id="reader-actions" class="-ml-3 mb-4 grid justify-items-start" {}
        p class="text-sm text-muted" { "Saved on this device." }
        (device_settings(frame, true))
        // web/reader.js points it at the chapter being read.
        a id="at-source" class={ (BUTTON) " mt-4 -ml-3" } target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) "Open this chapter on the source's site" }
        button class={ (BUTTON) " -ml-3 flex" } data-open="keys" { (icon!("keyboard")) "Keyboard shortcuts" }
        div class="mt-6 flex items-center justify-between" {
            a class={ (BUTTON) " -ml-3" } href="/settings" { (icon!("gear")) "All settings" }
            button class=(PRIMARY) data-close { (icon!("check2")) "Done" }
        }
    })
}

/// Order and hide the places in the menu. web/nav.js keeps the result in a cookie.
pub fn menu_editor(settings: &Settings) -> Html {
    html! {
        p class="text-sm text-muted" { "Order the places in the menu, and hide the ones you do not use. On phones the first three are in the bottom bar." }
        ol id="sidebar-order" class="mt-4" {
            @for (key, is_shown) in &settings.sidebar {
                @let (label, _, icon, _) = place_link(key);
                li class="flex items-center gap-1 border-b border-line" data-key=(key) {
                    label class="flex min-h-11 flex-1 cursor-pointer items-center gap-3 text-sm" {
                        input type="checkbox" class="size-5 accent-brand" autocomplete="off" checked[*is_shown];
                        span class="text-muted" { (icon) } (label)
                    }
                    button type="button" class=(BUTTON) data-step="-1" aria-label={ "Move " (label) " up" } { (icon!("arrow-up")) }
                    button type="button" class=(BUTTON) data-step="1" aria-label={ "Move " (label) " down" } { (icon!("arrow-down")) }
                }
            }
        }
        div class="mt-6 flex items-center justify-between" {
            button type="button" class={ (BUTTON) " -ml-3" } id="sidebar-reset" { "Reset" }
            button type="button" class=(PRIMARY) id="sidebar-save" { "Save" }
        }
    }
}

pub const REPOSITORY: &str = "https://github.com/Gren-95/mangarove";

pub const DONATE: &str = "https://paypal.me/gren9559";

pub const SHORTCUTS: [(&str, &str); 6] = [
    ("/", "Search the library"),
    ("n or →", "Next chapter"),
    ("p or ←", "Previous chapter"),
    ("s", "Scroll by itself, or stop"),
    ("- and +", "Slower and faster while it scrolls"),
    ("Esc", "Leave the reader"),
];

pub fn about(facts: Html) -> Html {
    let link = |href: String, label: &str| html! { a class="inline-flex min-h-11 items-center underline decoration-line underline-offset-4 hover:text-highlight" href=(href) target="_blank" rel="noopener" { (label) } };
    html! {
        p class="text-sm text-muted" { "A fast web reader for your Suwayomi library." }
        dl id="about-facts" class="facts" { (facts) }
        h3 class="mt-5 text-sm font-semibold" { "Keyboard" }
        dl class="facts" {
            @for (keys, action) in SHORTCUTS {
                dt { (action) }
                dd { @for (i, key) in keys.split(" or ").enumerate() { @if i > 0 { " or " } kbd { (key_cap(key)) } } }
            }
        }
        (letters_off_note())
        p class="mt-4 flex flex-wrap gap-x-5 text-sm" {
            (link(REPOSITORY.into(), "Source code"))
            (link(format!("{REPOSITORY}/issues"), "Report a problem"))
            (link(DONATE.into(), "Support Mangarove"))
        }
        p class="mt-2 text-xs text-muted" { "Free software under the GPL-3.0 license." }
    }
}

pub fn about_facts(server: Option<&str>, frame: &Frame) -> Html {
    html! {
        dt { "Mangarove" } dd { (env!("CARGO_PKG_VERSION")) }
        dt { "Suwayomi" } dd { (server.unwrap_or("Not answering")) }
        @if let Some(version) = server.filter(|v| !crate::suwayomi::is_tested(v)) {
            dd class="col-span-2 text-left text-highlight" {
                "Mangarove was tested with Suwayomi builds " (crate::suwayomi::TESTED.0) " to " (crate::suwayomi::TESTED.1)
                ", not " (version) ". Most things should work; if something fails, please report it."
            }
        }
        @let missing = crate::suwayomi::NOT_UNDERSTOOD.lock().unwrap().clone();
        @if !missing.is_empty() {
            dd class="col-span-2 text-left text-highlight" { "Suwayomi did not understand: " (missing.join(", ")) ". Its API changed; please report it." }
        }
        dt { "Library" } dd { (frame.total) @if frame.total == 1 { " title" } @else { " titles" } }
    }
}

pub fn failure(cause: &str) -> Html {
    use crate::failure::Why;
    let why = Why::of(cause);
    let title = match why { Why::SuwayomiLogin => why.title(), Why::SuwayomiDown => "Mangarove cannot reach Suwayomi", _ => "This page did not load" };
    document(title, &["app.js"], "", &Frame::default(), html! {
        main class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
            h1 class="text-2xl font-bold" { (title) }
            @match why {
                Why::SuwayomiLogin => { p class="text-muted" { (why.advice()) } }
                Why::SuwayomiDown => {
                    p class="text-muted" {
                        "Mangarove reads everything through Suwayomi, and asked it at "
                        code class="break-all text-fg" { (crate::app::suwayomi_address_shown()) }
                        " without an answer. Usually:"
                    }
                    ul class="list-disc space-y-1 pl-5 text-sm text-muted" {
                        li { "Suwayomi is not running, or still starting: that can take a minute." }
                        li { "SUWAYOMI_URL points somewhere else. Inside a container, localhost is the container itself: use the name or address of Suwayomi's." }
                        li { "Suwayomi asks for a login: set SUWAYOMI_AUTH, SUWAYOMI_USER and SUWAYOMI_PASSWORD." }
                    }
                }
                _ => { p class="text-muted" { "Suwayomi or the manga source did not answer. The chapter may also have been removed at its source." } }
            }
            div class="flex gap-2" {
                button class=(PRIMARY) data-reload { (icon!("arrow-clockwise")) "Try again" }
                a class=(BUTTON) href=(View::default().address()) { (icon!("collection")) "Go to library" }
            }
        }
    })
}

pub const CHIP: &str = "inline-flex min-h-11 shrink-0 items-center gap-2 rounded-md px-3 text-sm text-muted hover:text-fg \
                    aria-[current]:bg-raised aria-[current]:font-semibold aria-[current]:text-fg";

pub const MENU: &str = "min-h-11 shrink-0 rounded-md border border-line bg-surface px-2 text-sm text-muted";

pub const TOGGLE: &str = "inline-flex min-h-11 shrink-0 items-center gap-2 rounded-md border border-line px-3 text-sm text-muted hover:text-fg \
                      aria-[current]:border-brand aria-[current]:bg-brand aria-[current]:font-semibold aria-[current]:text-on-brand";

/// A filter that is on or off: its own symbol when off, a tick when on.
pub fn toggle(symbol: Html, label: &str, is_on: bool, address: String) -> Html {
    html! {
        a class=(TOGGLE) href=(address) data-replace aria-current=[is_on.then_some("true")] {
            @if is_on { (icon!("check2")) } @else { (symbol) } (label)
        }
    }
}

/// A key as it is drawn in the lists of keys: arrows as symbols, with their name for screen readers.
/// Shown with the keys while keys of one letter or sign are switched off.
pub fn letters_off_note() -> Html {
    html! { p class="letters-off-note mt-3 text-sm text-muted" { "Keys with one letter or sign are off in the settings. The arrows, Space, Page Up, Page Down and Esc still work." } }
}

pub fn key_cap(key: &str) -> Html {
    let arrow = match key {
        "→" => Some((icon!("arrow-right"), "Right arrow")),
        "←" => Some((icon!("arrow-left"), "Left arrow")),
        "↓" => Some((icon!("arrow-down"), "Down arrow")),
        "↑" => Some((icon!("arrow-up"), "Up arrow")),
        _ => None,
    };
    match arrow {
        Some((symbol, name)) => html! { span class="key-symbol" { (symbol) span class="sr-only" { (name) } } },
        // Off with the "letters" setting; web/tailwind.css strikes them through then.
        None if key.chars().count() == 1 => html! { span class="letter-key" { (key) } },
        None => html! { (key) },
    }
}

/// A filter menu. Each option holds the address to open.
pub fn menu(label: &str, chosen: &str, values: &[(&str, usize)], address: impl Fn(&str) -> String) -> Html {
    html! {
        select class={ (MENU) " max-w-48" @if !chosen.is_empty() { " border-brand! text-fg!" } } data-go aria-label=(label) autocomplete="off" {
            option value=(address("")) { (label) ": any" }
            // Another filter can rule the chosen value out; still show what is chosen.
            @if !chosen.is_empty() && !values.iter().any(|(value, _)| *value == chosen) { option value=(address(chosen)) selected { (chosen) } }
            @for (value, count) in values { option value=(address(value)) selected[*value == chosen] { (value) " (" (count) ")" } }
        }
    }
}

/// A dot for how a source answered when it was last asked, with the details as its tooltip.
pub fn source_dot(status: &crate::status::Status) -> Html {
    use crate::status::Health;
    let (class, word) = match status.health {
        Health::Unknown => ("dot-unknown", "Not checked yet"),
        Health::Answering => ("dot-answering", "Answers"),
        Health::Slow => ("dot-slow", "Answers slowly"),
        Health::Unsure => ("dot-slow", "Did not answer once"),
        Health::Failing => ("dot-failing", "Does not answer"),
    };
    let mut details = word.to_string();
    if let Some(took) = status.took {
        details += &format!(", in {:.1} s", took.as_secs_f64());
    }
    if let Some(error) = &status.error {
        details += &format!(": {}", error.chars().take(160).collect::<String>());
    }
    if let Some(at) = status.checked.and_then(|s| jiff::Timestamp::from_second(s).ok()) {
        details += &format!(". Checked {}", at.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%-d %b, %H:%M"));
    }
    html! { span class={ "dot " (class) } role="img" aria-label=(details) title=(details) {} }
}

pub fn obi(unread: i64) -> Html {
    html! { @if unread > 0 { span class="obi" { b { (unread) } " unread" } } }
}
