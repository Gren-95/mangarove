//! Texts in the reader's language (#32). Every text the pages show lives in `locales/<language>/`,
//! English first; the code names it with `tr!("key")`. The server picks the language once per
//! request (the setting, else the browser's) and sends finished pages, so nothing flashes.
//! Scripts get their texts from the page (`js-` keys, see `texts_json`).
//!
//! Titles, chapter names and tags come from the sources and are never translated.
use crate::locked::Locked;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle};
use std::sync::LazyLock;

pub struct Language {
    /// As in `lang`: en, pt-BR, zh-Hans.
    pub code: &'static str,
    /// In the language itself.
    pub name: &'static str,
    /// Every text translated. A language still missing texts is only offered marked as
    /// unfinished, and never picked from the browser's languages.
    pub finished: bool,
    files: &'static [(&'static str, &'static str)],
}

/// The files of one language, by area.
macro_rules! files {
    ($code:literal: $($area:literal),+ $(,)?) => {
        &[$(($area, include_str!(concat!("../locales/", $code, "/", $area, ".ftl")))),+]
    };
}

/// The areas every language has a file for; the tests check each language has them all.
#[cfg(test)]
pub const AREAS: [&str; 12] =
    ["common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"];

pub const LANGUAGES: &[Language] = &[
    Language {
        code: "en",
        name: "English",
        finished: true,
        files: files!("en": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    // Machine translated and offered as they are; fluent speakers' corrections are welcome (docs/translating.md).
    Language {
        code: "de",
        name: "Deutsch",
        finished: true,
        files: files!("de": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "ja",
        name: "日本語",
        finished: true,
        files: files!("ja": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "et",
        name: "Eesti",
        finished: true,
        files: files!("et": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "es",
        name: "Español",
        finished: true,
        files: files!("es": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "pt-BR",
        name: "Português (Brasil)",
        finished: true,
        files: files!("pt-BR": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "fr",
        name: "Français",
        finished: true,
        files: files!("fr": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "ru",
        name: "Русский",
        finished: true,
        files: files!("ru": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "zh-Hans",
        name: "简体中文",
        finished: true,
        files: files!("zh-Hans": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "ko",
        name: "한국어",
        finished: true,
        files: files!("ko": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
    Language {
        code: "id",
        name: "Bahasa Indonesia",
        finished: true,
        files: files!("id": "common", "library", "title", "reader", "settings", "automation", "browse", "lists", "maintenance", "messages", "tracking", "other"),
    },
];

type Bundle = FluentBundle<FluentResource>;

static BUNDLES: LazyLock<Vec<Bundle>> = LazyLock::new(|| {
    LANGUAGES
        .iter()
        .map(|language| {
            // The codes are written in LANGUAGES; the tests read every bundle.
            let id: unic_langid::LanguageIdentifier = language.code.parse().unwrap_or_default();
            let mut bundle = Bundle::new_concurrent(vec![id]);
            // No invisible marks around inserted words: titles are kept apart by the markup.
            bundle.set_use_isolating(false);
            for (area, text) in language.files {
                let resource = FluentResource::try_new(text.to_string())
                    .unwrap_or_else(|(_, errors)| panic!("locales/{}/{area}.ftl: {errors:?}", language.code));
                bundle.add_resource(resource).unwrap_or_else(|errors| panic!("locales/{}/{area}.ftl: {errors:?}", language.code));
            }
            bundle
        })
        .collect()
});

tokio::task_local! {
    static CURRENT: usize;
}

/// The language of the request being answered; English outside one.
pub fn current() -> &'static Language {
    &LANGUAGES[CURRENT.try_with(|index| *index).unwrap_or(0)]
}

/// Runs something in a language, such as a message for Telegram in the language set for them.
pub async fn within<F: std::future::Future>(code: &str, work: F) -> F::Output {
    CURRENT.scope(index_of(code).unwrap_or(0), work).await
}

fn index_of(code: &str) -> Option<usize> {
    LANGUAGES.iter().position(|language| language.code.eq_ignore_ascii_case(code))
}

/// The language for a request: the one chosen in Settings, else the first of the browser's that is
/// finished, else English.
pub fn choose(chosen: &str, accept_language: &str) -> usize {
    if let Some(index) = index_of(chosen) {
        return index;
    }
    let mut wanted: Vec<(f32, &str)> = accept_language
        .split(',')
        .filter_map(|part| {
            let mut pieces = part.split(';');
            let tag = pieces.next()?.trim();
            let weight = pieces.find_map(|p| p.trim().strip_prefix("q=")).and_then(|q| q.parse().ok()).unwrap_or(1.0);
            (!tag.is_empty() && tag != "*").then_some((weight, tag))
        })
        .collect();
    wanted.sort_by(|a, b| b.0.total_cmp(&a.0));
    let primary = |tag: &str| tag.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    for (_, tag) in wanted {
        let finished = || LANGUAGES.iter().enumerate().filter(|(_, l)| l.finished);
        if let Some((index, _)) = finished().find(|(_, l)| l.code.eq_ignore_ascii_case(tag)) {
            return index;
        }
        // The same language in another region, but never Simplified Chinese for a reader of Traditional.
        let traditional = |tag: &str| {
            let tag = tag.to_ascii_lowercase();
            tag.contains("hant") || ["zh-tw", "zh-hk", "zh-mo"].iter().any(|t| tag.starts_with(t))
        };
        if let Some((index, _)) = finished().find(|(_, l)| primary(l.code) == primary(tag) && !(l.code == "zh-Hans" && traditional(tag))) {
            return index;
        }
    }
    0
}

/// Answers every request in its language.
pub async fn serve(request: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let index = {
        let header = |name: &str| request.headers().get_all(name).iter().filter_map(|v| v.to_str().ok()).collect::<Vec<_>>().join(";");
        let settings = crate::settings::Settings::from_cookies(&header("cookie"));
        choose(settings.get("lang"), &header("accept-language"))
    };
    CURRENT.scope(index, next.run(request)).await
}

/// A text in the current language, English when it has none yet. Use `tr!`.
pub fn text(id: &str, args: Option<&FluentArgs>) -> String {
    let index = CURRENT.try_with(|index| *index).unwrap_or(0);
    format_in(index, id, args).or_else(|| format_in(0, id, args)).unwrap_or_else(|| id.to_string())
}

fn format_in(index: usize, id: &str, args: Option<&FluentArgs>) -> Option<String> {
    let bundle = &BUNDLES[index];
    let pattern = bundle.get_message(id)?.value()?;
    let mut errors = Vec::new();
    Some(bundle.format_pattern(pattern, args, &mut errors).into_owned())
}

/// A text with markup in it: each named piece of markup takes the place of its variable, and the
/// rest is escaped. Use `tr_html!`.
pub fn text_with_html(id: &str, mut args: FluentArgs<'static>, html: Vec<(&'static str, maud::Html)>) -> maud::Html {
    for (index, (name, _)) in html.iter().enumerate() {
        args.set(*name, FluentValue::from(format!("\u{E000}{index}\u{E001}")));
    }
    let mut out = maud::html! { (text(id, Some(&args))) }.into_string();
    for (index, (_, markup)) in html.into_iter().enumerate() {
        out = out.replace(&format!("\u{E000}{index}\u{E001}"), &markup.into_string());
    }
    maud::Html::from_already_escaped(out)
}

/// `tr!("key")`, or `tr!("key", count = 3, name = title)`: a text in the current language.
#[macro_export]
macro_rules! tr {
    ($id:literal) => { $crate::i18n::text($id, None) };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = fluent_bundle::FluentArgs::new();
        $( args.set(stringify!($name), $crate::i18n::value($value)); )+
        $crate::i18n::text($id, Some(&args))
    }};
}

/// `tr_html!("key", link = html! { a href="/x" { (tr!("link")) } }; count = 3)`: a text with
/// markup in it. Markup goes before the semicolon, plain values after it.
#[macro_export]
macro_rules! tr_html {
    ($id:literal, $($name:ident = $markup:expr),+ $(; $($plain:ident = $value:expr),+)? $(,)?) => {{
        #[allow(unused_mut)]
        let mut args = fluent_bundle::FluentArgs::new();
        $($( args.set(stringify!($plain), $crate::i18n::value($value)); )+)?
        $crate::i18n::text_with_html($id, args, vec![$((stringify!($name), $markup)),+])
    }};
}

/// A text made at run time that may not exist, such as one for a code from another site.
pub fn text_if(id: &str) -> Option<String> {
    let index = CURRENT.try_with(|index| *index).unwrap_or(0);
    format_in(index, id, None).or_else(|| format_in(0, id, None))
}

/// A key made at run time, such as `setting-theme`; the test of texts knows these prefixes.
pub fn text_of(id: &str) -> String {
    text(id, None)
}

/// What can go into a text: numbers choose plurals, words are put in as they are.
pub fn value<T: Into<Value>>(value: T) -> FluentValue<'static> {
    match value.into() {
        Value::Number(n) => FluentValue::from(n),
        Value::Text(t) => FluentValue::from(t),
    }
}

pub enum Value {
    Number(f64),
    Text(String),
}

macro_rules! numbers {
    ($($t:ty),*) => { $(impl From<$t> for Value { fn from(n: $t) -> Self { Value::Number(n as f64) } })* };
}
numbers!(i32, i64, u32, u64, usize, f32, f64);

impl From<&str> for Value {
    fn from(t: &str) -> Self {
        Value::Text(t.to_string())
    }
}
impl From<String> for Value {
    fn from(t: String) -> Self {
        Value::Text(t)
    }
}
impl From<&String> for Value {
    fn from(t: &String) -> Self {
        Value::Text(t.clone())
    }
}

/* ---- dates, in the form of the language ---- */

/// A date as a text of the `date-` family: `day-month` gives "1 December", `weekday-day-month`
/// "Tuesday, 1 December", and so on (see locales/en/common.ftl).
pub fn date(form: &str, when: &jiff::ZonedDateTime) -> String {
    let month = when.month() as i64;
    let weekday = when.weekday().to_monday_one_offset() as i64;
    let mut args = FluentArgs::new();
    args.set("day", FluentValue::from(when.day().to_string()));
    args.set("year", FluentValue::from(when.year().to_string()));
    args.set("time", FluentValue::from(when.strftime("%H:%M").to_string()));
    args.set("month", FluentValue::from(text(&format!("month-{month}"), None)));
    // The month standing alone ("Декабрь 2026" beside "1 декабря"), where the language has its own.
    let index = CURRENT.try_with(|index| *index).unwrap_or(0);
    let alone = format_in(index, &format!("month-alone-{month}"), None).unwrap_or_else(|| text(&format!("month-{month}"), None));
    args.set("month_alone", FluentValue::from(alone));
    args.set("mon", FluentValue::from(text(&format!("month-short-{month}"), None)));
    args.set("weekday", FluentValue::from(text(&format!("weekday-{weekday}"), None)));
    args.set("wd", FluentValue::from(text(&format!("weekday-short-{weekday}"), None)));
    text(&format!("date-{form}"), Some(&args))
}

/// A moment in the server's time zone, as `date`.
pub fn date_at(form: &str, at: jiff::Timestamp) -> String {
    date(form, &at.to_zoned_datetime(jiff::tz::TimeZone::system()))
}

/// A weekday's name, Monday being 1.
pub fn weekday(number: i64, short: bool) -> String {
    text(&format!("weekday-{}{number}", if short { "short-" } else { "" }), None)
}

/* ---- texts for scripts ---- */

/// The texts scripts need (keys starting with `js-`), as JSON for the page. A variable stays as
/// `{name}` for the script to fill in. A text whose words depend on a number comes as the text for
/// a few sample numbers, and web/nav.js picks the one of the same plural kind.
pub fn texts_json() -> String {
    static CACHE: LazyLock<std::sync::Mutex<std::collections::HashMap<usize, String>>> = LazyLock::new(Default::default);
    let index = CURRENT.try_with(|index| *index).unwrap_or(0);
    if let Some(json) = CACHE.locked().get(&index) {
        return json.clone();
    }
    let mut texts = serde_json::Map::new();
    for id in js_keys() {
        let (variables, selector) = variables_of(id);
        let mut args = FluentArgs::new();
        for name in &variables {
            args.set(name.clone(), FluentValue::from(format!("{{{name}}}")));
        }
        let value = match selector {
            None => serde_json::Value::from(text(id, Some(&args))),
            Some(name) => {
                let mut samples = serde_json::Map::new();
                for sample in ["0", "1", "2", "3", "5", "11", "21", "100", "1.5"] {
                    let mut with = FluentArgs::new();
                    for (key, value) in args.iter() {
                        with.set(key.to_string(), value.clone());
                    }
                    with.set(name.clone(), FluentValue::from(sample.parse::<f64>().unwrap_or(0.0)));
                    samples.insert(sample.into(), serde_json::Value::from(text(id, Some(&with)).replace(sample, &format!("{{{name}}}"))));
                }
                serde_json::Value::Object(samples)
            }
        };
        texts.insert(id.to_string(), value);
    }
    // Safe inside <script>: no "</" can end it early.
    let json = serde_json::Value::Object(texts).to_string().replace("</", "<\\/");
    CACHE.locked().insert(index, json.clone());
    json
}

/// Every `js-` key of English, the source.
fn js_keys() -> Vec<&'static str> {
    LANGUAGES[0].files.iter().flat_map(|(_, text)| keys_in(text)).filter(|key| key.starts_with("js-")).collect()
}

/// The keys of messages in a file.
fn keys_in(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.lines().filter_map(|line| {
        let (key, _) = line.split_once('=')?;
        let key = key.trim_end();
        (!line.starts_with([' ', '#', '-', '.', '\t'])
            && !key.is_empty()
            && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .then_some(key)
    })
}

/// The variables a message uses, and the one a plural choice depends on, from its English text.
fn variables_of(id: &str) -> (Vec<String>, Option<String>) {
    let source = LANGUAGES[0].files.iter().map(|(_, text)| *text).find_map(|text| message_source(text, id)).unwrap_or_default();
    let mut variables = Vec::new();
    let mut selector = None;
    let mut rest = source.as_str();
    while let Some(start) = rest.find('$') {
        rest = &rest[start + 1..];
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        let after = rest[name.len()..].trim_start();
        if after.starts_with("->") {
            selector = Some(name.clone());
        }
        if !name.is_empty() && !variables.contains(&name) {
            variables.push(name);
        }
    }
    (variables, selector)
}

/// A message's lines, from its key to the next message.
fn message_source(text: &str, id: &str) -> Option<String> {
    let mut lines = text.lines().skip_while(|line| line.split_once('=').map(|(k, _)| k.trim_end()) != Some(id) || line.starts_with(' '));
    let first = lines.next()?;
    let mut source = first.to_string();
    for line in lines.take_while(|line| line.starts_with(' ') || line.trim().is_empty()) {
        source.push('\n');
        source.push_str(line);
    }
    Some(source)
}

#[cfg(test)]
mod tests;
