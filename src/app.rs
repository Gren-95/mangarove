//! What every page shares: the state of the server, and small answers.
use crate::cached::Cached;
use crate::locked::Locked;
pub use crate::privacy::Privacy;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::{automation, browse, extensions, library, saving, suwayomi};
use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use std::sync::{
    Mutex,
    atomic::{AtomicI64, Ordering},
};
use std::{collections::HashMap, sync::Arc, time::Duration};

pub const FOREVER: &str = "private, max-age=31536000, immutable";

pub const PAGE_CACHE: &str = "private, max-age=604800, immutable";

pub const CSP: &str = "default-src 'none'; script-src 'self'; font-src 'self'; style-src 'self'; img-src 'self' data:; \
                   connect-src 'self'; manifest-src 'self'; worker-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'";

pub struct App {
    pub api: Suwayomi,
    pub pages: crate::images::Pages,
    pub covers: library::Covers,
    pub library: Cached<Vec<Card>>,
    pub categories: Cached<Vec<Category>>,
    pub updates: Cached<(Vec<Update>, Option<usize>)>,
    pub sources: Cached<(Vec<SourceInfo>, Vec<String>)>,
    pub results: browse::Results,
    pub automation: automation::Automation,
    /// The chapter that last reported progress.
    pub reading: AtomicI64,
    /// Progress on its way to Suwayomi.
    pub saving: saving::Saving,
    /// Filters of each source; they only change with its extension.
    pub filters: Mutex<HashMap<String, Vec<suwayomi::Filter>>>,
    /// When each source was last asked for its filters in the background (`title::source_tag_links`).
    pub filters_asked: Mutex<HashMap<String, std::time::Instant>>,
    /// Extensions being updated, and when updates were last looked for.
    pub source_updates: extensions::Updates,
    /// Title and number of chapters shown, to find a renumbered one again.
    pub places: crate::places::Places,
    /// The key of the read-only addresses for feed readers and dashboards.
    pub feed_key: crate::feeds::Key,
    /// Waiting and failed downloads, for the menu.
    pub queue_counts: Cached<(usize, usize)>,
    /// Moving many titles to other sources.
    pub moves: crate::moves::Moves,
    /// How far the running check was when last seen to move on, and since when (`App::stalled`).
    pub check_progress: Mutex<Option<((i64, i64), std::time::Instant)>>,
    /// Titles hidden from browsing by hand.
    pub hidden: crate::hidden::Hidden,
    /// Sources left out of Latest titles by hand.
    pub hidden_sources: crate::hidden::Hidden,
    /// Refreshing, moving and asking for sources, after the page that started it is closed.
    pub work: crate::work::Work,
    /// Whether each source answers.
    pub source_status: crate::status::Statuses,
    /// Address of this site, from `PUBLIC_URL`.
    pub public_url: String,
    /// Showing private categories: the signing key and the PIN.
    pub keeper: crate::privacy::Keeper,
    pub webhooks: Arc<crate::webhooks::Webhooks>,
    /// Expected chapters, worked out in the background.
    pub calendar: Mutex<Option<Arc<crate::calendar::Plan>>>,
    /// Discussion of titles, when switched on.
    pub anilist: crate::anilist::AniList,
    pub mangaupdates: crate::mangaupdates::MangaUpdates,
    pub scanners: crate::scanners::Scanners,
    pub tracking: Arc<crate::tracking::Tracking>,
    /// When each read chapter was last read, for the statistics.
    pub read_dates: Cached<Vec<(i64, i64)>>,
    /// Groups of titles marked "not the same" (`duplicates`).
    pub not_duplicates: Cached<std::collections::HashSet<String>>,
    /// Notifications of devices, through their browser's push service.
    pub push: crate::push::Push,
}

impl App {
    /// Lets progress that is being saved arrive first, so the page shows it.
    pub async fn settle(&self) {
        self.saving.settle(saving::LIMIT).await;
    }

    pub async fn cards(&self) -> Result<Vec<Card>, String> {
        self.library.get(&self.api, |api| async move { api.library().await }).await
    }

    pub async fn category_list(&self) -> Result<Vec<Category>, String> {
        self.categories.get(&self.api, |api| async move { api.categories().await }).await
    }

    /// Counts for the sidebar. They never hold a page up: known values are used as they are.
    /// How long a running check has not moved on, once that is long: a source that never answers
    /// holds up its other titles, and Suwayomi never gives up on it. Measured from when Mangarove
    /// first saw it at that point, so it is at least that long.
    pub fn stalled(&self, status: &suwayomi::Check) -> Option<Duration> {
        let mut progress = self.check_progress.locked();
        if !status.is_running {
            *progress = None;
            return None;
        }
        let now = (status.finished, status.total);
        match *progress {
            Some((seen, since)) if seen == now => Some(since.elapsed()).filter(|d| *d >= stuck_after()),
            _ => {
                *progress = Some((now, std::time::Instant::now()));
                None
            }
        }
    }

    /// Goes up with every change to the library, its categories or the updates, whoever made it:
    /// this browser, another device, work in the background, the Telegram bot. A page shown again
    /// (going back) compares it with the one it was made with, and loads again if they differ.
    pub fn changes(&self) -> u64 {
        self.library.version() + self.categories.version() + self.updates.version() + self.hidden.version() + self.hidden_sources.version()
    }

    pub async fn frame(&self, settings: Settings) -> Frame {
        // Before anything is read: a change made while the page is made shows on the next visit.
        let changes = self.changes();
        let known = self.library.peek().zip(self.categories.peek());
        let (cards, categories) = match known {
            Some(known) => known,
            None => match tokio::try_join!(self.cards(), self.category_list()) {
                Ok(fetched) => fetched,
                Err(_) => return Frame { settings, changes, ..Frame::default() },
            },
        };
        let privacy = self.privacy_of(&cards, &categories, &settings).await;
        let mut frame = shelve(&privacy.cards(cards), privacy.categories(categories), settings);
        let queue = self.queue_known().await;
        frame.downloads = queue.unwrap_or_default();
        frame.work = self.work_lines(&privacy, queue.map(|q| q.0));
        frame.fresh = self.fresh_titles(&privacy, &frame.settings);
        frame.privacy = privacy;
        frame.changes = changes;
        frame
    }

    /// The estimates as last worked out; the first time, they are worked out now.
    pub async fn calendar(&self) -> Arc<crate::calendar::Plan> {
        let known = self.calendar.locked().clone();
        match known {
            Some(plan) => plan,
            None => self.make_calendar().await.unwrap_or_default(),
        }
    }

    /// Works the estimates out again from every chapter of the library.
    pub async fn make_calendar(&self) -> Result<Arc<crate::calendar::Plan>, String> {
        let (chapters, cards) = tokio::try_join!(self.api.dated_chapters(), self.cards())?;
        let titles: Vec<(i64, String, i64)> =
            cards.iter().map(|c| (c.id, c.status.clone(), c.in_library_at.parse().unwrap_or(0))).collect();
        let now = jiff::Timestamp::now().as_second();
        let plan = Arc::new(
            tokio::task::spawn_blocking(move || crate::calendar::plan(&chapters, &titles, &jiff::tz::TimeZone::system(), now))
                .await
                .map_err(|e| e.to_string())?,
        );
        *self.calendar.locked() = Some(plan.clone());
        Ok(plan)
    }

    /// What webhooks need to know: the site, categories of titles, and which are private.
    pub async fn webhook_context(&self, private_names: bool) -> crate::webhooks::Context {
        let cards = self.cards().await.unwrap_or_default();
        let unnamed = if private_names { Default::default() } else { self.privacy(&Settings::default()).await.titles };
        crate::webhooks::Context {
            site: self.public_url.clone(),
            categories_of: cards.iter().map(|c| (c.id, c.categories.nodes.iter().map(|n| n.id).collect())).collect(),
            unnamed,
        }
    }

    /// Tells webhooks that want it, in the background.
    pub async fn emit(&self, event: crate::webhooks::Event) {
        if self.webhooks.wants(event.kind) {
            let names = self.automation.config().await.private_names;
            self.emit_as(event, names).await;
        }
    }

    /// The same, from code that holds the automation settings already.
    pub async fn emit_as(&self, event: crate::webhooks::Event, private_names: bool) {
        if self.webhooks.wants(event.kind) {
            let context = self.webhook_context(private_names).await;
            self.webhooks.emit(event, context);
        }
    }

    /// What is out of sight for this request: private categories, unless they are shown.
    pub async fn privacy(&self, settings: &Settings) -> Privacy {
        // Last known values when Suwayomi does not answer, so nothing slips out meanwhile.
        let cards = match self.cards().await {
            Ok(cards) => cards,
            Err(_) => self.library.peek().unwrap_or_default(),
        };
        let categories = match self.category_list().await {
            Ok(list) => list,
            Err(_) => self.categories.peek().unwrap_or_default(),
        };
        self.privacy_of(&cards, &categories, settings).await
    }

    async fn privacy_of(&self, cards: &[Card], categories: &[Category], settings: &Settings) -> Privacy {
        let is_shown = self.keeper.is_shown(settings.shown.as_deref(), jiff::Timestamp::now().as_second());
        let has_pin = self.keeper.pin(&self.api).await.is_ok_and(|pin| pin.is_some());
        Privacy::of(cards, categories, is_shown, has_pin)
    }

    /// Waiting and failed downloads. A value known already is used at once (and refreshed in the
    /// background when old); only the very first answer is waited for, and not long.
    /// Background work for the menu, with downloads that are waiting.
    pub fn work_lines(&self, privacy: &Privacy, waiting: Option<usize>) -> Vec<crate::work::Line> {
        crate::work::download_line(waiting).into_iter().chain(crate::work::lines(&self.work, privacy)).collect()
    }

    /// Chapters waiting and failed in the download queue, or None when Suwayomi did not say in time.
    pub async fn queue_known(&self) -> Option<(usize, usize)> {
        let fetch = self.queue_counts.get(&self.api, |api| async move {
            let queue = api.downloads().await?;
            let failed = queue.iter().filter(|d| d.state == "ERROR").count();
            Ok((queue.len() - failed, failed))
        });
        tokio::time::timeout(std::time::Duration::from_millis(300), fetch).await.ok().and_then(Result::ok)
    }

    pub fn forget(&self) {
        self.library.forget();
        self.categories.forget();
    }

    /// A change made here to titles of the library: applied to the list that is known, so the next page
    /// need not wait for Suwayomi to give all of it again. Forgotten when it did not work.
    pub fn edit_library(&self, result: &Result<(), String>, change: impl FnOnce(&mut Vec<Card>)) {
        match result {
            Ok(()) => self.library.edit(change),
            Err(_) => self.library.forget(),
        }
    }

    /// The updates are of titles in the library: asked again now, not when the page is opened.
    pub fn renew_updates(self: &Arc<Self>) {
        self.updates.forget();
        let app = self.clone();
        tokio::spawn(async move { app.latest_updates().await.map(drop) });
    }

    /// Fetches the library and the updates again, and waits for them.
    pub async fn refresh_lists(&self) -> Result<(), String> {
        self.library.forget();
        self.updates.forget();
        tokio::try_join!(self.cards(), self.latest_updates()).map(drop)
    }

    /// Titles with unread chapters that came since Updates was last opened on this device; before the
    /// first time, those of the last day. From what is known right now, so it never holds a page up.
    pub fn fresh_titles(&self, privacy: &Privacy, settings: &Settings) -> usize {
        let Some((updates, _)) = self.updates.glance(&self.api, |api| async move { api.updates(0).await }) else { return 0 };
        let since = settings.updates_seen.unwrap_or_else(|| jiff::Timestamp::now().as_second() - 24 * 3600);
        let is_fresh = |u: &&Update| !u.is_read && u.fetched_at.parse().unwrap_or(0) > since && !privacy.hides(u.manga.id);
        updates.iter().filter(is_fresh).map(|u| u.manga.id).collect::<std::collections::HashSet<_>>().len()
    }

    pub async fn latest_updates(&self) -> Result<(Vec<Update>, Option<usize>), String> {
        let latest = self.updates.get(&self.api, |api| async move { api.updates(0).await }).await?;
        // These are the chapters messages and the Updates page link to.
        self.places.note(latest.0.iter().map(|u| (u.id, u.manga.id, u.chapter_number)));
        Ok(latest)
    }

    pub async fn source_list(&self) -> Result<Vec<SourceInfo>, String> {
        let fetched = self.sources.get(&self.api, |api| async move { api.sources().await });
        let ((sources, languages), cards): ((Vec<SourceInfo>, Vec<String>), Vec<Card>) = tokio::try_join!(fetched, self.cards())?;
        Ok(browse::usable(sources, &languages, &cards))
    }

    /// The filters of a source; they only change with its extension, so they are kept.
    pub async fn filters_of(&self, id: &str) -> Result<Vec<suwayomi::Filter>, String> {
        let known = self.filters.locked().get(id).cloned();
        if let Some(list) = known {
            return Ok(list);
        }
        let list = self.api.filters(id).await?;
        self.filters.locked().insert(id.to_string(), list.clone());
        Ok(list)
    }

    pub async fn source(&self, id: &str) -> Result<SourceInfo, String> {
        self.source_list().await?.into_iter().find(|s| s.id == id).ok_or_else(|| "No such source".into())
    }

    /// True once per chapter: progress arrives for every page.
    pub fn is_new_chapter(&self, id: i64) -> bool {
        self.reading.swap(id, Ordering::Relaxed) != id
    }

    /// Chapters read in Mangarove: their progress goes to the trackers, and to Komga and Kavita
    /// when that is on.
    pub async fn read_elsewhere(&self, ids: &[i64]) {
        self.tracking.after_read(&self.api, ids);
        if !self.scanners.servers.is_empty() && self.automation.config().await.read_sync {
            self.scanners.read(ids);
        }
    }

    pub fn mark_updates(&self, ids: &[i64], is_read: bool) {
        self.updates.edit(|(updates, _)| {
            for update in updates.iter_mut().filter(|u| ids.contains(&u.id)) {
                update.is_read = is_read;
            }
        });
    }
}

pub fn shelve(cards: &[Card], categories: Vec<Category>, settings: Settings) -> Frame {
    let tabs = categories
        .into_iter()
        .map(|c| (cards.iter().filter(|card| card.is_in(c.id)).count(), c))
        .filter(|(count, c)| *count > 0 || c.id != DEFAULT_CATEGORY)
        .collect();
    Frame { total: cards.len(), tabs, settings, downloads: (0, 0), privacy: Privacy::default(), work: vec![], changes: 0, fresh: 0 }
}

pub type Shared = State<Arc<App>>;

/// The address Mangarove asks Suwayomi at, for the page that says it does not answer.
pub static SUWAYOMI_ADDRESS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
/// Mangarove listens on an address other machines can reach (not a socket, not this machine).
pub static LISTENS_OPENLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether `listen` (LISTEN) can be reached from other machines.
pub fn is_open_address(listen: &str) -> bool {
    !listen.starts_with("unix:") && !listen.starts_with("127.") && !listen.starts_with("localhost") && !listen.starts_with("[::1]")
}

impl App {
    /// In place of a page of a title from a private category while those are out of sight.
    pub async fn hidden(&self, settings: &Settings, title: i64) -> Option<Response> {
        let privacy = self.privacy(settings).await;
        if !privacy.hides(title) {
            return None;
        }
        let frame = self.frame(settings.clone()).await;
        Some((StatusCode::NOT_FOUND, out_of_sight(&frame)).into_response())
    }

    /// The same for a picture: nothing.
    pub async fn hides_picture(&self, settings: &Settings, title: i64) -> bool {
        self.privacy(settings).await.hides(title)
    }
}

/// An error page for people; the cause goes to the log only.
pub struct Failure(pub String);

impl From<String> for Failure {
    fn from(cause: String) -> Self {
        Self(cause)
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        eprintln!("error: {}", self.0);
        crate::failure::remember("Page", &self.0);
        // Tells the service worker that Mangarove answered, so this is not taken for "Mangarove is down".
        (StatusCode::BAD_GATEWAY, [("x-mangarove-error", "1")], failure(&self.0)).into_response()
    }
}

/// The address this site was asked on, for links when `PUBLIC_URL` is not set. Only a plain host
/// and an http or https scheme are taken from the request; anything else gives localhost.
pub fn asked_site(headers: &HeaderMap) -> String {
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    let is_host = !host.is_empty() && host.len() <= 255 && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c));
    let scheme = match headers.get("x-forwarded-proto").and_then(|h| h.to_str().ok()) {
        Some("https") => "https",
        _ => "http",
    };
    format!("{scheme}://{}{}", if is_host { host } else { "localhost" }, crate::base::get())
}

/// Whether the browser reached this site over HTTPS, as the proxy in front says.
pub fn is_https(headers: &HeaderMap) -> bool {
    headers.get("x-forwarded-proto").and_then(|h| h.to_str().ok()) == Some("https")
}

/// Suwayomi's address for pages, without a user and password that may be in it.
pub fn suwayomi_address_shown() -> String {
    let address = SUWAYOMI_ADDRESS.get().map_or("", String::as_str);
    match reqwest::Url::parse(address) {
        Ok(mut url) => {
            let _ = url.set_username("");
            let _ = url.set_password(None);
            url.to_string()
        }
        Err(_) => address.to_string(),
    }
}

pub fn picture(mime: &str, cache: &'static str, body: Body) -> Response {
    // Sources are untrusted: never serve anything but an image from this origin.
    const IMAGES: [&str; 5] = ["image/jpeg", "image/png", "image/gif", "image/webp", "image/avif"];
    let lower = mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    let mime = if IMAGES.contains(&lower.as_str()) { lower.as_str() } else { "application/octet-stream" };
    ([(header::CONTENT_TYPE, mime.to_string()), (header::CACHE_CONTROL, cache.to_string())], body).into_response()
}

/// Other sites cannot send this header, so it stops cross-site requests. Chapters kept on a
/// device before the rename still have scripts that send the old name.
pub fn is_own_request(headers: &HeaderMap) -> bool {
    headers.contains_key("x-mangarove") || headers.contains_key("x-yomu")
}

pub fn outcome(result: Result<(), String>) -> Response {
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(cause) => {
            eprintln!("action: {cause}");
            crate::failure::remember("Action", &cause);
            // In words, for the page to show (web/nav.js, send).
            (StatusCode::BAD_GATEWAY, [("x-mangarove-error", "1")], crate::failure::said(&cause)).into_response()
        }
    }
}

/// Pause between preloaded pages, to stay polite to the sources.
pub const WARM_PAUSE: Duration = Duration::from_millis(60);

/// How long a check may go without moving on before the Updates page says so. CHECK_STUCK_AFTER
/// (seconds) is for tests.
fn stuck_after() -> Duration {
    std::env::var("CHECK_STUCK_AFTER").ok().and_then(|s| s.parse().ok()).map_or(Duration::from_secs(600), Duration::from_secs)
}

/// What of the library pages show, in short, to tell a fetch that brings news (`Cached::watching`).
#[allow(clippy::ptr_arg)] // the type of `Cached<Vec<Card>>`'s digest
pub fn library_digest(cards: &Vec<Card>) -> u64 {
    digest(cards.iter().map(|c| {
        (c.id, c.unread_count, c.download_count, c.in_library_at.as_str(), c.categories.nodes.iter().map(|n| n.id).collect::<Vec<_>>())
    }))
}

#[allow(clippy::ptr_arg)]
pub fn categories_digest(categories: &Vec<Category>) -> u64 {
    digest(categories.iter().map(|c| (c.id, c.name.as_str())))
}

pub fn updates_digest(updates: &(Vec<Update>, Option<usize>)) -> u64 {
    digest(updates.0.iter().map(|u| (u.id, u.is_read, u.last_page_read)))
}

fn digest<T: std::hash::Hash>(items: impl Iterator<Item = T>) -> u64 {
    use std::hash::Hasher;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for item in items {
        item.hash(&mut hasher);
    }
    hasher.finish()
}

#[cfg(test)]
mod tests {
    #[test]
    fn links_take_only_a_plain_host_from_the_request() {
        let asked = |host: &str, proto: &str| {
            let mut headers = axum::http::HeaderMap::new();
            headers.insert("host", host.parse().unwrap());
            headers.insert("x-forwarded-proto", proto.parse().unwrap());
            super::asked_site(&headers)
        };
        assert_eq!(asked("manga.example.com", "https"), "https://manga.example.com");
        assert_eq!(asked("[::1]:8080", "http"), "http://[::1]:8080");
        assert_eq!(asked("evil.example/x?", "https"), "https://localhost");
        assert_eq!(asked("manga.example.com", "javascript"), "http://manga.example.com");
    }

    #[test]
    fn only_pictures_are_served_as_pictures() {
        let kind = |mime: &str| {
            super::picture(mime, "no-store", axum::body::Body::empty()).headers()["content-type"].to_str().unwrap().to_string()
        };
        assert_eq!(kind("image/PNG"), "image/png");
        assert_eq!(kind("image/webp; q=1"), "image/webp");
        for bad in ["image/svg+xml", "image/SVG+xml", "text/html", "image/x-icon; svg", ""] {
            assert_eq!(kind(bad), "application/octet-stream", "{bad}");
        }
    }

    #[test]
    fn only_addresses_other_machines_reach_are_open() {
        assert!(super::is_open_address("0.0.0.0:8080") && super::is_open_address("192.168.1.5:80") && super::is_open_address("[::]:8080"));
        assert!(
            !super::is_open_address("unix:/run/mangarove.sock")
                && !super::is_open_address("127.0.0.1:8080")
                && !super::is_open_address("localhost:8080")
        );
    }
}
