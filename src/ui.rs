//! The frame around every page, its dialogs, and the parts pages share. Tailwind reads the class names here.
use crate::library::View;
use crate::locked::Locked;
use crate::settings;
use crate::settings::{Settings, Start};
use crate::suwayomi::*;
use maud::{DOCTYPE, Html, html};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::LazyLock,
};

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
    "book",
    "journal-bookmark",
    "bookmark",
    "heart",
    "star",
    "stars",
    "fire",
    "lightning",
    "hourglass-split",
    "check2-circle",
    "pause-circle",
    "archive",
    "emoji-smile",
    "emoji-laughing",
    "trophy",
    "flag",
    "tag",
    "palette",
    "rocket",
    "cup-hot",
    "droplet",
    "tree",
    "flower1",
    "gem",
    "moon-stars",
    "music-note-beamed",
    "controller",
    "globe2",
    "eye",
);

pub const CSS: &str = include_str!("../web/app.css");

pub const SW_JS: &str = include_str!("../web/sw.js");

pub const ICON_180: &[u8] = include_bytes!("../assets/icon-180.png");

pub const ICON_192: &[u8] = include_bytes!("../assets/icon-192.png");

pub const ICON_512: &[u8] = include_bytes!("../assets/icon-512.png");

/// With room around the book, for Android, which cuts icons into its own shape.
pub const ICON_MASKABLE: &[u8] = include_bytes!("../assets/icon-maskable-512.png");

/// Every script, by the name it is served under. Each page loads nav.js and offline.js, the
/// reader reader.js, and the other pages app.js and their own.
pub const SCRIPTS: [(&str, &str); 20] = [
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
    ("setup.js", include_str!("../web/setup.js")),
    ("touch.js", include_str!("../web/touch.js")),
    ("find.js", include_str!("../web/find.js")),
];

pub const MANIFEST: &str = include_str!("../web/manifest.json");

/// The rough paper behind the pages (the setting "pattern"): light and shadow only, 320 px, repeats.
pub const PAPER: &[u8] = include_bytes!("../assets/paper.webp");
pub const FONT: &[u8] = include_bytes!("../assets/fonts/m-plus-2-latin.woff2");

/// The same font's letters beyond Latin-1, such as Estonian š and ž: loaded only where used.
pub const FONT_EXT: &[u8] = include_bytes!("../assets/fonts/m-plus-2-latin-ext.woff2");

pub const ICON: &str = include_str!("../assets/logo/mangarove.svg");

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

/// With the version inside, browsers notice a new release; with the title of a push, in the
/// language of the one who opened it.
pub fn service_worker_js() -> String {
    let title = serde_json::Value::from(tr!("common-push-new-chapters"));
    format!("const VERSION = \"{}\";\nconst NEW_CHAPTERS = {title};\n{SW_JS}", *VERSION)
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

/// The same where a phone has room for the icon only; its words stay for screen readers.
pub fn act_wide(icon: Html, label: &str) -> Html {
    html! { (icon) span class="label max-md:sr-only" { (label) } }
}

/// The bar while several things are chosen: how many, what is done most, the rest behind one button.
pub fn selection_bar(label: &str, most: Html, rest: Html, done: &str) -> Html {
    html! {
        div id="selection" hidden role="toolbar" aria-label=(label) {
            span id="selection-count" class="min-w-0 flex-1 truncate px-2 text-sm font-semibold tabular-nums" aria-live="polite" {}
            (most)
            button type="button" class=(BUTTON) data-open="selection-more" aria-haspopup="dialog" aria-label=(tr!("common-more")) title=(tr!("common-more")) { (icon!("three-dots-vertical")) }
            button class=(PRIMARY) data-select="done" { (act_wide(icon!("x-lg"), done)) }
            (crate::filter_ui::panel("selection-more", &tr!("common-more"), None, html! { div class="-mx-2" { (rest) } }))
        }
    }
}

/// A line of a menu: a button as wide as the menu.
pub const MENU_LINE: &str = "side-link w-full disabled:opacity-40";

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
    Favourites,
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
    /// Work going on in the background, for the line in the menu.
    pub work: Vec<crate::work::Line>,
    /// `App::changes` when the page was made.
    pub changes: u64,
    /// Titles with chapters that came since Updates was last opened on this device.
    pub fresh: usize,
}

/// Something is on its way: the ring that turns, beside the words that say what.
pub fn spinner() -> Html {
    html! { span class="spinner inline-block size-4 shrink-0 animate-spin rounded-full border-2 border-line border-t-brand align-[-.15em]" aria-hidden="true" {} }
}

pub fn document(title: &str, scripts: &[&str], body_class: &str, frame: &Frame, body: Html) -> Html {
    let settings = &frame.settings;
    html! {
        (DOCTYPE)
        html lang=(crate::i18n::current().code) data-quality=(settings.get("quality")) data-width=(settings.get("width")) data-gap=(settings.get("gap"))
            data-ahead=(settings.get("ahead")) data-tap=(settings.get("tap")) data-bars=(settings.get("bars")) data-covers=(settings.get("covers"))
            data-labels=(settings.get("labels")) data-speed=(settings.get("speed"))
            data-autostop=(settings.get("autostop")) data-brightness=(settings.get("brightness")) data-warm=(settings.get("warm"))
            data-trim=(settings.get("trim")) data-awake=(settings.get("awake")) data-letters=(settings.get("letters")) data-select=(settings.get("select")) data-blur=(if settings.blurs() { "on" } else { "off" }) data-blur-mode=(settings.get("blur")) data-check=(settings.get("check")) data-mode=(settings.get("mode")) data-direction=(settings.get("direction")) data-theme=(settings.get("theme")) data-accent=(settings.get("accent")) data-pattern=(settings.get("pattern")) data-strength=(settings.get("strength")) data-reader-bg=(settings.get("readerbg")) data-made=(made()) data-changes=(frame.changes) data-private=(frame.privacy.mark()) data-totop=(settings.get("totop")) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover";
                // The browser's bar follows the theme; System follows the device.
                @match settings.get("theme") {
                    "light" => { meta name="theme-color" content="#f5f4ef"; },
                    "black" => { meta name="theme-color" content="#000000"; },
                    "dark" => { meta name="theme-color" content="#171a27"; },
                    "rustic" => { meta name="theme-color" content="#2b1915"; },
                    "emerald" => { meta name="theme-color" content="#1f4b3e"; },
                    _ => {
                        meta name="theme-color" content="#f5f4ef" media="(prefers-color-scheme: light)";
                        meta name="theme-color" content="#171a27" media="(prefers-color-scheme: dark)";
                    },
                }
                title { (title) }
                link rel="preload" href="/static/m-plus-2.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href={ "/static/app.css?v=" (*VERSION) };
                // Any accent but yellow: its shades, after the styles they change (src/accent.rs).
                @if let Some(accent) = settings.accent() { link id="accent-css" rel="stylesheet" href={ "/static/accent-" (accent) ".css?v=" (*VERSION) }; }
                link rel="manifest" href="/static/manifest.json" crossorigin="use-credentials";
                link rel="icon" href={ "/static/icon.svg?v=" (*VERSION) };
                link rel="apple-touch-icon" href={ "/static/icon-180.png?v=" (*VERSION) };
                // Texts for the scripts, in the page's language (web/nav.js reads them).
                script type="application/json" id="texts" { (maud::Html::from_already_escaped(crate::i18n::texts_json())) }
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
                // Shown while the next page takes long to come (web/nav.js).
                div id="opening" hidden aria-hidden="true" class="fixed inset-x-0 top-[env(safe-area-inset-top)] z-50 h-1 overflow-hidden" {
                    div class="h-full w-1/3 rounded-full bg-brand animate-[opening_1.2s_ease-in-out_infinite]" {}
                }
                // Only when Mangarove can tell: an open address, no login of its own, and a request that came without a proxy.
                @if crate::app::LISTENS_OPENLY.load(std::sync::atomic::Ordering::Relaxed) && crate::auth::get().is_none() && settings.direct && !settings.open_ok && !scripts.contains(&"reader.js") {
                    div id="open-warning" role="alert" {
                        p { (tr_html!("common-open-warning", first = html! { b { (tr!("common-open-warning-first")) } })) }
                        button type="button" class=(BUTTON) data-open-ok { (tr!("common-open-warning-ok")) }
                    }
                }
                // The optional connection check (web/offline.js): says once what is missing, and what still works.
                p id="connection" role="status" hidden {}
            }
        }
    }
}

/// Address, icon and place of each entry in `settings::PLACES`.
pub fn place_link(key: &str) -> (String, &'static str, Html, Place) {
    let (key, path) = settings::place(key).unwrap_or(settings::PLACES[0]);
    let label = crate::i18n::text_of(&format!("place-{key}"));
    let (icon, place) = match key {
        "favourites" => (icon!("star"), Place::Favourites),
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
    document(
        title,
        &[&["app.js"], scripts].concat(),
        "pb-20 md:pb-0 md:pl-60",
        frame,
        html! {
            // web/nav.js moves the focus to the page's main part.
            a class="skip" href="#main" data-skip { (tr!("common-skip")) }
            // A touch of the accent at the top, on a layer of its own.
            aside class="fixed inset-y-0 left-0 z-10 hidden w-60 border-r border-line bg-surface before:absolute before:inset-0 before:-z-10 before:bg-linear-to-b before:from-brand/15 before:to-transparent before:to-45% md:block" {
              div class="flex h-full flex-col overflow-y-auto p-3 [scrollbar-width:thin]" {
                a href=(view.address()) class="flex items-center gap-3 px-3 py-4 text-xl font-extrabold tracking-tight" {
                    img src={ "/static/icon.svg?v=" (*VERSION) } alt="" width="40" height="40" class="size-10 rounded-lg shadow-md shadow-black/30"; "Mangarove"
                }
                // Everything by name, also with Ctrl+K (web/find.js).
                button type="button" class="side-link mb-3 w-full gap-2 bg-surface px-2.5 border border-line text-sm" data-find aria-haspopup="dialog" { (icon!("search")) span class="min-w-0 flex-1 truncate text-left" { (tr!("common-find")) } kbd class="shrink-0 text-xs" { "Ctrl K" } }
                nav aria-label=(tr!("common-nav-main")) class="text-sm" {
                    div class="flex items-center" {
                        a class="side-link flex-1" href=(view.with(|v| v.category = None)) aria-current=[(in_library && view.category.is_none()).then_some("page")] {
                            (icon!("collection")) span class="flex-1" { (tr!("common-library")) } span class="tabular-nums" data-count="all" { (frame.total) }
                        }
                        @if !frame.tabs.is_empty() {
                            button class="tree-toggle" data-tree aria-controls="shelves" aria-expanded=(tree_open)
                                aria-label=(tr!("common-show-categories")) title=(tr!("common-show-categories-title")) { (icon!("chevron-down")) }
                        }
                    }
                    div id="shelves" class="tree" hidden[!tree_open] {
                        @for (count, shelf) in &frame.tabs {
                            a class="side-link" href=(view.with(|v| v.category = Some(shelf.id)))
                                aria-current=[(in_library && view.category == Some(shelf.id)).then_some("page")] {
                                (shelf_icon(shelf).unwrap_or_else(|| icon!("book")))
                                span class="flex-1 truncate" { (shelf.name) } span class="tabular-nums" data-count=(shelf.id) { (count) }
                            }
                        }
                    }
                    div class="mt-4" {
                        @for (label, path, icon, target) in &shown {
                            a class="side-link" href=(path) aria-current=[is_here(*target)] {
                                (icon) span class="flex-1" { (label) }
                                @if *target == Place::Updates { (fresh_mark(frame.fresh, "")) }
                                @if *target == Place::Downloads && frame.downloads != (0, 0) {
                                    span class="tabular-nums" title=(tr!("common-downloads-waiting-failed", waiting = frame.downloads.0, failed = frame.downloads.1)) {
                                        (frame.downloads.0) @if frame.downloads.1 > 0 { span class="text-highlight" { " · " (tr!("common-downloads-failed", count = frame.downloads.1)) } }
                                    }
                                }
                            }
                        }
                    }
                }
                div class="mt-auto pt-6 text-sm" {
                    (work_status(&frame.work, "work"))
                    (privacy_switches(frame))
                    a class="side-link" href="/settings" aria-current=[is_here(Place::Settings)] { (icon!("gear")) (tr!("common-settings")) }
                    a class="side-link" href="/settings#about" { (icon!("info-circle")) (tr!("common-about")) }
                    (sign_out(&frame.settings))
                }
              }
            }
            (body)
            nav aria-label=(tr!("common-nav-main")) class="fixed inset-x-0 bottom-0 z-10 grid grid-cols-5 border-t border-line bg-surface pb-[env(safe-area-inset-bottom)] text-xs md:hidden" {
                (tab(&view.address(), &tr!("common-library"), icon!("collection"), is_here(Place::Library), 0))
                @for (label, path, icon, target) in shown.iter().take(TABS_ON_PHONES) {
                    // Its own name is too long for the bar.
                    @let label = if *target == Place::Device { tr!("place-device-short") } else { label.clone() };
                    (tab(path, &label, icon.clone(), is_here(*target), if *target == Place::Updates { frame.fresh } else { 0 }))
                }
                @for _ in shown.len().min(TABS_ON_PHONES)..TABS_ON_PHONES { span {} }
                button data-open="more" class=(TAB) { span class="text-base" { (icon!("three-dots")) } (tr!("common-more")) }
            }
            dialog id="find" aria-label=(tr!("common-find")) class="mx-auto mt-[12dvh] w-[min(36rem,calc(100vw-2rem))] overflow-hidden p-0" {
                div class="relative border-b border-line" {
                    span class="pointer-events-none absolute inset-y-0 left-4 flex items-center text-muted" { (icon!("search")) }
                    input id="find-text" type="search" role="combobox" aria-expanded="true" aria-controls="find-list" aria-autocomplete="list" autocomplete="off" spellcheck="false" autofocus
                        placeholder=(tr!("common-find-what")) aria-label=(tr!("common-find")) class="min-h-14 w-full bg-transparent pl-12 pr-4 text-base outline-none placeholder:text-muted";
                }
                ul id="find-list" role="listbox" aria-label=(tr!("common-find")) class="max-h-[60dvh] overflow-y-auto p-2" {}
            }
            // The places that do not fit in the bottom bar.
            (dialog("more", &tr!("common-more"), html! {
                nav aria-label=(tr!("common-more")) class="-mx-2" {
                    @for (label, path, icon, target) in shown.iter().skip(TABS_ON_PHONES) {
                        a class="side-link" href=(path) { (icon) (label) @if *target == Place::Updates { (fresh_mark(frame.fresh, "ml-auto")) } }
                    }
                    (privacy_switches(frame))
                    a class="side-link" href="/settings" { (icon!("gear")) (tr!("common-settings")) }
                    a class="side-link" href="/settings#about" { (icon!("info-circle")) (tr!("common-about")) }
                    (sign_out(&frame.settings))
                }
            }))
            @if frame.privacy.exists() && !frame.privacy.is_shown { (show_private_dialog(frame)) }
            // On phones the line about background work sits above the bottom bar.
            (work_status(&frame.work, "work work-strip md:hidden"))
            // Back to the top of a long page, once scrolled far (web/app.js); the setting "totop".
            button id="to-top" type="button" hidden class="fixed right-4 z-10 grid size-11 place-items-center rounded-full border border-line bg-raised shadow-lg" aria-label=(tr!("common-to-top")) title=(tr!("common-to-top")) { (icon!("arrow-up")) }
            @if crate::pages::setup::needed() { (crate::pages::setup::walkthrough(&frame.settings)) }
        },
    )
}

/// Background work (`work`): what runs and how far it is, and what finished a short while ago.
/// web/app.js asks for it again while something runs.
pub fn work_status(lines: &[crate::work::Line], class: &str) -> Html {
    html! {
        div class=(class) data-work role="status" aria-live="polite" data-running=[lines.iter().any(|l| l.running).then_some("1")] hidden[lines.iter().all(|l| l.is_dismissed)] {
            (work_lines(lines))
        }
    }
}

pub fn work_lines(lines: &[crate::work::Line]) -> Html {
    html! {
        @for line in lines {
            div class="flex items-start gap-2" data-task=(line.id) data-running=[line.running.then_some("1")] data-failed[line.failed] hidden[line.is_dismissed] data-titles=(line.titles.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(",")) {
                span class={ "work-icon" @if line.failed { " text-highlight" } } {
                    @if line.running { (spinner()) } @else if line.failed { (icon!("exclamation-triangle")) } @else { (icon!("check2")) }
                }
                span class="min-w-0 flex-1 py-0.5" {
                    @if let Some(link) = line.link { a class="block hover:text-highlight" href=(link) { (line.text) } } @else { span class="block" { (line.text) } }
                    @if line.running && line.total > 1 { progress class="work-bar" value=(line.done) max=(line.total) aria-hidden="true" {} }
                }
                // Easy to hit with a thumb, without making the line taller.
                button type="button" class="-my-2.5 -mr-3 grid size-11 shrink-0 place-items-center text-muted hover:text-fg" data-work-dismiss aria-label=(tr!("work-dismiss")) title=(tr!("work-dismiss")) { (icon!("x-lg")) }
            }
        }
    }
}

/// Quick switches for a shared screen: private categories, and blurred covers.
fn privacy_switches(frame: &Frame) -> Html {
    let item = "side-link w-full";
    html! {
        @if frame.privacy.exists() {
            @if frame.privacy.is_shown {
                button class=(item) data-privacy="hide" title=(tr!("common-hide-private-title")) { (icon!("eye-slash")) (tr!("common-hide-private")) }
            } @else {
                button class=(item) data-open="show-private" title=(tr!("common-show-private-title")) { (icon!("eye")) (tr!("common-show-private")) }
            }
        }
        // Only when blurring is set to be done by hand (Settings, Blur covers).
        button class=(item) data-blur-switch aria-pressed=(frame.settings.blur_now) hidden[frame.settings.get("blur") != "manual"] title=(tr!("common-blur-switch-title")) {
            span class="blur-mark" { (icon!("eye-slash")) } (tr!("common-blur-switch"))
        }
    }
}

/// The way out, with who is signed in; nothing without the built-in login.
fn sign_out(settings: &Settings) -> Html {
    html! {
        @if let Some(name) = &settings.signed_in {
            form method="post" action="/logout" title=(tr!("common-signed-in", user = name)) {
                button class="side-link w-full" {
                    (icon!("box-arrow-right")) span class="shrink-0" { (tr!("common-sign-out")) }
                    span class="ml-auto min-w-0 truncate text-xs" { (name) }
                }
            }
        }
    }
}

/// Shows private categories again, with the PIN when one is set.
fn show_private_dialog(frame: &Frame) -> Html {
    dialog(
        "show-private",
        &tr!("common-show-private"),
        html! {
            form id="show-private-form" {
                @if frame.privacy.has_pin {
                    label class="grid gap-1 text-sm" {
                        "PIN"
                        input name="pin" type="password" inputmode="numeric" required maxlength=(crate::privacy::LONGEST_PIN) autocomplete="off" class={ (FIELD) " w-full" };
                    }
                }
                fieldset class="mt-4" {
                    legend class="mb-2 text-sm font-semibold" { (tr!("common-show-private-for")) }
                    div class="choices" {
                        @for (i, minutes) in crate::privacy::DURATIONS.iter().enumerate() {
                            label { input type="radio" name="minutes" value=(minutes) checked[i == 0]; span { @match minutes { 0 => (tr!("common-show-private-visit")), m => (tr!("common-minutes", count = *m)) } } }
                        }
                    }
                }
                p id="show-private-error" role="alert" hidden class="mt-3 text-sm text-highlight" {}
                div class="mt-5 flex justify-end gap-2" {
                    button type="button" class=(BUTTON) data-close { (tr!("common-cancel")) }
                    button class=(PRIMARY) { (icon!("eye")) (tr!("common-show")) }
                }
            }
        },
    )
}

pub const TAB: &str =
    "flex min-h-14 flex-col items-center justify-center gap-1 text-muted aria-[current]:font-semibold aria-[current]:text-highlight";

/// How many titles have something new, on the way to Updates.
fn fresh_mark(count: usize, place: &str) -> Html {
    html! {
        @if count > 0 {
            span data-fresh class={ "min-w-5 rounded-full bg-brand px-1.5 text-center text-xs font-bold leading-5 tabular-nums text-on-brand " (place) } title=(tr!("common-updates-fresh", count = count)) {
                span aria-hidden="true" { @if count > 99 { "99+" } @else { (count) } }
                span class="sr-only" { (tr!("common-updates-fresh", count = count)) }
            }
        }
    }
}

pub fn tab(href: &str, label: &str, icon: Html, current: Option<&str>, fresh: usize) -> Html {
    html! {
        a href=(href) aria-current=[current] class=(TAB) {
            span class="relative text-base" { (icon) (fresh_mark(fresh, "absolute -top-1.5 left-[60%]")) } span class="max-w-full truncate px-0.5" { (label) }
        }
    }
}

pub fn dialog(id: &str, title: &str, body: Html) -> Html {
    html! {
        dialog id=(id) aria-labelledby={ (id) "-title" } {
            div class="flex items-center justify-between pl-5 pr-2 pt-2" {
                h2 id={ (id) "-title" } class="text-lg font-bold" { (title) }
                button class=(BUTTON) data-close aria-label=(tr!("common-close")) { (icon!("x-lg")) }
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
                    button id="ask-no" type="button" class={ (BUTTON) " border border-line" } data-close { (tr!("common-cancel")) }
                    button id="ask-yes" value="yes" class=(PRIMARY) { (tr!("common-ok")) }
                }
            }
        }
    }
}

/// A title from a private category, while those are out of sight. Says nothing about the title.
pub fn out_of_sight(frame: &Frame) -> Html {
    layout(
        &tr!("common-out-of-sight"),
        Place::Manga,
        frame,
        &crate::library::View::default(),
        &[],
        html! {
            main class="max-w-xl px-3 pt-6 sm:px-6" {
                h1 class="text-xl font-bold" { (tr!("common-out-of-sight")) }
                p class="mt-2 text-muted" { (tr!("common-out-of-sight-text")) }
                div class="mt-4 flex gap-2" {
                    button class=(PRIMARY) data-open="show-private" { (icon!("eye")) (tr!("common-show-private")) }
                    a class=(BUTTON) href=(frame.settings.library.address()) { (icon!("collection")) (tr!("common-go-to-library")) }
                }
            }
        },
    )
}

/// The symbol of each setting of `settings::ALL`, so the list reads at a glance.
pub fn setting_icon(key: &str) -> Html {
    match key {
        "theme" => icon!("circle-half"),
        "accent" => icon!("palette"),
        "pattern" => icon!("flower1"),
        "strength" => icon!("droplet"),
        "readerbg" => icon!("palette"),
        "quality" => icon!("image"),
        "mode" => icon!("files"),
        "direction" => icon!("arrow-left-right"),
        "width" => icon!("arrows"),
        "gap" => icon!("distribute-vertical"),
        "ahead" => icon!("skip-forward"),
        "tap" => icon!("hand-index-thumb"),
        "bars" => icon!("window"),
        "covers" => icon!("grid"),
        "chapters" => icon!("sort-down"),
        "speed" => icon!("speedometer2"),
        "autostop" => icon!("stopwatch"),
        "check" => icon!("wifi"),
        "blur" => icon!("eye-slash"),
        "labels" => icon!("type"),
        "totop" => icon!("arrow-up"),
        "brightness" => icon!("brightness-high"),
        "warm" => icon!("thermometer-sun"),
        "trim" => icon!("crop"),
        "awake" => icon!("display"),
        "letters" => icon!("keyboard"),
        "select" => icon!("cursor-text"),
        "lang" => icon!("globe"),
        _ => icon!("sliders"),
    }
}

/// The reader's settings in groups: tabs in the reader itself, and on the Settings page a box each,
/// folded until opened; a folded box says what is chosen in it. Settings that do not apply to the reading mode are hidden by
/// web/tailwind.css (`data-setting`, `data-group`). The page names each `group-<key>`
/// (locales/en/settings.ftl).
const READER_GROUPS: [(&str, &[&str]); 5] = [
    ("pages", &["mode", "direction", "width", "gap"]),
    ("light", &["brightness", "warm", "readerbg"]),
    ("images", &["quality", "trim", "ahead"]),
    ("scroll", &["tap", "speed", "autostop"]),
    ("screen", &["bars", "awake", "letters", "select"]),
];

/// A choice as a folded box names it: "Normal width", "No gap", "Full brightness".
fn summary_part(setting: &settings::Setting, value: &str) -> String {
    let number = value.parse::<f64>().unwrap_or(0.0);
    match setting.key {
        "width" => tr!("settings-summary-width", value = value),
        "gap" => tr!("settings-summary-gap", value = value),
        "brightness" => tr!("settings-summary-brightness", value = number),
        "warm" => tr!("settings-summary-warm", value = value),
        "readerbg" => tr!("settings-summary-readerbg", value = value),
        "quality" => tr!("settings-summary-quality", value = value),
        "trim" => tr!("settings-summary-trim", value = value),
        "ahead" => tr!("settings-summary-ahead", value = value),
        "speed" => tr!("settings-summary-speed", count = number),
        "autostop" => tr!("settings-summary-autostop", value = value),
        "tap" => tr!("settings-summary-tap", value = value),
        "bars" => tr!("settings-summary-bars", value = value),
        "awake" => tr!("settings-summary-awake", value = value),
        "letters" => tr!("settings-summary-letters", value = value),
        "select" => tr!("settings-summary-select", value = value),
        _ => setting.option_label(value),
    }
}

/// What is chosen in a group, for its folded box: "Long strip, Normal width, No gap".
fn group_summary(chosen: &settings::Settings, keys: &[&str]) -> String {
    let is_strip = chosen.get("mode") == "strip";
    keys.iter()
        .filter(|key| !(**key == "direction" && is_strip) && !(matches!(**key, "gap" | "tap") && !is_strip))
        .filter_map(|key| settings::ALL.iter().find(|s| s.key == *key))
        .filter_map(|setting| {
            setting.options.iter().find(|(value, _)| *value == chosen.get(setting.key)).map(|(value, _)| summary_part(setting, value))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn group_icon(key: &str) -> Html {
    match key {
        "pages" => icon!("files"),
        "light" => icon!("brightness-high"),
        "images" => icon!("image"),
        "scroll" => icon!("speedometer2"),
        _ => icon!("display"),
    }
}

/// The reader's own accent colour, shown while it is the one chosen. The note shows when the
/// accent's stylesheet says the colour had to change (src/accent.rs).
fn accent_own(chosen: &Settings) -> Html {
    let colour = format!("#{}", chosen.accent_own.as_deref().unwrap_or("7db4f7"));
    html! {
        div id="accent-own-field" class="mt-2" {
            label class="flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                input id="accent-own" type="color" value=(colour) autocomplete="off" class="h-9 w-12 cursor-pointer rounded border border-line bg-canvas";
                span { (tr!("settings-accent-own")) }
            }
            p id="accent-adjusted" class="mt-1 text-xs text-muted" { (tr!("settings-accent-adjusted")) }
        }
    }
}

/// A page in small, in the colours of a theme and the accent chosen.
fn theme_card(theme: &str, place: &str) -> Html {
    html! {
        span class={ "theme-card small absolute inset-0 flex bg-canvas " (place) } data-theme=(theme) {
            span class="flex w-8 flex-col gap-1.5 bg-surface p-1.5 pt-2.5" {
                span class="h-1.5 rounded-full bg-(--chosen)" {}
                @for _ in 0..3 { span class="h-1 rounded-full bg-raised" {} }
            }
            span class="flex-1 p-2" {
                span class="block h-2 w-12 rounded-full bg-fg" {}
                span class="mt-1 block h-1 w-16 rounded-full bg-muted" {}
                span class="mt-2 grid grid-cols-3 gap-1.5" {
                    @for _ in 0..3 { span class="flex h-11 flex-col justify-end rounded-xs border border-line bg-raised pb-1.5" { span class="h-2 bg-(--chosen)" {} } }
                }
            }
        }
    }
}

/// Choices with a picture, side by side.
const CARDS: &str = "cards -mx-1 flex snap-x scroll-px-1 gap-3 overflow-x-auto px-1 pt-1 pb-3 [scrollbar-width:thin]";

/// One choice with a picture, and the button that shows it as large as the screen.
fn picture_choice(name: &str, value: &str, is_chosen: bool, label: &str, picture: Html) -> Html {
    html! {
        div class="relative" {
            label class="relative block cursor-pointer text-sm text-muted has-checked:font-semibold has-checked:text-fg" {
                input type="radio" name=(name) value=(value) autocomplete="off" checked[is_chosen] class="peer absolute opacity-0";
                span class="relative block h-24 overflow-hidden rounded-lg border border-line peer-checked:outline-2 peer-checked:outline-offset-2 peer-checked:outline-highlight peer-focus-visible:outline-4 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-highlight" aria-hidden="true" { (picture) }
                span class="mt-2 block truncate text-center" { (label) }
            }
            button type="button" data-look=(name) data-value=(value) aria-label=(tr!("settings-look-at", name = label)) title=(tr!("settings-look"))
                class="absolute right-1 top-1 grid size-8 cursor-pointer place-items-center rounded-md bg-surface/90 text-xs text-fg hover:bg-raised" { (icon!("arrows-fullscreen")) }
        }
    }
}

/// The patterns, each on the colours of the page.
fn pattern_cards(setting: &settings::Setting, chosen: &Settings) -> Html {
    html! {
        div class=(CARDS) {
            @for (value, _) in setting.options {
                div class="w-36 shrink-0 snap-start" data-card=(value) {
                    (picture_choice("pattern", value, chosen.get("pattern") == *value, &setting.option_label(value), html! {
                        span class="theme-card small absolute inset-0 bg-canvas" data-pattern=(value) {}
                    }))
                }
            }
        }
    }
}

/// How strong the pattern is. The page behind and the previews follow while it moves (web/settings.js).
fn strength_slider(setting: &settings::Setting, chosen: &Settings) -> Html {
    let now = chosen.get(setting.key);
    let value = |at: Option<&(&'static str, ())>| at.map_or("", |(value, ())| *value);
    html! {
        div class="flex min-h-11 items-center gap-4" {
            input id="strength" type="range" name=(setting.key) min=(value(setting.options.first())) max=(value(setting.options.last())) step="25" value=(now) autocomplete="off"
                aria-label=(setting.label()) aria-valuetext=(setting.option_label(now)) class="h-11 min-w-0 flex-1 cursor-pointer accent-highlight";
            output for="strength" class="w-12 text-right text-sm tabular-nums text-muted" { (setting.option_label(now)) }
        }
    }
}

/// Themes as large as the screen, one beside the other, on titles of the library; the accent and
/// the pattern are tried there too, and nothing changes before "Use this" (web/settings.js).
pub fn look_dialog(chosen: &Settings) -> Html {
    let find = |key: &str| settings::ALL.iter().find(|s| s.key == key);
    html! {
        dialog id="look" aria-label=(tr!("settings-look")) class="m-0 h-dvh max-h-none w-screen max-w-none overflow-hidden rounded-none border-0 p-0" {
            div class="flex h-full flex-col" {
                div id="look-pages" tabindex="0" aria-label=(tr!("settings-look")) class="flex min-h-0 flex-1 snap-x snap-mandatory overflow-x-auto overscroll-x-contain [scrollbar-width:none]" {
                    @if let Some(theme) = find("theme") {
                        @for (value, _) in theme.options {
                            section class="theme-card relative w-full shrink-0 snap-center snap-always overflow-hidden bg-canvas text-fg" data-theme=(value) data-name=(theme.option_label(value)) aria-label=(theme.option_label(value)) {
                                (sample_page())
                            }
                        }
                    }
                }
                div class="border-t border-line bg-surface px-3 pt-2 pb-[calc(.75rem+env(safe-area-inset-bottom))]" {
                    div class="mx-auto flex max-w-5xl flex-wrap items-center justify-center gap-x-4 gap-y-2" {
                        div class="flex basis-full items-center sm:basis-auto" {
                            button type="button" class=(BUTTON) data-look-step="-1" aria-label=(tr!("settings-look-before")) { (icon!("chevron-left")) }
                            p id="look-name" class="min-w-32 flex-1 text-center font-bold" aria-live="polite" {}
                            button type="button" class=(BUTTON) data-look-step="1" aria-label=(tr!("settings-look-after")) { (icon!("chevron-right")) }
                        }
                        div id="look-accents" role="group" aria-label=(crate::i18n::text_of("setting-accent")) class="flex" {
                            @for (colour, _) in crate::accent::READY {
                                @let name = crate::i18n::text_of(&format!("setting-accent-{colour}"));
                                button type="button" data-look-accent=(colour) aria-label=(name) title=(name) aria-pressed="false" class=(DOT) { i class="swatch" data-swatch=(colour) {} }
                            }
                        }
                        div class="flex basis-full gap-1 sm:basis-auto" {
                            @if let Some(pattern) = find("pattern") {
                                select id="look-pattern" aria-label=(pattern.label()) autocomplete="off" class={ (MENU) " min-w-0 flex-1 sm:flex-none" } {
                                    @for (value, _) in pattern.options { option value=(value) selected[chosen.get("pattern") == *value] { (pattern.option_label(value)) } }
                                }
                            }
                            button type="button" class=(BUTTON) data-close { (tr!("common-close")) }
                            button type="button" class=(PRIMARY) id="look-use" { (icon!("check2")) (tr!("settings-look-use")) }
                        }
                    }
                }
            }
        }
    }
}

/// What the previews show: a library of a few titles, filled in by web/settings.js.
fn sample_page() -> Html {
    html! {
        div inert class="mx-auto max-w-4xl px-4 pt-[calc(1rem+env(safe-area-inset-top))] sm:px-8 sm:pt-8" {
            div class="flex items-center gap-4" {
                p class="text-2xl font-extrabold tracking-tight" { (tr!("common-library")) }
                span class="flex min-h-11 flex-1 items-center gap-3 rounded-md border border-line bg-surface px-3 text-sm text-muted" { (icon!("search")) (tr!("common-find-what")) }
            }
            div class="mt-4 flex items-center gap-3 rounded-lg bg-surface p-3" {
                span class="min-w-0 flex-1" {
                    span class="block truncate font-semibold" data-sample-name {}
                    span class="block truncate text-sm text-muted" { (tr!("library-resume-unread", count = 3)) }
                }
                span class="inline-flex min-h-11 items-center gap-2 rounded-md bg-(--chosen) px-4 text-sm font-semibold text-on-brand" { (icon!("play-fill")) (tr!("library-continue-reading")) }
            }
            div class="mt-5 grid grid-cols-3 gap-3 sm:grid-cols-5 sm:gap-5" {
                @for unread in [3, 0, 12, 1, 0, 5, 2, 0, 8, 0] {
                    span data-sample {
                        span class="cover relative block aspect-2/3 rounded-xs bg-raised" {
                            (obi(unread))
                        }
                        span class="mt-2 line-clamp-2 text-sm leading-snug" data-sample-name {}
                    }
                }
            }
        }
    }
}

/// An accent to tap.
const DOT: &str =
    "grid size-8 cursor-pointer place-items-center rounded-full border-2 border-transparent hover:border-line aria-pressed:border-fg";

/// The themes as small pages side by side.
fn theme_cards(setting: &settings::Setting, chosen: &Settings) -> Html {
    let theme = chosen.get("theme");
    html! {
        div id="themes" class=(CARDS) {
            @for (value, _) in setting.options {
                @let label = setting.option_label(value);
                div class="w-36 shrink-0 snap-start" data-card=(value) {
                    (picture_choice("theme", value, theme == *value, &label, html! {
                        // System is light or dark, as the device is: half of each.
                        @if *value == "system" { (theme_card("light", "")) (theme_card("dark", "[clip-path:polygon(100%_0,100%_100%,0_100%)]")) } @else { (theme_card(value, "")) }
                    }))
                }
            }
        }
    }
}

/// The accent colours as a grid of dots, for whichever theme is chosen; the last is the reader's own.
fn accent_dots(setting: &settings::Setting, chosen: &Settings) -> Html {
    html! {
        div class="grid w-fit grid-cols-5 gap-2 sm:grid-cols-9" {
            @for (value, _) in setting.options {
                @let name = setting.option_label(value);
                label title=(name) class="grid size-11 cursor-pointer place-items-center rounded-full border-2 border-transparent hover:border-line has-checked:border-fg has-focus-visible:outline-4 has-focus-visible:outline-offset-2 has-focus-visible:outline-highlight" {
                    input type="radio" name=(setting.key) value=(value) autocomplete="off" checked[chosen.get(setting.key) == *value] aria-label=(name) class="absolute opacity-0";
                    i class="swatch size-7" data-swatch=(value) {}
                }
            }
        }
        (accent_own(chosen))
    }
}

/// The settings kept in this device's cookies. `reader_only`: the short set the reader offers.
pub fn device_settings(frame: &Frame, reader_only: bool) -> Html {
    let chosen = &frame.settings;
    let start = chosen.start.value();
    let field = |setting: &settings::Setting| {
        html! {
            fieldset class={ "mt-4" @if setting.key == "strength" { " in-data-[pattern=off]:hidden" } } data-setting=(setting.key) {
                legend class="setting-legend" { (setting_icon(setting.key)) (setting.label()) }
                @if setting.key == "theme" { (theme_cards(setting, chosen)) }
                @else if setting.key == "accent" { (accent_dots(setting, chosen)) }
                @else if setting.key == "pattern" { (pattern_cards(setting, chosen)) }
                @else if setting.key == "strength" { (strength_slider(setting, chosen)) }
                // More than fit side by side on a phone.
                @else if matches!(setting.key, "lang" | "check" | "quality") {
                    div class={ "relative flex items-center" @if reader_only { " w-48" } } {
                        select name=(setting.key) autocomplete="off" aria-label=(setting.label()) class={ (MENU) " w-full" } {
                            @for (value, _) in setting.options { option value=(value) selected[chosen.get(setting.key) == *value] data-summary=(summary_part(setting, value)) { (setting.option_label(value)) } }
                        }
                    }
                } @else {
                    div class="choices" {
                        @for (value, _) in setting.options {
                            label { input type="radio" name=(setting.key) value=(value) autocomplete="off" checked[chosen.get(setting.key) == *value]
                                data-summary=(summary_part(setting, value)); span { (setting.option_label(value)) } }
                        }
                    }
                }
                @if setting.key == "tap" { p class="tap-note mt-2 text-xs text-muted" { (tr!("settings-tap-note")) } }
            }
        }
    };
    let choices = |reader: bool| {
        html! {
            @if !reader {
                @for setting in settings::ALL.iter().filter(|s| !s.reader) { (field(setting)) }
            } @else {
                @for (key, keys) in READER_GROUPS {
                    @let body = html! {
                        @for setting in keys.iter().filter_map(|k| settings::ALL.iter().find(|s| s.key == *k)) { (field(setting)) }
                        // In the reader, how the pages of this title look can be kept for it alone.
                        @if let Some((title, own)) = chosen.title.filter(|_| reader_only && key == "pages") {
                            label class="mt-3 flex min-h-11 cursor-pointer items-center gap-3 text-sm" {
                                input id="own-layout" type="checkbox" autocomplete="off" data-title=(title) checked[own]
                                    data-defaults=(settings::PER_TITLE.map(|key| settings::ALL.iter().find(|s| s.key == key).map_or("", |s| s.default)).join("-"));
                                span { (tr!("settings-own-layout")) }
                            }
                        }
                    };
                    @if reader_only {
                        div id={ "reader-panel-" (key) } role="tabpanel" aria-labelledby={ "reader-tab-" (key) } data-group=(key) hidden[key != "pages"] { (body) }
                    } @else { details class="setting-group" data-group=(key) {
                        summary {
                            (group_icon(key))
                            span class="min-w-0 flex-1" {
                                span class="block" { (crate::i18n::text_of(&format!("group-{key}"))) }
                                span class="group-summary block truncate text-xs font-normal text-muted" { (group_summary(chosen, keys)) }
                            }
                            (icon!("chevron-down"))
                        }
                        div class="pb-4" { (body) }
                    } }
                }
            }
        }
    };
    html! {
        form id="settings-form" {
            @if !reader_only {
                details id="device" class=(PART) {
                    (section_head(icon!("phone"), &tr!("settings-section-device")))
                    p class="text-sm text-muted" { (tr!("settings-device-note")) }
                    fieldset class="mt-5" {
                        legend class="setting-legend" { (icon!("house")) (tr!("settings-start")) }
                        select name="start" class={ (MENU) " w-full" } autocomplete="off" aria-label=(tr!("settings-start")) {
                            option value="library" selected[chosen.start == Start::Library] { (tr!("settings-start-library")) }
                            @for (_, shelf) in &frame.tabs {
                                option value=(Start::Category(shelf.id).value()) selected[start == Start::Category(shelf.id).value()] { (tr!("settings-start-category", name = &shelf.name)) }
                            }
                            @if let Start::Category(id) = chosen.start {
                                @if !frame.tabs.iter().any(|(_, c)| c.id == id) { option value=(start) selected { (tr!("settings-start-a-category")) } }
                            }
                            @for key in settings::START_PLACES.iter().filter(|key| settings::offered(key)) {
                                option value=(key) selected[start == *key] { (place_link(key).0) }
                            }
                        }
                    }
                    (choices(false))
                }
            }
            @if reader_only {
                section id="reader" { (choices(true)) }
            } @else {
                details id="reader" class=(PART) {
                    (section_head(icon!("book"), &tr!("settings-section-reader")))
                    p class="text-sm text-muted" { (tr!("settings-reader-note")) }
                    (choices(true))
                }
            }
        }
    }
}

/// A part of a page that folds into one line (web/app.js), kept as it was left on the device.
pub struct Fold<'a> {
    /// Its name in the cookie; the page has it as `fold-<key>`.
    pub key: &'a str,
    pub symbol: Html,
    pub name: &'a str,
    /// Beside or under the name: how many, and what needs a look.
    pub note: Html,
    /// On wide screens too; otherwise the part always shows there, without the line.
    pub everywhere: bool,
    pub is_open: bool,
}

impl Fold<'_> {
    pub fn around(self, body: Html) -> Html {
        let id = format!("fold-{}", self.key);
        html! {
            h2 class={ "mt-3" @if !self.everywhere { " md:hidden" } } {
                button type="button" class="flex min-h-14 w-full items-center gap-3 rounded-md bg-surface px-3 text-left"
                    data-phone-fold=(id) data-keep=(self.key) aria-controls=(id) aria-expanded=(self.is_open) {
                    (self.symbol)
                    span class="min-w-0 flex-1" { span class="font-medium" { (self.name) } (self.note) }
                    (icon!("chevron-down"))
                }
            }
            div id=(id) class={ @if self.everywhere { "tools-all" } @else { "tools" } @if self.is_open { " tools-open" } } {
                div class="phone-fold" { (body) }
            }
        }
    }
}

/// How many things a folded part holds, after its name.
pub fn fold_count(count: usize) -> Html {
    html! { " " span class="tabular-nums text-muted" { (count) } }
}

/// Parts of Settings that belong together, joined in one list.
pub const PARTS: &str = "settings-group mt-5 overflow-hidden rounded-xl border border-line bg-surface \
                         has-data-current:mt-0 has-data-current:overflow-visible has-data-current:rounded-none has-data-current:border-0 has-data-current:bg-transparent \
                         not-has-[.settings-section:not([hidden])]:hidden";

/// A part of Settings: a line in the list, which opens as a page of its own (web/settings.js). Where
/// searching finds something, it folds out in the list.
pub const PART: &str = "settings-section group/part border-line px-4 not-first:border-t open:pb-5 data-current:border-0 data-current:px-0";

/// The line of such a part, and the heading with the way back once it is open.
pub fn section_head(symbol: Html, title: &str) -> Html {
    html! {
        summary class="-mx-4 flex min-h-14 cursor-pointer list-none items-center gap-3 px-4 -outline-offset-2 hover:bg-raised group-open/part:mb-3 \
                       group-data-current/part:mx-0 group-data-current/part:min-h-11 group-data-current/part:px-0 group-data-current/part:hover:bg-transparent" {
            span class={ "hidden group-data-current/part:inline-flex " (BACK) } { (icon!("chevron-left")) }
            h2 class="flex min-w-0 flex-1 items-center gap-3 font-medium group-data-current/part:text-2xl group-data-current/part:font-bold group-data-current/part:tracking-tight" {
                span class="text-highlight group-data-current/part:hidden" { (symbol) } span { (title) }
            }
            span class="text-muted transition-transform group-open/part:rotate-90 group-data-current/part:hidden motion-reduce:transition-none" { (icon!("chevron-right")) }
        }
    }
}

/// The reader's short settings, so changing one does not leave the chapter: a sheet at the bottom on
/// phones and a panel under the gear elsewhere, with the page in sight above or beside it. Its tabs
/// are at the lower edge, by the thumb, and stay in place when a part is shorter (web/reader.js).
pub fn reader_settings_dialog(frame: &Frame) -> Html {
    let tab = |key: &str| match key {
        "images" => tr!("settings-tab-images"),
        "screen" => tr!("settings-tab-screen"),
        "more" => tr!("settings-tab-more"),
        _ => crate::i18n::text_of(&format!("group-{key}")),
    };
    html! {
        dialog id="settings" class="sheet" aria-labelledby="settings-title" {
            div class="sheet-head" {
                h2 id="settings-title" class="min-w-0 flex-1 truncate font-bold" { (tr!("settings-reader-dialog")) }
                // Bookmark, keep and full screen, on phones (web/reader.js moves them here).
                div id="reader-actions" class="contents" {}
                button class=(BUTTON) data-close aria-label=(tr!("common-close")) { (icon!("x-lg")) }
            }
            div class="sheet-body" {
                (device_settings(frame, true))
                div id="reader-panel-more" role="tabpanel" aria-labelledby="reader-tab-more" class="grid justify-items-start" hidden {
                    // web/reader.js points it at the chapter being read.
                    a id="at-source" class={ (BUTTON) " -ml-3" } target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) (tr!("settings-reader-at-source")) }
                    button class={ (BUTTON) " -ml-3" } data-open="keys" { (icon!("keyboard")) (tr!("settings-reader-keys")) }
                    a class={ (BUTTON) " -ml-3" } href="/settings" { (icon!("gear")) (tr!("settings-reader-all")) }
                }
            }
            div id="reader-tabs" role="tablist" aria-labelledby="settings-title" {
                @for key in READER_GROUPS.iter().map(|(key, _)| *key).chain(["more"]) {
                    button type="button" role="tab" id={ "reader-tab-" (key) } aria-controls={ "reader-panel-" (key) } data-group=(key)
                        aria-selected=(key == "pages") tabindex=(if key == "pages" { "0" } else { "-1" }) autofocus[key == "pages"] {
                        (if key == "more" { icon!("three-dots") } else { group_icon(key) })
                        span { (tab(key)) }
                    }
                }
            }
        }
    }
}

/// Order and hide the places in the menu. web/nav.js keeps the result in a cookie.
pub fn menu_editor(settings: &Settings) -> Html {
    html! {
        p class="text-sm text-muted" { (tr!("settings-menu-note")) }
        ol id="sidebar-order" class="mt-4" {
            @for (key, is_shown) in settings.sidebar.iter().filter(|(key, _)| settings::offered(key)) {
                @let (label, _, icon, _) = place_link(key);
                li class="flex items-center gap-1 border-b border-line" data-key=(key) {
                    label class="flex min-h-11 flex-1 cursor-pointer items-center gap-3 text-sm" {
                        input type="checkbox" class="size-5 accent-brand" autocomplete="off" checked[*is_shown];
                        span class="text-muted" { (icon) } (label)
                    }
                    button type="button" class=(BUTTON) data-step="-1" aria-label=(tr!("settings-menu-up", place = &label)) { (icon!("arrow-up")) }
                    button type="button" class=(BUTTON) data-step="1" aria-label=(tr!("settings-menu-down", place = &label)) { (icon!("arrow-down")) }
                }
            }
        }
        div class="mt-6 flex items-center justify-between" {
            button type="button" class={ (BUTTON) " -ml-3" } id="sidebar-reset" { (tr!("settings-menu-reset")) }
            button type="button" class=(PRIMARY) id="sidebar-save" { (tr!("settings-menu-save")) }
        }
    }
}

pub const REPOSITORY: &str = "https://github.com/Gren-95/mangarove";

pub const WEBSITE: &str = "https://gren-95.github.io/mangarove-site/";

pub const DONATE: &str = "https://paypal.me/gren9559";

/// The keys About lists, each with what it does.
fn shortcuts() -> [(Html, String); 6] {
    let one = |key: &str| html! { kbd { (key_cap(key)) } };
    let either = |first: &str, second: &str| tr_html!("common-key-either", first = one(first), second = one(second));
    [
        (one("/"), tr!("common-shortcut-search")),
        (either("n", "→"), tr!("common-shortcut-next")),
        (either("p", "←"), tr!("common-shortcut-previous")),
        (one("s"), tr!("common-shortcut-scroll")),
        (one(&tr!("common-key-minus-and-plus")), tr!("common-shortcut-speed")),
        (one(&tr!("common-key-esc")), tr!("common-shortcut-leave")),
    ]
}

/// A mangrove on its roots, `size` 1 being 200 high, with the waterline at 0.
fn mangrove(x: i32, size: f32) -> Html {
    html! {
        g transform={ "translate(" (x) " 250) scale(" (size) ")" } {
            g class="fill-none stroke-(--tree)" stroke-linecap="round" {
                path stroke-width="13" d="M0 -58C-4 -88 6 -108 0 -140" {}
                path stroke-width="7" d="M-2 -104C-22 -118 -34 -126 -46 -140M3 -112C20 -124 32 -130 48 -142" {}
                path stroke-width="6" d="M0 -62C-16 -52 -24 -30 -27 8M0 -62C16 -52 24 -30 27 8M0 -72C-34 -62 -50 -32 -56 8M0 -72C34 -62 50 -32 56 8M0 -82C-54 -74 -78 -36 -86 8M0 -82C54 -74 78 -36 86 8M0 -58V8" {}
            }
            g class="fill-(--tree)" {
                @for (cx, cy, rx, ry) in [(-62, -146, 44, 24), (60, -148, 46, 25), (0, -152, 58, 28), (-34, -172, 46, 26), (36, -174, 46, 26), (0, -192, 38, 20)] {
                    ellipse cx=(cx) cy=(cy) rx=(rx) ry=(ry) {}
                }
            }
        }
    }
}

/// What Mangarove is named after, in the colours of the theme, with its volume in front. The band
/// around the volume says the version.
fn about_scene() -> Html {
    html! {
        div class="group/scene relative h-60 overflow-hidden rounded-xl border border-line bg-linear-to-b from-raised to-surface sm:h-72" {
            svg class="absolute inset-0 size-full" viewBox="0 0 800 320" preserveAspectRatio="xMidYMax slice" aria-hidden="true" {
                g class="fill-highlight/50" {
                    @for (cx, cy, r) in [(210, 40, 2), (300, 86, 1), (352, 34, 2), (430, 62, 1), (478, 24, 2), (640, 48, 1), (688, 96, 2), (120, 78, 2), (60, 30, 1), (742, 30, 2)] { circle cx=(cx) cy=(cy) r=(r) {} }
                }
                circle class="fill-brand motion-safe:animate-[moonrise_1.4s_ease-out]" cx="512" cy="84" r="40" {}
                g class="[--tree:color-mix(in_oklab,var(--color-fg)_12%,var(--color-raised))]" { (mangrove(330, 0.62)) (mangrove(690, 0.7)) (mangrove(60, 0.66)) }
                // Solid, as it stands before the moon.
                g class="[--tree:color-mix(in_oklab,var(--color-fg)_32%,var(--color-raised))]" { (mangrove(590, 1.02)) }
                rect class="fill-canvas/80" y="250" width="800" height="70" {}
                // The moon on the water, then the ripples.
                g class="fill-brand/45" {
                    @for (x, y, width) in [(470, 260, 84), (482, 272, 60), (476, 284, 72), (492, 296, 40), (486, 308, 52)] { rect x=(x) y=(y) width=(width) height="4" rx="2" {} }
                }
                path class="fill-none stroke-fg/20" stroke-width="2" stroke-linecap="round" d="M40 268h70M150 288h110M300 264h60M350 304h80M600 276h90M660 298h70M730 262h40M20 306h60" {}
            }
            // The volume of the icon, as thick as the one on a title's page.
            div class="book absolute bottom-7 left-6 aspect-[232/376] w-24 rounded-[2px_4px_4px_2px] bg-[#eeecf3] transition-transform duration-500 group-hover/scene:-translate-y-1 group-hover/scene:-rotate-2 sm:left-12 sm:w-30 motion-reduce:transition-none" {
                span class="absolute right-[18%] top-[11%] flex h-[42%] w-[20%] items-center justify-center rounded-xs bg-[#171a27] text-[0.6rem] font-bold tracking-widest text-[#eeecf3] [writing-mode:vertical-rl] sm:text-xs" aria-hidden="true" { "Mangarove" }
                span class="absolute -inset-x-1 bottom-[13%] z-1 flex h-[23%] items-center justify-center rounded-xs bg-brand text-sm font-extrabold tabular-nums text-on-brand shadow-md sm:text-base" { span class="sr-only" { "Mangarove " } (env!("CARGO_PKG_VERSION")) }
            }
        }
    }
}

pub fn about(facts: Html) -> Html {
    let tile = |href: String, symbol: Html, label: &str, size: &str| {
        html! {
            a class={ "flex min-h-14 items-center gap-3 rounded-lg border border-line bg-surface px-3.5 py-2 text-sm font-medium hover:border-highlight hover:bg-raised " (size) } href=(href) target="_blank" rel="noopener" {
                span class="text-lg text-highlight" { (symbol) } span class="min-w-0" { (label) }
            }
        }
    };
    html! {
        (about_scene())
        p class="mt-5 text-lg font-semibold" { (tr!("common-about-text")) }
        nav class="mt-5 grid grid-cols-2 gap-2 sm:grid-cols-3" aria-label=(tr!("common-about")) {
            (tile(WEBSITE.into(), icon!("globe2"), &tr!("common-about-website"), ""))
            (tile(format!("{REPOSITORY}/releases/tag/v{}", env!("CARGO_PKG_VERSION")), icon!("stars"), &tr!("common-about-new"), ""))
            (tile(REPOSITORY.into(), icon!("window"), &tr!("common-about-source"), ""))
            (tile(format!("{REPOSITORY}/issues"), icon!("bug"), &tr!("common-about-report"), ""))
            (tile(DONATE.into(), icon!("cup-hot"), &tr!("common-about-donate"), "col-span-2"))
        }
        dl id="about-facts" class="facts mt-6" { (facts) }
        // Of use only where there are keys.
        div class="pointer-coarse:hidden" {
            h3 class="mt-6 border-t border-line pt-5 font-semibold" { (tr!("common-about-keyboard")) }
            dl class="facts" {
                @for (keys, action) in shortcuts() {
                    dt { (action) }
                    dd { (keys) }
                }
            }
            (letters_off_note())
        }
        p class="mt-6 border-t border-line pt-4 text-sm text-muted" { (tr!("common-about-license")) }
    }
}

pub fn about_facts(server: Option<&str>, frame: &Frame) -> Html {
    html! {
        dt { "Mangarove" } dd { (env!("CARGO_PKG_VERSION")) }
        dt { "Suwayomi" } dd { (server.map_or_else(|| tr!("common-about-not-answering"), str::to_string)) }
        @if let Some(version) = server.filter(|v| !crate::suwayomi::is_tested(v)) {
            dd class="col-span-2 text-left text-highlight" {
                (tr!("common-about-untested", oldest = crate::suwayomi::TESTED.0.to_string(), newest = crate::suwayomi::TESTED.1.to_string(), version = version))
            }
        }
        @let missing = crate::suwayomi::NOT_UNDERSTOOD.locked().clone();
        @if !missing.is_empty() {
            dd class="col-span-2 text-left text-highlight" { (tr!("common-about-not-understood", fields = missing.join(", "))) }
        }
        dt { (tr!("common-library")) } dd { (tr!("common-titles", count = frame.total)) }
    }
}

pub fn failure(cause: &str) -> Html {
    use crate::failure::Why;
    let why = Why::of(cause);
    let title = match why {
        Why::SuwayomiLogin => why.title().to_string(),
        Why::SuwayomiDown => tr!("common-failure-unreachable"),
        _ => tr!("common-failure-title"),
    };
    document(
        &title,
        &["app.js"],
        "",
        &Frame::default(),
        html! {
            main class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
                h1 class="text-2xl font-bold" { (title) }
                @match why {
                    Why::SuwayomiLogin => { p class="text-muted" { (why.advice()) } }
                    Why::SuwayomiDown => {
                        p class="text-muted" {
                            (tr_html!("common-failure-down", address = html! { code class="break-all text-fg" { (crate::app::suwayomi_address_shown()) } }))
                        }
                        ul class="list-disc space-y-1 pl-5 text-sm text-muted" {
                            li { (tr!("common-failure-down-starting")) }
                            li { (tr!("common-failure-down-address")) }
                            li { (tr!("common-failure-down-login")) }
                        }
                    }
                    _ => { p class="text-muted" { (crate::failure::said(cause)) } (crate::failure::details(cause)) }
                }
                div class="flex gap-2" {
                    button class=(PRIMARY) data-reload { (icon!("arrow-clockwise")) (tr!("common-try-again")) }
                    a class=(BUTTON) href=(View::default().address()) { (icon!("collection")) (tr!("common-go-to-library")) }
                }
            }
        },
    )
}

pub const CHIP: &str = "inline-flex min-h-11 shrink-0 items-center gap-2 rounded-md px-3 text-sm text-muted hover:text-fg \
                    aria-[current]:bg-raised aria-[current]:font-semibold aria-[current]:text-fg";

pub const MENU: &str = "min-h-11 shrink-0 appearance-none rounded-md border border-line bg-surface bg-(image:--menu-arrow) bg-[position:right_.75rem_center] bg-no-repeat pl-3 pr-9 text-sm text-muted";

pub const TOGGLE: &str = "inline-flex min-h-11 shrink-0 items-center gap-2 rounded-md border border-line bg-surface px-3 text-sm text-muted hover:text-fg \
                      aria-[current]:border-brand aria-[current]:bg-brand/15 aria-[current]:font-semibold aria-[current]:text-fg \
                      aria-pressed:border-brand aria-pressed:bg-brand/15 aria-pressed:font-semibold aria-pressed:text-fg";

/// The heading of a page: as high as the buttons that may stand beside it, so it never moves.
pub const HEADING: &str = "flex min-h-11 min-w-0 items-center gap-x-2 text-2xl font-bold tracking-tight";

/// A page or a part with nothing in it: what goes here, and where to get it.
pub fn empty(symbol: Html, text: &str, way: Option<(&str, &str)>) -> Html {
    html! {
        div class="empty flex flex-col items-center gap-4 px-6 py-16 text-center text-muted" {
            span class="inline-flex size-16 items-center justify-center rounded-full bg-surface *:size-7" { (symbol) }
            p class="max-w-sm" { (text) }
            @if let Some((address, label)) = way { a class={ (BUTTON) " border border-line bg-surface" } href=(address) { (label) } }
        }
    }
}

const BACK: &str = "size-11 shrink-0 items-center justify-center rounded-full border border-line bg-surface text-fg \
                    shadow-sm transition-transform hover:bg-raised active:scale-90 motion-reduce:transition-none";

/// The way back, on every page under another: a round button, named for screen readers and in its
/// tooltip. It stands beside the heading.
pub fn back(address: &str, label: &str) -> Html {
    html! {
        a class={ "inline-flex " (BACK) }
            href=(address) data-back aria-label=(label) title=(label) { (icon!("chevron-left")) }
    }
}

/// A lone filter that is on or off: its own symbol when off, a tick when on. Pages with more of them
/// use the panel (src/filter_ui.rs).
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
    html! { p class="letters-off-note mt-3 text-sm text-muted" { (tr!("common-letters-off")) } }
}

pub fn key_cap(key: &str) -> Html {
    let arrow = match key {
        "→" => Some((icon!("arrow-right"), tr!("common-key-right"))),
        "←" => Some((icon!("arrow-left"), tr!("common-key-left"))),
        "↓" => Some((icon!("arrow-down"), tr!("common-key-down"))),
        "↑" => Some((icon!("arrow-up"), tr!("common-key-up"))),
        _ => None,
    };
    match arrow {
        Some((symbol, name)) => html! { span class="key-symbol" { (symbol) span class="sr-only" { (name) } } },
        // Off with the "letters" setting; web/tailwind.css strikes them through then.
        None if key.chars().count() == 1 => html! { span class="letter-key" { (key) } },
        None => html! { (key) },
    }
}

/// A dot for how a source answered when it was last asked, with the details as its tooltip.
pub fn source_dot(status: &crate::status::Status) -> Html {
    use crate::status::Health;
    let (class, mut details) = match status.health {
        Health::Unknown => ("dot-unknown", tr!("common-dot-unknown")),
        Health::Answering => ("dot-answering", tr!("common-dot-answering")),
        Health::Slow => ("dot-slow", tr!("common-dot-slow")),
        Health::Unsure => ("dot-slow", tr!("common-dot-unsure")),
        Health::Failing => ("dot-failing", tr!("common-dot-failing")),
    };
    if let Some(took) = status.took {
        details = tr!("common-dot-took", state = details, seconds = format!("{:.1}", took.as_secs_f64()));
    }
    if let Some(error) = &status.error {
        details = tr!("common-dot-error", state = details, error = crate::failure::said(error));
    }
    if let Some(at) = status.checked.and_then(|s| jiff::Timestamp::from_second(s).ok()) {
        details = tr!("common-dot-checked", state = details, date = crate::i18n::date_at("day-mon-time", at));
    }
    html! { span class={ "dot " (class) } role="img" aria-label=(details) title=(details) {} }
}

pub fn obi(unread: i64) -> Html {
    html! { @if unread > 0 { span class="obi" { (tr_html!("common-unread", count = html! { b { (unread) } }; number = unread)) } } }
}
