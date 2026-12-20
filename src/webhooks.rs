//! Webhooks: Mangarove calls addresses when something happens, for Home Assistant, ntfy, Discord,
//! n8n and others. Each is signed with its own secret. Addresses often hold secrets of their own,
//! so they are shown shortened and never written to the log.
use crate::locked::Locked;
use crate::privacy::{hex, hmac};
use crate::suwayomi::Res;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The events a webhook can be called for.
pub const EVENTS: [&str; 6] = ["new_chapters", "download_failed", "downloads_done", "check_done", "failing", "title_finished"];

/// What the page, and the title of a notification, call an event.
pub fn event_label(kind: &str) -> String {
    match kind {
        "new_chapters" => tr!("message-event-new-chapters"),
        "download_failed" => tr!("message-event-download-failed"),
        "downloads_done" => tr!("message-event-downloads-finished"),
        "check_done" => tr!("message-event-check-finished"),
        "failing" => tr!("message-event-failing"),
        "title_finished" => tr!("message-event-read-to-end"),
        _ => tr!("message-event-test"),
    }
}
pub const MOST_HOOKS: usize = 20;
const LONGEST_URL: usize = 2000;
/// A receiver has this long to answer.
const ANSWER_WITHIN: Duration = Duration::from_secs(10);
/// Pauses before trying again, in seconds.
const RETRIES: [u64; 3] = [60, 300, 1800];
/// A webhook that failed this long is switched off.
const SWITCH_OFF_AFTER: i64 = 3 * 86400;
/// The version of the JSON body.
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// Mangarove's own JSON.
    #[default]
    Json,
    Discord,
    /// Plain text, with a title and a link in headers.
    Ntfy,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Hook {
    pub id: String,
    pub url: String,
    pub format: Format,
    pub events: Vec<String>,
    /// Only titles of these categories; empty is the whole library.
    #[serde(default)]
    pub categories: Vec<i64>,
    pub secret: String,
    /// When it started failing (seconds), if it does.
    #[serde(default)]
    pub failing_since: Option<i64>,
    /// Why it was switched off, if it was.
    #[serde(default)]
    pub off: Option<String>,
}

impl Hook {
    /// The address as shown: scheme and host only.
    pub fn short_url(&self) -> String {
        short(&self.url)
    }

    pub fn is_local(&self) -> bool {
        is_local(&self.url)
    }
}

/// A title in an event, with some of its chapters.
#[derive(Clone, Debug, Default)]
pub struct Title {
    pub id: i64,
    pub title: String,
    pub chapters: Vec<(i64, String)>,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub kind: &'static str,
    /// One line about it, such as "Check for new chapters finished: 120 titles".
    pub summary: String,
    pub titles: Vec<Title>,
    /// More fields for the JSON body.
    pub extra: Value,
}

impl Event {
    pub fn new(kind: &'static str, summary: impl Into<String>) -> Self {
        Self { kind, summary: summary.into(), titles: Vec::new(), extra: json!({}) }
    }

    pub fn with_titles(mut self, titles: Vec<Title>) -> Self {
        self.titles = titles;
        self
    }

    pub fn with(mut self, extra: Value) -> Self {
        self.extra = extra;
        self
    }
}

/// What a delivery needs to know about the library.
#[derive(Clone, Default)]
pub struct Context {
    /// Address of this site, for links.
    pub site: String,
    pub categories_of: HashMap<i64, Vec<i64>>,
    /// Titles of private categories: only counted, never named.
    pub unnamed: HashSet<i64>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    version: u64,
    hooks: Vec<Hook>,
}

const FORMAT: crate::store::Format = crate::store::PLAIN;

pub struct Webhooks {
    file: PathBuf,
    saved: Mutex<Saved>,
    http: reqwest::Client,
}

impl Webhooks {
    pub fn new(file: PathBuf) -> Self {
        let saved = crate::store::read(&file, &FORMAT);
        Self { file, saved: Mutex::new(saved), http: client(ANSWER_WITHIN) }
    }

    pub fn list(&self) -> Vec<Hook> {
        self.saved.locked().hooks.clone()
    }

    /// Some webhook that is on wants this event.
    pub fn wants(&self, kind: &str) -> bool {
        self.saved.locked().hooks.iter().any(|h| h.off.is_none() && h.events.iter().any(|e| e == kind))
    }

    fn edit<T>(&self, change: impl FnOnce(&mut Vec<Hook>) -> Res<T>) -> Res<T> {
        let mut saved = self.saved.locked();
        let result = change(&mut saved.hooks)?;
        crate::store::write(&self.file, &*saved)?;
        Ok(result)
    }

    pub fn add(&self, url: &str, format: Format, events: Vec<String>, categories: Vec<i64>) -> Res<Hook> {
        let url = url.trim();
        check_url(url)?;
        if events.is_empty() || !events.iter().all(|e| EVENTS.contains(&e.as_str())) {
            return Err(tr!("automation-webhook-choose-event"));
        }
        let hook =
            Hook { id: random(8)?, url: url.into(), format, events, categories, secret: random(32)?, failing_since: None, off: None };
        self.edit(|hooks| {
            if hooks.len() >= MOST_HOOKS {
                return Err(tr!("automation-webhook-most", count = MOST_HOOKS));
            }
            hooks.push(hook.clone());
            Ok(hook)
        })
    }

    pub fn remove(&self, id: &str) -> Res<()> {
        self.edit(|hooks| {
            hooks.retain(|h| h.id != id);
            Ok(())
        })
    }

    pub fn turn_on(&self, id: &str) -> Res<()> {
        self.edit(|hooks| {
            let hook = hooks.iter_mut().find(|h| h.id == id).ok_or_else(|| tr!("automation-webhook-none"))?;
            hook.off = None;
            hook.failing_since = None;
            Ok(())
        })
    }

    fn note(&self, id: &str, result: &Result<(), String>, now: i64) {
        let _ = self.edit(|hooks| {
            if let Some(hook) = hooks.iter_mut().find(|h| h.id == id) {
                *hook = after(hook.clone(), result, now);
            }
            Ok(())
        });
    }

    /// Sends a test event to one webhook now, and says how it went.
    pub async fn test(&self, id: &str, context: &Context) -> Res<()> {
        let hook = self.list().into_iter().find(|h| h.id == id).ok_or_else(|| tr!("automation-webhook-none"))?;
        let event = Event::new("test", tr!("message-event-test-summary"));
        let result = deliver(&self.http, &hook, &event, context, now()).await;
        self.note(id, &result, now());
        result
    }

    /// Sends an event to every webhook that wants it, in the background, trying again a few times.
    /// The texts are in the language this is called in.
    pub fn emit(self: &Arc<Self>, event: Event, context: Context) {
        let language = crate::i18n::current().code;
        for hook in self.list().into_iter().filter(|h| h.off.is_none() && h.events.iter().any(|e| e == event.kind)) {
            let Some(event) = for_hook(&hook, &event, &context) else { continue };
            let (webhooks, context) = (self.clone(), context.clone());
            tokio::spawn(crate::i18n::within(language, async move {
                let mut result = deliver(&webhooks.http, &hook, &event, &context, now()).await;
                for pause in RETRIES {
                    if result.is_ok() {
                        break;
                    }
                    tokio::time::sleep(Duration::from_secs(pause)).await;
                    result = deliver(&webhooks.http, &hook, &event, &context, now()).await;
                }
                if let Err(why) = &result {
                    eprintln!("webhook {} ({}): {why}", hook.id, hook.short_url());
                }
                webhooks.note(&hook.id, &result, now());
            }));
        }
    }
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

fn random(bytes: usize) -> Res<String> {
    let mut buffer = vec![0u8; bytes];
    use std::io::Read;
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut buffer)).map_err(|e| e.to_string())?;
    Ok(hex(&buffer))
}

/// Follows redirects only on the same host, so an address cannot send Mangarove elsewhere.
fn client(timeout: Duration) -> reqwest::Client {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        let same = attempt.previous().first().and_then(|first| first.host_str()) == attempt.url().host_str();
        if attempt.previous().len() > 3 || !same {
            attempt.stop()
        } else {
            attempt.follow()
        }
    });
    crate::http_client(reqwest::Client::builder().timeout(timeout).redirect(policy))
}

pub fn check_url(url: &str) -> Res<()> {
    let has_host = |rest: &str| !rest.split(['/', '?', '#']).next().unwrap_or("").is_empty();
    match url.split_once("://") {
        Some(("http" | "https", rest)) if has_host(rest) && url.len() <= LONGEST_URL && !url.chars().any(char::is_whitespace) => Ok(()),
        _ => Err(tr!("automation-webhook-not-address")),
    }
}

/// The host as the HTTP client reads the address (a backslash counts as a slash, for one).
fn host(url: &str) -> String {
    reqwest::Url::parse(url).ok().and_then(|u| u.host_str().map(|h| h.trim_matches(['[', ']']).to_string())).unwrap_or_default()
}

/// Scheme, host and port, the rest left out: the path, and a user and password, often hold a secret.
pub fn short(url: &str) -> String {
    match reqwest::Url::parse(url) {
        Ok(u) => format!("{}://{}{}/…", u.scheme(), u.host_str().unwrap_or(""), u.port().map(|p| format!(":{p}")).unwrap_or_default()),
        Err(_) => "an address/…".into(),
    }
}

/// Addresses on this machine or the home network: allowed, as Home Assistant lives there, but
/// worth a second look.
pub fn is_local(url: &str) -> bool {
    let host = host(url).to_ascii_lowercase();
    let octets: Vec<u8> = host.split('.').filter_map(|p| p.parse().ok()).collect();
    let private_v4 = octets.len() == 4
        && (octets[0] == 10
            || octets[0] == 127
            || (octets[0] == 192 && octets[1] == 168)
            || (octets[0] == 172 && (16..32).contains(&octets[1]))
            || (octets[0] == 169 && octets[1] == 254));
    private_v4
        || host == "localhost"
        || host.ends_with(".local")
        || host.ends_with(".lan")
        || host.ends_with(".home.arpa")
        || host == "::1"
        || !host.contains('.')
}

/// The state of a webhook after a delivery.
fn after(mut hook: Hook, result: &Result<(), String>, now: i64) -> Hook {
    match result {
        Ok(()) => hook.failing_since = None,
        Err(why) => {
            let since = *hook.failing_since.get_or_insert(now);
            if now - since >= SWITCH_OFF_AFTER && hook.off.is_none() {
                hook.off = Some(tr!("automation-webhook-switched-off", why = why));
            }
        }
    }
    hook
}

/// The event as one webhook gets it: only titles of its categories, private ones without names.
/// None when no title is left of an event about titles.
fn for_hook(hook: &Hook, event: &Event, context: &Context) -> Option<Event> {
    if event.titles.is_empty() {
        return Some(event.clone());
    }
    let wanted = |id: &i64| {
        hook.categories.is_empty() || context.categories_of.get(id).is_some_and(|c| c.iter().any(|c| hook.categories.contains(c)))
    };
    let titles: Vec<Title> = event.titles.iter().filter(|t| wanted(&t.id)).cloned().collect();
    (!titles.is_empty()).then(|| Event { titles, ..event.clone() })
}

/// The text of an event, for people. Private titles are counted at the end.
fn text(event: &Event, context: &Context, markdown: bool) -> String {
    let site = context.site.trim_end_matches('/');
    let link = |path: String, label: &str| match (markdown, site.is_empty()) {
        (true, false) => format!("[{}]({site}{path})", label.replace(['[', ']'], "")),
        (false, false) => format!("{label} {site}{path}"),
        _ => label.to_string(),
    };
    let mut lines = vec![event.summary.clone()];
    let (named, private): (Vec<&Title>, Vec<&Title>) = event.titles.iter().partition(|t| !context.unnamed.contains(&t.id));
    for title in named {
        let chapters: Vec<String> = title.chapters.iter().take(5).map(|(id, name)| link(format!("/r/{id}"), name)).collect();
        let more = title.chapters.len().saturating_sub(5);
        let head = link(format!("/m/{}", title.id), &title.title);
        lines.push(match (chapters.is_empty(), more) {
            (true, _) => head,
            (false, 0) => tr!("message-webhook-title", title = head, chapters = chapters.join(", ")),
            (false, more) => tr!("message-webhook-title-more", title = head, chapters = chapters.join(", "), count = more),
        });
    }
    let hidden: usize = private.iter().map(|t| t.chapters.len().max(1)).sum();
    if hidden > 0 {
        lines.push(tr!("message-webhook-private", count = hidden));
    }
    lines.join("\n")
}

/// Content type and body for a hook's format.
fn body(hook: &Hook, event: &Event, context: &Context, at: i64) -> (&'static str, String) {
    match hook.format {
        Format::Json => {
            let site = context.site.trim_end_matches('/');
            let url = |path: String| if site.is_empty() { Value::Null } else { Value::String(format!("{site}{path}")) };
            let titles: Vec<Value> = event
                .titles
                .iter()
                .map(|t| {
                    if context.unnamed.contains(&t.id) {
                        return json!({ "private": true, "chapters": t.chapters.len() });
                    }
                    let chapters: Vec<Value> =
                        t.chapters.iter().map(|(id, name)| json!({ "id": id, "name": name, "url": url(format!("/r/{id}")) })).collect();
                    json!({ "id": t.id, "title": t.title, "url": url(format!("/m/{}", t.id)), "chapters": chapters })
                })
                .collect();
            let mut value = json!({
                "version": VERSION, "event": event.kind, "at": jiff::Timestamp::from_second(at).unwrap_or_default().to_string(),
                "site": site, "text": text(event, context, false), "titles": titles,
            });
            if let (Some(all), Some(extra)) = (value.as_object_mut(), event.extra.as_object()) {
                for (key, field) in extra {
                    all.entry(key.clone()).or_insert(field.clone());
                }
            }
            ("application/json", value.to_string())
        }
        Format::Discord => {
            let content: String = text(event, context, true).chars().take(2000).collect();
            ("application/json", json!({ "username": "Mangarove", "content": content, "allowed_mentions": { "parse": [] } }).to_string())
        }
        Format::Ntfy => ("text/plain; charset=utf-8", text(event, context, false)),
    }
}

/// Text for a header: as it is in plain ASCII, else an RFC 2047 encoded word, which ntfy
/// decodes, so a title in Russian, Chinese or with accents arrives whole.
fn header_text(text: &str) -> String {
    if text.bytes().all(|b| (32..127).contains(&b)) {
        return text.to_string();
    }
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::new();
    for chunk in text.as_bytes().chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            encoded.push(if i <= chunk.len() { char::from(LETTERS[((n >> (18 - 6 * i)) & 63) as usize]) } else { '=' });
        }
    }
    format!("=?UTF-8?B?{encoded}?=")
}

/// `sha256=` and the HMAC of `timestamp.body` with the hook's secret.
pub fn signature(secret: &str, at: i64, body: &str) -> String {
    format!("sha256={}", hex(&hmac(secret.as_bytes(), format!("{at}.{body}").as_bytes())))
}

/// One attempt. The address is never part of an error.
async fn deliver(http: &reqwest::Client, hook: &Hook, event: &Event, context: &Context, at: i64) -> Result<(), String> {
    let (kind, body) = body(hook, event, context, at);
    let mut request = http
        .post(&hook.url)
        .header(reqwest::header::CONTENT_TYPE, kind)
        .header("x-mangarove-event", event.kind)
        .header("x-mangarove-timestamp", at.to_string())
        .header("x-mangarove-signature", signature(&hook.secret, at, &body));
    if hook.format == Format::Ntfy {
        request = request.header("title", header_text(&tr!("message-webhook-ntfy-title", event = event_label(event.kind))));
        let site = context.site.trim_end_matches('/');
        if let Some(title) = event.titles.iter().find(|t| !context.unnamed.contains(&t.id)).filter(|_| !site.is_empty()) {
            request = request.header("click", format!("{site}/m/{}", title.id));
        }
    }
    let reply = request.body(body).send().await.map_err(|e| {
        if e.is_timeout() {
            tr!("automation-webhook-no-answer")
        } else {
            e.without_url().to_string()
        }
    })?;
    match reply.status() {
        status if status.is_success() => Ok(()),
        status if status.is_redirection() => Err(tr!("automation-webhook-redirect", status = status.to_string())),
        status => Err(tr!("automation-webhook-status", status = status.to_string())),
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn header_text_stays_plain_or_is_an_encoded_word() {
        assert_eq!(header_text("New chapters"), "New chapters");
        assert_eq!(header_text("Новые главы"), "=?UTF-8?B?0J3QvtCy0YvQtSDQs9C70LDQstGL?=");
        assert_eq!(header_text("é"), "=?UTF-8?B?w6k=?=");
        assert_eq!(header_text("新章"), "=?UTF-8?B?5paw56ug?=");
    }

    use super::*;
    use axum::{
        http::{header, HeaderMap, StatusCode},
        response::{IntoResponse, Redirect},
        routing::post,
        Router,
    };

    fn hook(url: &str, format: Format) -> Hook {
        Hook {
            id: "h".into(),
            url: url.into(),
            format,
            events: vec!["new_chapters".into()],
            categories: vec![],
            secret: "s3cret".into(),
            failing_since: None,
            off: None,
        }
    }

    fn chapters_event() -> Event {
        let titles = vec![
            Title { id: 1, title: "Paper Moon".into(), chapters: vec![(11, "Chapter 4".into()), (12, "Chapter 5".into())] },
            Title { id: 2, title: "Secret".into(), chapters: vec![(21, "Chapter 9".into())] },
        ];
        Event::new("new_chapters", "New chapters").with_titles(titles)
    }

    fn context() -> Context {
        Context {
            site: "https://manga.example".into(),
            categories_of: HashMap::from([(1, vec![3]), (2, vec![4])]),
            unnamed: HashSet::from([2]),
        }
    }

    #[test]
    fn discord_never_pings_from_text_of_sources() {
        let mut event = chapters_event();
        event.titles[0].title = "@everyone <@&123>".into();
        let (_, body) = body(&hook("https://x/", Format::Discord), &event, &context(), 0);
        let value: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(value["allowed_mentions"], json!({ "parse": [] }));
    }

    #[test]
    fn a_private_title_read_to_its_end_is_not_named() {
        let event = Event::new("title_finished", "A title was read to its end").with_titles(vec![Title {
            id: 2,
            title: "Secret".into(),
            chapters: vec![],
        }]);
        for format in [Format::Json, Format::Discord, Format::Ntfy] {
            assert!(!body(&hook("https://x/", format), &event, &context(), 0).1.contains("Secret"));
        }
    }

    #[test]
    fn the_json_body_has_a_version_links_and_no_private_names() {
        let (kind, body) = body(&hook("https://x/", Format::Json), &chapters_event(), &context(), 1_700_000_000);
        let value: Value = serde_json::from_str(&body).unwrap();
        assert_eq!((kind, value["version"].as_u64(), value["event"].as_str()), ("application/json", Some(1), Some("new_chapters")));
        assert_eq!(value["titles"][0]["chapters"][1]["url"], "https://manga.example/r/12");
        assert_eq!(value["titles"][1], json!({ "private": true, "chapters": 1 }));
        assert!(!body.contains("Secret") && !body.contains("/r/21"), "{body}");
        assert!(value["text"].as_str().unwrap().ends_with("1 in private categories"));
    }

    #[test]
    fn discord_and_ntfy_get_their_own_forms() {
        let (_, discord) = body(&hook("https://x/", Format::Discord), &chapters_event(), &context(), 0);
        let content = serde_json::from_str::<Value>(&discord).unwrap()["content"].as_str().unwrap().to_string();
        assert!(content.contains("[Paper Moon](https://manga.example/m/1): [Chapter 4](https://manga.example/r/11)"), "{content}");
        let (kind, ntfy) = body(&hook("https://x/", Format::Ntfy), &chapters_event(), &context(), 0);
        assert!(kind.starts_with("text/plain") && ntfy.starts_with("New chapters\nPaper Moon https://manga.example/m/1"), "{ntfy}");
    }

    #[test]
    fn the_signature_is_an_hmac_of_the_time_and_body() {
        // Python: hmac.new(b"s3cret", b"1700000000.{}", hashlib.sha256).hexdigest()
        assert_eq!(signature("s3cret", 1_700_000_000, "{}"), format!("sha256={}", SIGNED));
    }
    const SIGNED: &str = "97926816e98fbb41ccb1673225ff29a2f35369099990e1b1561651e7bd097ebf";

    #[test]
    fn each_hook_gets_the_titles_of_its_categories() {
        let mut only_three = hook("https://x/", Format::Json);
        only_three.categories = vec![3];
        assert_eq!(for_hook(&only_three, &chapters_event(), &context()).unwrap().titles.len(), 1);
        only_three.categories = vec![9];
        assert!(for_hook(&only_three, &chapters_event(), &context()).is_none());
        assert!(for_hook(&only_three, &Event::new("check_done", "done"), &context()).is_some());
    }

    #[test]
    fn addresses_are_checked_shortened_and_local_ones_noticed() {
        assert!(check_url("https://ntfy.sh/topic").is_ok() && check_url("http://192.168.1.5:8123/api/webhook/x").is_ok());
        assert!(check_url("ftp://x/").is_err() && check_url("javascript:alert(1)").is_err() && check_url("https:///path").is_err());
        assert_eq!(short("https://user:pw@discord.com/api/webhooks/123/token"), "https://discord.com/…");
        assert_eq!(short("http://192.168.1.5:8123/api/webhook/secret"), "http://192.168.1.5:8123/…");
        assert!(is_local("http://192.168.1.5:8123/x") && is_local("http://homeassistant.local:8123/") && is_local("http://ha:8123/"));
        assert!(!is_local("https://ntfy.sh/topic") && !is_local("https://172.32.0.1/"));
        // Read as the client reads it, not by splitting text.
        assert!(is_local("http://127.0.0.1\\@example.com/") && short("http://127.0.0.1\\@example.com/x") == "http://127.0.0.1/…");
    }

    #[test]
    fn a_hook_failing_for_days_is_switched_off() {
        let failed = Err("the receiver answered 500".to_string());
        let once = after(hook("https://x/", Format::Json), &failed, 1000);
        assert_eq!((once.failing_since, once.off.is_some()), (Some(1000), false));
        let later = after(once, &failed, 1000 + SWITCH_OFF_AFTER);
        assert!(later.off.as_deref().unwrap().contains("three days"));
        assert_eq!(after(later, &Ok(()), 0).failing_since, None);
    }

    async fn receiver(app: Router) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        base
    }

    #[tokio::test]
    async fn delivers_signed_and_handles_slow_failing_and_redirecting_receivers() {
        let seen = Arc::new(Mutex::new(Vec::<(String, String)>::new()));
        let kept = seen.clone();
        let app = Router::new()
            .route(
                "/ok",
                post(move |headers: HeaderMap, body: String| {
                    let kept = kept.clone();
                    async move {
                        let signature = headers.get("x-mangarove-signature").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
                        let at: i64 =
                            headers.get("x-mangarove-timestamp").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).unwrap_or(0);
                        assert_eq!(signature, super::signature("s3cret", at, &body));
                        kept.locked().push((headers[header::CONTENT_TYPE].to_str().unwrap().into(), body));
                        StatusCode::NO_CONTENT
                    }
                }),
            )
            .route("/fail", post(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
            .route(
                "/slow",
                post(|| async {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    StatusCode::OK
                }),
            )
            .route("/away", post(|| async { Redirect::temporary("http://other.invalid/ok").into_response() }))
            .route("/here", post(|| async { Redirect::temporary("/ok").into_response() }));
        let base = receiver(app).await;
        let http = client(Duration::from_secs(1));
        let event = chapters_event();
        assert_eq!(deliver(&http, &hook(&format!("{base}/ok"), Format::Json), &event, &context(), 5).await, Ok(()));
        assert_eq!(seen.locked().len(), 1);
        let failed = deliver(&http, &hook(&format!("{base}/fail"), Format::Json), &event, &context(), 5).await.unwrap_err();
        assert!(failed.contains("500") && !failed.contains(&base), "{failed}");
        let slow = deliver(&http, &hook(&format!("{base}/slow"), Format::Json), &event, &context(), 5).await.unwrap_err();
        assert!(slow.contains("no answer"), "{slow}");
        let away = deliver(&http, &hook(&format!("{base}/away"), Format::Json), &event, &context(), 5).await.unwrap_err();
        assert!(away.contains("not followed"), "{away}");
        // A redirect on the same host is followed (as a 307, with the same body and signature).
        assert_eq!(deliver(&http, &hook(&format!("{base}/here"), Format::Json), &event, &context(), 5).await, Ok(()));
        assert_eq!(seen.locked().len(), 2);
    }
}
