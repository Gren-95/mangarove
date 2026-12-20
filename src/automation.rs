//! Work the server does by itself: downloading ahead, cleaning up, and telling about new chapters.
use crate::groups::Groups;
use crate::library::View;
use crate::space;
use crate::suwayomi::{Card, Chapter, Res, Stored, Update};
use crate::App;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};
use tokio::sync::Mutex;

pub const AHEAD_CHOICES: [usize; 5] = [0, 2, 3, 5, 10];
/// New chapters of one title downloaded at most, per check, before telling about them.
pub const NEW_MOST_CHOICES: [usize; 3] = [3, 10, 25];
/// How long a message waits for new chapters to download.
const DOWNLOAD_WAIT: i64 = 30 * 60;
const LOOK_EVERY: Duration = Duration::from_secs(120);

/// Seconds between looks for new chapters: `NEW_CHAPTERS_EVERY`, shorter in tests.
fn look_every() -> Duration {
    std::env::var("NEW_CHAPTERS_EVERY").ok().and_then(|s| s.parse().ok()).filter(|s| *s > 0).map_or(LOOK_EVERY, Duration::from_secs)
}
/// Telegram allows 4096 characters.
const MAX_MESSAGE: usize = 3800;
const MAX_LABEL: usize = 80;
/// Seconds to keep trying a new chapter that does not open.
const GIVE_UP_AFTER: i64 = 24 * 3600;
/// Seconds between tries, to spare sources that are down or check their visitors.
const RETRY_AFTER: i64 = 15 * 60;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Config {
    /// Unread chapters to keep downloaded after the one being read.
    pub ahead: usize,
    /// Delete chapters that were downloaded ahead once they are read.
    pub clean: bool,
    pub notify: bool,
    /// Categories to tell about; empty means the whole library.
    pub categories: Vec<i64>,
    /// Do not disturb: hold messages between these local times ("22:00" to "08:00").
    pub quiet: bool,
    pub quiet_from: String,
    pub quiet_to: String,
    /// Hours between checks of whether each source answers; 0 turns them off.
    #[serde(default = "hourly")]
    pub source_checks: u32,
    /// Messages name titles of private categories too; otherwise they only count them.
    #[serde(default)]
    pub private_names: bool,
    /// Download new chapters of the chosen categories first, then tell about them.
    #[serde(default)]
    pub download_new: bool,
    #[serde(default = "new_most")]
    pub download_new_most: usize,
    /// Chapters Mangarove may keep downloaded by itself; 0 is no limit.
    #[serde(default)]
    pub limit: usize,
    #[serde(default)]
    pub at_limit: space::AtLimit,
    /// Discussion, other names and details from AniList on the page of a title. It sends names of titles to AniList.
    #[serde(default)]
    pub anilist: bool,
    /// The newest chapter and translating groups from MangaUpdates on the page of a title. It sends
    /// names of titles to MangaUpdates.
    #[serde(default)]
    pub mangaupdates: bool,
    /// Chapters read in Mangarove marked read in Komga and Kavita too, when they are set up.
    #[serde(default)]
    pub read_sync: bool,
    /// Leave out notes between chapters, and chapter 0, once something follows (`notes`).
    #[serde(default)]
    pub notes: crate::notes::Rule,
    /// The language of messages, notifications and webhooks, as a code of `i18n::LANGUAGES`;
    /// empty is English. They go out without a device to take it from.
    #[serde(default)]
    pub language: String,
    /// Favourites are offered (`favourites`): a star on titles, a row and a filter in the library,
    /// their own page.
    #[serde(default)]
    pub favourites: bool,
    /// Unread chapters to keep downloaded for favourites; 0 is as many as for the others.
    #[serde(default)]
    pub favourite_ahead: usize,
    /// Messages tell only about favourites, among the chosen categories.
    #[serde(default)]
    pub favourites_only: bool,
    /// The version of the setup walkthrough last gone through; below `SETUP` it shows.
    #[serde(default)]
    pub setup: u32,
}

/// The version of the setup walkthrough. Raised when it asks something new, so an install that went
/// through an older one sees it once more.
pub const SETUP: u32 = 1;

fn new_most() -> usize {
    10
}

fn hourly() -> u32 {
    1
}

impl Default for Config {
    /// A new install checks sources every hour, as an older file without the setting does.
    fn default() -> Self {
        Self {
            ahead: 0,
            clean: false,
            notify: false,
            categories: vec![],
            quiet: false,
            quiet_from: String::new(),
            quiet_to: String::new(),
            source_checks: hourly(),
            private_names: false,
            download_new: false,
            download_new_most: new_most(),
            limit: 0,
            at_limit: space::AtLimit::Stop,
            anilist: false,
            mangaupdates: false,
            read_sync: false,
            notes: crate::notes::Rule::Off,
            language: String::new(),
            favourites: false,
            favourite_ahead: 0,
            favourites_only: false,
            setup: 0,
        }
    }
}

pub const QUIET_FROM: &str = "22:00";
pub const QUIET_TO: &str = "08:00";

impl Config {
    /// The quiet hours, also when none were saved yet.
    pub fn quiet_hours(&self) -> (&str, &str) {
        let from = if minutes(&self.quiet_from).is_some() { self.quiet_from.as_str() } else { QUIET_FROM };
        let to = if minutes(&self.quiet_to).is_some() { self.quiet_to.as_str() } else { QUIET_TO };
        (from, to)
    }

    pub fn is_valid(&self) -> bool {
        AHEAD_CHOICES.contains(&self.ahead)
            && AHEAD_CHOICES.contains(&self.favourite_ahead)
            && NEW_MOST_CHOICES.contains(&self.download_new_most)
            && space::LIMIT_CHOICES.contains(&self.limit)
            && crate::status::EVERY_CHOICES.contains(&self.source_checks)
            && [&self.quiet_from, &self.quiet_to].iter().all(|time| time.is_empty() || minutes(time).is_some())
            && (self.language.is_empty() || crate::i18n::LANGUAGES.iter().any(|l| l.code == self.language))
    }

    /// Unread chapters to keep downloaded after the one being read, for a title with this metadata.
    fn ahead_for(&self, meta: &[crate::suwayomi::Meta]) -> usize {
        if self.favourites && self.favourite_ahead > 0 && crate::favourites::is_marked(meta) {
            self.favourite_ahead
        } else {
            self.ahead
        }
    }

    /// Whether messages tell about new chapters of this title: in the chosen categories, and a
    /// favourite when only those are told about.
    fn tells_about(&self, manga: i64, cards: &[Card]) -> bool {
        in_categories(manga, cards, &self.categories)
            && (!(self.favourites && self.favourites_only) || cards.iter().any(|c| c.id == manga && crate::favourites::is_marked(&c.meta)))
    }

    /// True while messages should wait.
    fn is_quiet_at(&self, now: i64) -> bool {
        let (from, to) = self.quiet_hours();
        match (minutes(from), minutes(to)) {
            (Some(from), Some(to)) if self.quiet => in_window(from, to, now),
            _ => false,
        }
    }
}

/// Minutes after midnight of "HH:MM".
fn minutes(time: &str) -> Option<i64> {
    let (hours, mins) = time.split_once(':')?;
    let (hours, mins): (i64, i64) = (hours.parse().ok()?, mins.parse().ok()?);
    ((0..24).contains(&hours) && (0..60).contains(&mins) && time.len() == 5).then_some(hours * 60 + mins)
}

/// Whether `now` (minutes after midnight) is in the window; it may run past midnight.
fn in_window(from: i64, to: i64, now: i64) -> bool {
    if from <= to {
        from <= now && now < to
    } else {
        now >= from || now < to
    }
}

fn local_minutes() -> i64 {
    let now = jiff::ZonedDateTime::now();
    i64::from(now.hour()) * 60 + i64::from(now.minute())
}

/// The format of automation.json. Version 0 is every file from before versions were written
/// (up to 0.11); each release only added fields, so it needs no change.
const FORMAT: crate::store::Format = crate::store::Format { version: 1, upgrade: |_, _| {} };

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    version: u64,
    config: Config,
    /// Chapters up to this time (seconds) have been looked at.
    told: i64,
    /// New chapters that are not in a message yet, because they did not open so far.
    waiting: Vec<Update>,
    /// When the waiting chapters were last tried (seconds).
    tried: i64,
    /// Chapters downloaded by this server on its own. Only these are ever deleted again.
    downloaded: HashSet<i64>,
    /// New chapters asked to download before telling about them, and when.
    fetching: HashMap<i64, i64>,
    /// Why downloads by Mangarove were held back the last time, if they were.
    held: Option<String>,
}

pub struct Automation {
    file: PathBuf,
    saved: Mutex<Saved>,
    pub telegram: Arc<crate::telegram::Telegram>,
    /// Address of this site, for the link in messages.
    public_url: String,
    /// Suwayomi's downloads, when mounted: for the free space of the disk.
    downloads_dir: Option<PathBuf>,
}

impl Automation {
    pub fn new(file: PathBuf, telegram: Arc<crate::telegram::Telegram>, public_url: String, downloads_dir: Option<PathBuf>) -> Self {
        // A damaged file starts empty: then no download counts as ours, so nothing is deleted.
        let mut saved = Saved { version: FORMAT.version, ..crate::store::read(&file, &FORMAT) };
        // A first start tells only about what arrives from then on.
        if saved.told == 0 {
            saved.told = now();
        }
        crate::notes::set_rule(saved.config.notes);
        crate::favourites::set_on(saved.config.favourites);
        crate::pages::setup::set_state(&saved.config);
        Self { file, saved: Mutex::new(saved), telegram, public_url, downloads_dir }
    }

    /// Why downloads by Mangarove were held back the last time, and how many it keeps now.
    pub async fn held(&self) -> Option<String> {
        self.saved.lock().await.held.clone()
    }

    pub fn downloads_dir(&self) -> Option<&std::path::Path> {
        self.downloads_dir.as_deref()
    }

    /// Chapters Mangarove downloaded by itself.
    pub async fn own_downloads(&self) -> HashSet<i64> {
        self.saved.lock().await.downloaded.clone()
    }

    pub async fn config(&self) -> Config {
        self.saved.lock().await.config.clone()
    }

    pub async fn configure(&self, config: Config) -> Res<()> {
        let mut saved = self.saved.lock().await;
        if config.notify && !saved.config.notify {
            saved.told = now(); // only what arrives from here on
        }
        crate::notes::set_rule(config.notes);
        crate::favourites::set_on(config.favourites);
        crate::pages::setup::set_state(&config);
        saved.config = config;
        self.write(&saved)
    }

    fn write(&self, saved: &Saved) -> Res<()> {
        crate::store::write(&self.file, saved)
    }

    /// Called while a chapter is being read.
    pub async fn reading(&self, app: &App, chapter: i64, is_finished: bool) -> Res<()> {
        let mut saved = self.saved.lock().await;
        let clean = saved.config.clean && is_finished;
        let most_ahead = saved.config.ahead.max(if saved.config.favourites { saved.config.favourite_ahead } else { 0 });
        let tells_finished = is_finished && app.webhooks.wants("title_finished");
        if most_ahead == 0 && !clean && !tells_finished {
            return Ok(());
        }
        let manga = app.api.manga(app.api.manga_id_of(chapter).await?).await?;
        if !manga.in_library {
            return Ok(());
        }
        let ahead = saved.config.ahead_for(&manga.meta);
        let is_complete = matches!(manga.status.as_str(), "COMPLETED" | "PUBLISHING_FINISHED");
        if tells_finished && is_complete && Groups::for_title(&manga).unread(&manga.chapters.nodes) == 0 {
            let title = crate::webhooks::Title { id: manga.id, title: manga.title.clone(), chapters: vec![] };
            // In the language of messages, not of the reader's device.
            crate::i18n::within(&saved.config.language, async {
                let event = crate::webhooks::Event::new("title_finished", tr!("message-event-read-to-end")).with_titles(vec![title]);
                app.emit_as(event, saved.config.private_names).await;
            })
            .await;
        }
        let wanted = to_download(&manga.chapters.nodes, chapter, ahead, &Groups::for_title(&manga));
        let wanted = self.make_room(app, &mut saved, wanted).await?;
        if !wanted.is_empty() {
            app.api.download(&wanted).await?;
            saved.downloaded.extend(&wanted);
            self.write(&saved)?;
        }
        let finished = if clean { to_delete(&manga.chapters.nodes, chapter, &saved.downloaded) } else { Vec::new() };
        if !finished.is_empty() {
            app.api.delete_downloads(&finished).await?;
            saved.downloaded.retain(|id| !finished.contains(id));
            self.write(&saved)?;
        }
        Ok(())
    }

    pub async fn watch(app: Arc<App>) {
        // Webhooks about checks and downloads look more often, so a short check is not missed.
        tokio::spawn({
            let app = app.clone();
            async move {
                let mut seen = Seen::default();
                loop {
                    tokio::time::sleep(NOTICE_EVERY).await;
                    let language = app.automation.config().await.language;
                    if let Err(cause) = crate::i18n::within(&language, notice(&app, &mut seen)).await {
                        eprintln!("webhook events: {cause}");
                    }
                }
            }
        });
        loop {
            tokio::time::sleep(look_every()).await;
            // Messages, notifications and webhooks in the language set for them.
            let language = app.automation.config().await.language;
            if let Err(cause) = crate::i18n::within(&language, app.automation.look(&app)).await {
                eprintln!("new chapters: {cause}");
            }
        }
    }

    async fn look(&self, app: &App) -> Res<()> {
        let mut saved = self.saved.lock().await;
        let telegram = saved.config.notify && self.telegram.is_connected();
        let push = saved.config.notify && app.push.has_devices();
        let hooks = app.webhooks.wants("new_chapters");
        let tells = telegram || push || hooks;
        let fetches = saved.config.download_new;
        // One message per check, so wait until a running check is done.
        if !(tells || fetches) || app.api.check().await?.is_running {
            return Ok(());
        }
        let updates = app.api.updates(0).await?.0;
        let newest = updates.iter().map(time_of).max().unwrap_or(0);
        let has_news = newest > saved.told;
        let is_retry_due = !saved.waiting.is_empty() && now() - saved.tried >= RETRY_AFTER;
        if !has_news && !is_retry_due {
            return Ok(());
        }
        let cards = app.api.library().await?;
        if has_news {
            // Webhooks choose their own categories, so they get everything; Telegram only its own.
            let all = crate::groups::once(wanted(&updates, &cards, &[], saved.told), &cards);
            let chosen: Vec<Update> = all.iter().filter(|u| saved.config.tells_about(u.manga.id, &cards)).cloned().collect();
            if fetches {
                self.fetch_new(app, &mut saved, &chosen).await?;
            }
            if tells {
                saved.waiting.extend(if hooks { all } else { chosen });
            }
            saved.told = newest;
            self.write(&saved)?;
        }
        if !tells {
            return Ok(());
        }
        // Do not disturb: the chapters wait, and go out in one message when it ends.
        if saved.config.is_quiet_at(local_minutes()) {
            return Ok(());
        }
        saved.tried = now();
        let oldest_kept = now() - GIVE_UP_AFTER;
        saved.waiting.retain(|chapter| time_of(chapter) > oldest_kept && !is_read_by_now(chapter, &updates));
        let (ready, mut waiting) = split_ready(app, std::mem::take(&mut saved.waiting)).await;
        // Titles whose new chapters are still downloading wait for them, a while.
        let (ready, not_saved) = self.downloaded_yet(app, &saved, ready).await;
        let (ready, downloading): (Vec<_>, Vec<_>) = ready.into_iter().partition(|(_, is_done)| *is_done);
        waiting.extend(downloading.into_iter().flat_map(|(title, _)| title.into_iter().rev()));
        let ready: Vec<Vec<Update>> = ready.into_iter().map(|(title, _)| title).collect();
        saved.waiting = ready.iter().flatten().chain(&waiting).cloned().collect();
        if !ready.is_empty() {
            // Whoever opens the message must find the chapters on this site.
            app.refresh_lists().await?;
            if telegram || push {
                let unnamed = if saved.config.private_names {
                    HashSet::new()
                } else {
                    app.privacy(&crate::settings::Settings::default()).await.titles
                };
                let ours: Vec<Vec<Update>> = ready.iter().filter(|t| saved.config.tells_about(t[0].manga.id, &cards)).cloned().collect();
                if !ours.is_empty() && push {
                    // A device that does not answer must not hold up Telegram, nor send it twice.
                    if let Err(cause) = app.push.send(crate::push::note(&ours, &unnamed), None, now()).await {
                        eprintln!("push: {cause}");
                    }
                }
                if !ours.is_empty() && telegram {
                    self.send(&message(&ours, &self.public_url, &unnamed, &not_saved)).await?;
                }
            }
            if hooks {
                app.emit_as(new_chapters(&ready, &not_saved), saved.config.private_names).await;
            }
            for chapter in ready.iter().flatten() {
                saved.fetching.remove(&chapter.id);
            }
            saved.waiting = waiting;
        }
        self.write(&saved)
    }

    /// Asks for new chapters to download, a few per title, oldest first.
    async fn fetch_new(&self, app: &App, saved: &mut Saved, fresh: &[Update]) -> Res<()> {
        let most = saved.config.download_new_most;
        let wanted: Vec<i64> = by_title(fresh.to_vec()).iter().flat_map(|title| title.iter().take(most).map(|c| c.id)).collect();
        let wanted = self.make_room(app, saved, wanted).await?;
        if wanted.is_empty() {
            return Ok(());
        }
        app.api.download(&wanted).await?;
        saved.downloaded.extend(&wanted);
        saved.fetching.extend(wanted.iter().map(|id| (*id, now())));
        Ok(())
    }

    /// Each title, and whether its new chapters are done downloading: downloaded, failed, or
    /// waited for long enough. Also the chapters that were asked for and are not downloaded.
    async fn downloaded_yet(&self, app: &App, saved: &Saved, titles: Vec<Vec<Update>>) -> (Vec<(Vec<Update>, bool)>, HashSet<i64>) {
        let asked = |title: &Vec<Update>| title.iter().any(|c| saved.fetching.contains_key(&c.id));
        if !titles.iter().any(asked) {
            return (titles.into_iter().map(|t| (t, true)).collect(), HashSet::new());
        }
        let ids: Vec<i64> = titles.iter().map(|t| t[0].manga.id).collect();
        let (states, queue) = tokio::join!(app.api.chapters_of(&ids), app.api.downloads());
        // Without an answer, nothing is held up for long: the time limit still applies.
        let downloaded: HashSet<i64> = states.unwrap_or_default().into_iter().filter(|c| c.is_downloaded).map(|c| c.id).collect();
        let failed: HashSet<i64> = queue.unwrap_or_default().into_iter().filter(|d| d.state == "ERROR").map(|d| d.chapter.id).collect();
        downloads_done(titles, &saved.fetching, &downloaded, &failed, now())
    }

    /// Of the chapters Mangarove wants to download by itself, those there is room for. Removes
    /// its own oldest read chapters first when chosen; says why when some cannot come.
    async fn make_room(&self, app: &App, saved: &mut Saved, wanted: Vec<i64>) -> Res<Vec<i64>> {
        if wanted.is_empty() {
            return Ok(wanted);
        }
        if saved.config.limit == 0 && self.downloads_dir.is_none() {
            saved.held = None;
            return Ok(wanted);
        }
        let stored = app.api.stored().await?;
        let ours: Vec<&Stored> = stored.iter().filter(|c| saved.downloaded.contains(&c.id)).collect();
        let disk = self.downloads_dir.as_deref().and_then(space::disk);
        let plan = space::plan(&wanted, &ours, saved.config.limit, saved.config.at_limit, disk.as_ref());
        if !plan.delete.is_empty() {
            app.api.delete_downloads(&plan.delete).await?;
            saved.downloaded.retain(|id| !plan.delete.contains(id));
        }
        if let Some(why) = &plan.held {
            eprintln!("automatic downloads held back: {why}");
        }
        saved.held = plan.held;
        Ok(plan.download)
    }

    pub async fn send(&self, text: &str) -> Res<()> {
        self.telegram.send(text).await
    }
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

fn time_of(update: &Update) -> i64 {
    update.fetched_at.parse().unwrap_or(0)
}

fn to_download(chapters: &[Chapter], current: i64, ahead: usize, groups: &Groups) -> Vec<i64> {
    let Some(index) = chapters.iter().position(|c| c.id == current) else { return Vec::new() };
    std::iter::successors(groups.next(chapters, index), |i| groups.next(chapters, *i))
        .map(|i| &chapters[i])
        .filter(|c| !c.is_read)
        .take(ahead)
        .filter(|c| !c.is_downloaded)
        .map(|c| c.id)
        .collect()
}

/// Finished chapters from our own downloads. The current one stays, to allow a look back.
fn to_delete(chapters: &[Chapter], current: i64, ours: &HashSet<i64>) -> Vec<i64> {
    let is_done = |c: &&Chapter| c.is_read && c.is_downloaded && !c.is_bookmarked && c.id != current && ours.contains(&c.id);
    chapters.iter().filter(is_done).map(|c| c.id).collect()
}

/// Each title, and whether the new chapters asked for are done: downloaded, failed, or waited for
/// long enough. Also those of them that are not downloaded.
fn downloads_done(
    titles: Vec<Vec<Update>>,
    asked: &HashMap<i64, i64>,
    downloaded: &HashSet<i64>,
    failed: &HashSet<i64>,
    now: i64,
) -> (Vec<(Vec<Update>, bool)>, HashSet<i64>) {
    let mut not_saved = HashSet::new();
    let checked = titles
        .into_iter()
        .map(|title| {
            let mut is_done = true;
            for chapter in &title {
                let Some(asked_at) = asked.get(&chapter.id) else { continue };
                if downloaded.contains(&chapter.id) {
                    continue;
                }
                if failed.contains(&chapter.id) || now - asked_at >= DOWNLOAD_WAIT {
                    not_saved.insert(chapter.id);
                } else {
                    is_done = false;
                }
            }
            (title, is_done)
        })
        .collect();
    (checked, not_saved)
}

/// Whether a title of the library is in one of the categories; with none, any title is.
fn in_categories(manga: i64, cards: &[Card], categories: &[i64]) -> bool {
    cards.iter().any(|card| {
        card.id == manga
            && (categories.is_empty() || categories.iter().any(|c| View { category: Some(*c), ..View::default() }.admits(card)))
    })
}

/// New unread chapters in the chosen categories.
fn wanted(updates: &[Update], cards: &[Card], categories: &[i64], told: i64) -> Vec<Update> {
    updates.iter().filter(|u| time_of(u) > told && !u.is_read && in_categories(u.manga.id, cards, categories)).cloned().collect()
}

/// The webhook event for chapters that are ready.
fn new_chapters(ready: &[Vec<Update>], not_saved: &HashSet<i64>) -> crate::webhooks::Event {
    let titles = ready
        .iter()
        .map(|title| crate::webhooks::Title {
            id: title[0].manga.id,
            title: title[0].manga.title.clone(),
            chapters: title
                .iter()
                .map(|c| (c.id, if not_saved.contains(&c.id) { tr!("message-not-saved", chapter = &c.name) } else { c.name.clone() }))
                .collect(),
        })
        .collect();
    let count: usize = ready.iter().map(Vec::len).sum();
    let summary = tr!("message-new-chapters-count", count = count);
    crate::webhooks::Event::new("new_chapters", summary).with_titles(titles).with(serde_json::json!({ "not_saved": not_saved }))
}

/// What the webhook watcher saw last time.
#[derive(Default)]
struct Seen {
    started: bool,
    was_checking: bool,
    failed_downloads: HashSet<i64>,
    downloading: usize,
}

const NOTICE_EVERY: Duration = Duration::from_secs(30);

/// Events for webhooks about checks and downloads: what changed since the last look.
async fn notice(app: &App, seen: &mut Seen) -> Res<()> {
    use crate::webhooks::{Event, Title};
    let tells_check = app.webhooks.wants("check_done") || app.webhooks.wants("failing");
    let tells_downloads = app.webhooks.wants("download_failed") || app.webhooks.wants("downloads_done");
    if !tells_check && !tells_downloads {
        seen.started = false;
        return Ok(());
    }
    let (check, queue) = tokio::try_join!(app.api.check(), app.api.downloads())?;
    let failed: HashSet<i64> = queue.iter().filter(|d| d.state == "ERROR").map(|d| d.chapter.id).collect();
    let downloading = queue.len() - failed.len();
    // The first look only learns how things are.
    if seen.started {
        if seen.was_checking && !check.is_running {
            let summary = tr!("message-event-check-done", titles = check.total, failed = check.failed.len());
            app.emit(
                Event::new("check_done", summary)
                    .with(serde_json::json!({ "titles_checked": check.total, "titles_failed": check.failed.len() })),
            )
            .await;
            if !check.failed.is_empty() {
                let titles = check.failed.iter().map(|t| Title { id: t.id, title: t.title.clone(), chapters: vec![] }).collect();
                app.emit(Event::new("failing", tr!("message-event-titles-failing")).with_titles(titles)).await;
            }
        }
        let fresh: Vec<_> = queue.iter().filter(|d| d.state == "ERROR" && !seen.failed_downloads.contains(&d.chapter.id)).collect();
        if !fresh.is_empty() {
            let mut titles: Vec<Title> = Vec::new();
            for item in &fresh {
                match titles.iter_mut().find(|t| t.id == item.manga.id) {
                    Some(title) => title.chapters.push((item.chapter.id, item.chapter.name.clone())),
                    None => titles.push(Title {
                        id: item.manga.id,
                        title: item.manga.title.clone(),
                        chapters: vec![(item.chapter.id, item.chapter.name.clone())],
                    }),
                }
            }
            let summary = tr!("message-event-downloads-failed", count = fresh.len());
            app.emit(Event::new("download_failed", summary).with_titles(titles)).await;
        }
        if seen.downloading > 0 && downloading == 0 {
            app.emit(
                Event::new("downloads_done", tr!("message-event-downloads-finished")).with(serde_json::json!({ "failed": failed.len() })),
            )
            .await;
        }
    }
    *seen = Seen { started: true, was_checking: check.is_running, failed_downloads: failed, downloading };
    Ok(())
}

fn is_read_by_now(chapter: &Update, updates: &[Update]) -> bool {
    updates.iter().any(|update| update.id == chapter.id && update.is_read)
}

/// One list per title, oldest chapter first.
fn by_title(chapters: Vec<Update>) -> Vec<Vec<Update>> {
    let mut titles: Vec<Vec<Update>> = Vec::new();
    for chapter in chapters {
        match titles.iter_mut().find(|t| t[0].manga.id == chapter.manga.id) {
            Some(title) => title.push(chapter),
            None => titles.push(vec![chapter]),
        }
    }
    for title in &mut titles {
        // The feed is newest first, also within one check.
        title.reverse();
        title.sort_by_key(time_of);
    }
    titles
}

/// Titles whose first new chapter really opens, and the chapters of all others.
async fn split_ready(app: &App, chapters: Vec<Update>) -> (Vec<Vec<Update>>, Vec<Update>) {
    let (mut ready, mut waiting) = (Vec::new(), Vec::new());
    for title in by_title(chapters) {
        match app.pages.count(title[0].id).await {
            Ok(_) => ready.push(title),
            Err(cause) => {
                eprintln!("new chapter {} does not open yet: {cause}", title[0].id);
                waiting.extend(title.into_iter().rev());
            }
        }
    }
    (ready, waiting)
}

/// Titles lead to the title and chapter names to the chapter.
/// Titles in `unnamed` are only counted, at the end.
fn message(titles: &[Vec<Update>], public_url: &str, unnamed: &HashSet<i64>, not_saved: &HashSet<i64>) -> String {
    let (titles, private): (Vec<&Vec<Update>>, Vec<&Vec<Update>>) = titles.iter().partition(|t| !unnamed.contains(&t[0].manga.id));
    let private_count: usize = private.iter().map(|t| t.len()).sum();
    let site = public_url.trim_end_matches('/');
    let link = |path: String, label: &str| {
        let short: String = label.chars().take(MAX_LABEL).collect();
        if site.is_empty() {
            escape(&short)
        } else {
            format!("<a href=\"{}\">{}</a>", escape(&format!("{site}{path}")), escape(&short))
        }
    };
    let mut text = tr!("message-telegram-heading") + "\n";
    let titles = titles.as_slice();
    for (i, title) in titles.iter().enumerate() {
        let manga = &title[0].manga;
        let chapter = |c: &Update| {
            let name = link(format!("/r/{}", c.id), &c.name);
            if not_saved.contains(&c.id) {
                tr!("message-not-saved", chapter = name)
            } else {
                name
            }
        };
        let chapters = match title.as_slice() {
            [first, .., last] if title.len() > 3 => {
                tr!("message-telegram-chapters", count = title.len(), first = chapter(first), last = chapter(last))
            }
            few => few.iter().map(chapter).collect::<Vec<_>>().join(", "),
        };
        let line = format!("\n<b>{}</b>\n{chapters}\n", link(format!("/m/{}", manga.id), &manga.title));
        if text.chars().count() + line.chars().count() > MAX_MESSAGE {
            text += &format!(
                "\n{}",
                tr!(
                    "message-telegram-more-titles",
                    count = titles.len() - i,
                    link = link("/updates?unread=1".into(), &tr!("message-telegram-updates"))
                )
            );
            break;
        }
        text += &line;
    }
    if private_count > 0 {
        text += &format!("\n{}\n", tr!("message-telegram-private", count = private_count));
    }
    text.trim_end().into()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_telegram() -> Arc<crate::telegram::Telegram> {
        Arc::new(crate::telegram::Telegram::new(
            std::env::temp_dir().join("mangarove-no-telegram.json"),
            String::new(),
            String::new(),
            String::new(),
        ))
    }

    /// automation.json as each earlier release wrote it.
    const EARLIER: [(&str, &str); 5] = [
        (
            "first automation",
            r#"{"config":{"ahead":3,"clean":true,"notify":true,"categories":[2]},"told":1765000000,"downloaded":[20010,20011]}"#,
        ),
        (
            "waiting chapters",
            r#"{"config":{"ahead":3,"clean":true,"notify":true,"categories":[2]},"told":1765000000,"waiting":[],"tried":1765000100,"downloaded":[20010,20011]}"#,
        ),
        (
            "quiet hours",
            r#"{"config":{"ahead":3,"clean":true,"notify":true,"categories":[2],"quiet":true,"quiet_from":"23:00","quiet_to":""},"told":1765000000,"waiting":[],"tried":0,"downloaded":[20010,20011]}"#,
        ),
        (
            "source checks",
            r#"{"config":{"ahead":3,"clean":true,"notify":true,"categories":[2],"quiet":false,"quiet_from":"","quiet_to":"","source_checks":6},"told":1765000000,"waiting":[],"tried":0,"downloaded":[20010,20011]}"#,
        ),
        (
            "private names",
            r#"{"version":1,"config":{"ahead":3,"clean":true,"notify":true,"categories":[2],"quiet":false,"quiet_from":"","quiet_to":"","source_checks":1,"private_names":false},"told":1765000000,"waiting":[],"tried":0,"downloaded":[20010,20011]}"#,
        ),
    ];

    #[test]
    fn opens_the_files_of_every_earlier_release() {
        let dir = std::env::temp_dir().join(format!("mangarove-automation-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (release, text) in EARLIER {
            let file = dir.join(format!("{}.json", release.replace(' ', "-")));
            std::fs::write(&file, text).unwrap();
            let automation = Automation::new(file.clone(), no_telegram(), String::new(), None);
            let saved = automation.saved.try_lock().unwrap();
            assert_eq!((saved.config.ahead, saved.config.notify, saved.told), (3, true, 1765000000), "{release}");
            assert_eq!(saved.downloaded, HashSet::from([20010, 20011]), "{release}: which downloads are ours");
            assert!(saved.config.is_valid(), "{release}");
            assert_eq!(saved.config.source_checks, if release == "source checks" { 6 } else { 1 }, "{release}");
            automation.write(&saved).unwrap();
            let written: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
            assert_eq!(written["version"], FORMAT.version, "{release}: written in the current format");
        }
        assert!(!crate::store::notices().iter().any(|n| n.contains("source-checks") || n.contains("first-automation")));
        let fresh = Automation::new(dir.join("none.json"), no_telegram(), String::new(), None);
        assert_eq!(fresh.saved.try_lock().unwrap().config.source_checks, 1, "a new install checks sources every hour");
    }
    use crate::suwayomi::{Id, Nodes, UpdateManga};

    fn chapter(id: i64, is_read: bool, is_downloaded: bool) -> Chapter {
        Chapter {
            id,
            name: String::new(),
            chapter_number: id as f64,
            source_order: id,
            is_read,
            is_downloaded,
            is_bookmarked: false,
            last_page_read: 0,
            scanlator: None,
            upload_date: String::new(),
            page_count: -1,
        }
    }

    fn card(id: i64, category: i64) -> Card {
        Card {
            id,
            title: String::new(),
            author: None,
            unread_count: 1,
            download_count: 0,
            last_read_chapter: None,
            in_library_at: "0".into(),
            categories: Nodes { nodes: vec![Id { id: category }] },
            status: String::new(),
            source: None,
            genre: vec![],
            meta: vec![],
        }
    }

    fn update(manga: i64, name: &str, at: i64, is_read: bool) -> Update {
        let title = format!("Title {manga}");
        Update {
            id: at,
            name: name.into(),
            fetched_at: at.to_string(),
            is_read,
            last_page_read: 0,
            manga: UpdateManga { id: manga, title, in_library_at: "0".into() },
            chapter_number: 1.0,
            scanlator: None,
        }
    }

    #[test]
    fn keeps_the_next_unread_chapters_downloaded() {
        let list =
            [chapter(1, true, false), chapter(2, true, false), chapter(3, false, true), chapter(4, false, false), chapter(5, false, false)];
        assert_eq!(to_download(&list, 1, 2, &Groups::default()), [4]);
        assert_eq!(to_download(&list, 1, 3, &Groups::default()), [4, 5]);
        assert!(to_download(&list, 5, 3, &Groups::default()).is_empty());
        assert!(to_download(&list, 99, 3, &Groups::default()).is_empty());
    }

    #[test]
    fn deletes_only_its_own_finished_downloads() {
        let mut list =
            [chapter(1, true, true), chapter(2, true, true), chapter(3, true, true), chapter(4, true, true), chapter(5, false, true)];
        list[2].is_bookmarked = true;
        // 1 was downloaded by hand, 3 is bookmarked, 4 is being read, 5 is unread.
        assert_eq!(to_delete(&list, 4, &HashSet::from([2, 3, 4, 5])), [2]);
    }

    #[test]
    fn tells_only_what_is_new_unread_and_wanted() {
        let updates =
            [update(1, "Ch. 3", 30, false), update(2, "Ch. 9", 28, false), update(1, "Ch. 1", 27, true), update(1, "Ch. 0", 10, false)];
        let cards = [card(1, 5), card(2, 6)];
        let names = |categories: &[i64], told| wanted(&updates, &cards, categories, told).into_iter().map(|u| u.name).collect::<Vec<_>>();
        assert_eq!(names(&[5], 20), ["Ch. 3"]);
        assert_eq!(names(&[], 20), ["Ch. 3", "Ch. 9"]);
        assert!(names(&[5], 30).is_empty());
    }

    #[test]
    fn favourites_get_their_own_chapters_ahead_and_may_be_the_only_ones_told_about() {
        let favourite = vec![crate::suwayomi::Meta { key: crate::favourites::META.into(), value: "1".into() }];
        let mut config = Config { ahead: 2, favourite_ahead: 5, ..Config::default() };
        assert_eq!(config.ahead_for(&favourite), 2, "favourites off");
        config.favourites = true;
        assert_eq!((config.ahead_for(&favourite), config.ahead_for(&[])), (5, 2));
        config.favourite_ahead = 0;
        assert_eq!(config.ahead_for(&favourite), 2, "0 is as many as for the others");
        let mut cards = [card(1, 5), card(2, 6)];
        cards[1].meta = favourite;
        assert!(config.tells_about(1, &cards) && config.tells_about(2, &cards));
        config.favourites_only = true;
        assert!(!config.tells_about(1, &cards) && config.tells_about(2, &cards));
        config.categories = vec![5];
        assert!(!config.tells_about(2, &cards), "still only the chosen categories");
    }

    #[test]
    fn links_to_the_title_and_the_chapters_in_reading_order() {
        let titles = by_title(vec![update(1, "Ch. 3", 30, false), update(1, "A <b> & \"c\"", 29, false)]);
        assert_eq!(
            message(&titles, "https://x/", &HashSet::new(), &HashSet::new()),
            "New chapters\n\n<b><a href=\"https://x/m/1\">Title 1</a></b>\n\
             <a href=\"https://x/r/29\">A &lt;b&gt; &amp; &quot;c&quot;</a>, <a href=\"https://x/r/30\">Ch. 3</a>"
        );
        assert_eq!(message(&titles[..1], "", &HashSet::new(), &HashSet::new()).lines().nth(2), Some("<b>Title 1</b>"));
    }

    #[test]
    fn titles_of_private_categories_are_only_counted() {
        let titles = by_title(vec![update(1, "Ch. 3", 30, false), update(2, "Secret 1", 31, false), update(2, "Secret 2", 32, false)]);
        let text = message(&titles, "https://x", &HashSet::from([2]), &HashSet::new());
        assert!(!text.contains("Title 2") && !text.contains("Secret") && !text.contains("/m/2") && !text.contains("/r/31"), "{text}");
        assert!(text.contains("Title 1") && text.ends_with("2 new chapters in private categories"), "{text}");
        let one = message(&titles[1..2], "", &HashSet::from([2]), &HashSet::new());
        assert!(one.contains("new chapters in private categories"));
    }

    #[test]
    fn a_message_waits_for_its_downloads_but_not_for_ever() {
        let titles =
            by_title(vec![update(1, "a", 30, false), update(1, "b", 31, false), update(2, "c", 32, false), update(3, "d", 33, false)]);
        let asked = HashMap::from([(30, 1000), (31, 1000), (32, 1000), (33, 1000 - DOWNLOAD_WAIT)]);
        let (checked, not_saved) = downloads_done(titles, &asked, &HashSet::from([30]), &HashSet::from([32]), 1100);
        let done: Vec<bool> = checked.iter().map(|(_, done)| *done).collect();
        // Title 1 still downloads chapter 31; 32 failed; 33 waited long enough.
        assert_eq!(done, [false, true, true]);
        assert_eq!(not_saved, HashSet::from([32, 33]));
    }

    #[test]
    fn the_webhook_event_lists_titles_and_chapters_not_saved() {
        let ready = by_title(vec![update(1, "Ch. 3", 30, false), update(1, "Ch. 4", 31, false), update(2, "Ch. 9", 32, false)]);
        let event = new_chapters(&ready, &HashSet::from([31]));
        assert_eq!((event.kind, event.summary.as_str(), event.titles.len()), ("new_chapters", "3 new chapters", 2));
        assert_eq!(event.titles[0].chapters, [(30, "Ch. 3".to_string()), (31, "Ch. 4 (not saved)".to_string())]);
        assert_eq!(event.extra["not_saved"], serde_json::json!([31]));
    }

    #[test]
    fn chapters_that_did_not_download_say_so() {
        let titles = by_title(vec![update(1, "Ch. 3", 30, false), update(1, "Ch. 4", 31, false)]);
        let text = message(&titles, "", &HashSet::new(), &HashSet::from([31]));
        assert!(text.ends_with("Ch. 3, Ch. 4 (not saved)"), "{text}");
    }

    #[test]
    fn long_lists_fit_in_one_message_with_whole_links() {
        let titles = by_title((0..200).map(|i| update(i, &"x&".repeat(400), 50, false)).collect());
        let text = message(&titles, "https://x", &HashSet::new(), &HashSet::new());
        assert!(text.chars().count() < 4096 && text.contains("more titles"));
        assert_eq!(text.matches("<a ").count(), text.matches("</a>").count());
    }

    #[test]
    fn quiet_hours_can_run_past_midnight() {
        let config = |from: &str, to: &str| Config { quiet: true, quiet_from: from.into(), quiet_to: to.into(), ..Config::default() };
        let night = config("22:00", "08:00");
        assert!(night.is_quiet_at(23 * 60) && night.is_quiet_at(3 * 60) && night.is_quiet_at(22 * 60));
        assert!(!night.is_quiet_at(8 * 60) && !night.is_quiet_at(12 * 60));
        let lunch = config("12:00", "13:30");
        assert!(lunch.is_quiet_at(12 * 60 + 15) && !lunch.is_quiet_at(14 * 60));
        assert!(!Config { quiet: false, ..night.clone() }.is_quiet_at(23 * 60));
        // Nothing saved yet means the usual night.
        assert!(Config { quiet: true, ..Config::default() }.is_quiet_at(23 * 60));
        assert!(!config("7:00", "x").is_valid() && config("", "").is_valid() && night.is_valid());
    }

    #[test]
    fn state_saved_before_chapters_could_wait_still_loads() {
        let saved: Saved =
            serde_json::from_str(r#"{"config":{"ahead":3,"clean":true,"notify":true,"categories":[98]},"told":7,"downloaded":[1]}"#)
                .unwrap();
        assert!(saved.waiting.is_empty() && saved.told == 7);
    }
}
