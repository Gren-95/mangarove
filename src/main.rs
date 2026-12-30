//! Mangarove: a fast web reader for a Suwayomi library. This file only starts the server; the
//! parts of the site are in pages/, what they share in app.rs and ui.rs.
#[macro_use]
mod icons;
// Before the other modules, so all of them have tr! and tr_html!.
#[macro_use]
mod i18n;
mod accent;
mod anilist;
mod app;
mod auth;
mod automation;
mod base;
mod batch;
mod browse;
mod cached;
mod calendar;
mod chapters;
mod decode;
mod duplicates;
mod extensions;
mod failure;
mod favourites;
mod feeds;
mod filter_ui;
mod filters;
mod finished;
mod groups;
mod health;
mod hidden;
mod images;
mod library;
mod locked;
mod mangaupdates;
mod migrate;
mod moves;
mod notes;
mod oidc;
mod pages;
mod places;
mod privacy;
mod prune;
mod push;
mod quality;
mod saving;
mod scanners;
mod search;
mod searches;
mod settings;
mod slow;
mod space;
mod stats;
mod status;
mod store;
mod suwayomi;
mod tags;
mod telegram;
mod tracking;
mod ui;
mod updates;
mod webhooks;
mod work;

use app::{App, CSP};
use axum::{
    Router,
    http::{HeaderValue, header},
};
use cached::Cached;
use settings::Settings;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, atomic::AtomicI64},
};
use suwayomi::Suwayomi;
use tower_http::{compression::CompressionLayer, set_header::SetResponseHeaderLayer};

/// The login for a Suwayomi that asks for one: `SUWAYOMI_AUTH` (its mode), `SUWAYOMI_USER`, and
/// `SUWAYOMI_PASSWORD` or a file named in `SUWAYOMI_PASSWORD_FILE`.
fn suwayomi_login() -> Option<suwayomi::login::Login> {
    let setting = |name: &str, default: &str| std::env::var(name).unwrap_or_else(|_| default.into());
    let mode = setting("SUWAYOMI_AUTH", "");
    let user = setting("SUWAYOMI_USER", "");
    if mode.is_empty() && user.is_empty() {
        return None;
    }
    let password = match std::env::var("SUWAYOMI_PASSWORD_FILE") {
        Ok(file) => std::fs::read_to_string(&file).map(|p| p.trim_end_matches(['\r', '\n']).to_string()).unwrap_or_else(|e| {
            eprintln!("SUWAYOMI_PASSWORD_FILE: {e}");
            String::new()
        }),
        Err(_) => setting("SUWAYOMI_PASSWORD", ""),
    };
    // A user name alone means basic authentication, Suwayomi's oldest mode.
    let Some(mode) = (if mode.is_empty() { Some(suwayomi::login::Mode::Basic) } else { suwayomi::login::Mode::parse(&mode) }) else {
        eprintln!("SUWAYOMI_AUTH must be basic, simple or ui; signing in is off");
        return None;
    };
    Some(suwayomi::login::Login::new(mode, user, password))
}

#[tokio::main]
async fn main() {
    let setting = |name: &str, default: &str| std::env::var(name).unwrap_or_else(|_| default.into());
    if std::env::args().nth(1).as_deref() == Some("--health") {
        std::process::exit(health::check(&setting("LISTEN", "127.0.0.1:8080")).await);
    }
    // `mangarove --hash-password`, the password on the first line of the input: a hash for AUTH_PASSWORD_HASH.
    if std::env::args().nth(1).as_deref() == Some("--hash-password") {
        let mut password = String::new();
        let _ = std::io::stdin().read_line(&mut password);
        let password = password.trim_end_matches(['\n', '\r']);
        if password.is_empty() {
            eprintln!("give the password on the first line of the input");
            std::process::exit(2);
        }
        match auth::hash_password(password) {
            Ok(hash) => println!("{hash}"),
            Err(e) => fatal("cannot make a hash", e),
        }
        return;
    }
    let _ = app::SUWAYOMI_ADDRESS.set(setting("SUWAYOMI_URL", "http://127.0.0.1:4567"));
    match base::normalize(&setting("BASE_PATH", "")) {
        Some(path) => base::set(path),
        None => {
            eprintln!("BASE_PATH may only hold a path such as /manga: letters, digits, - . _ ~ and /");
            std::process::exit(2);
        }
    }
    let api = Suwayomi::new(setting("SUWAYOMI_URL", "http://127.0.0.1:4567"), suwayomi_login());
    let data = PathBuf::from(setting("DATA_DIR", "/data"));
    let provider = oidc::start(
        &setting("OIDC_ISSUER", ""),
        &setting("OIDC_CLIENT_ID", ""),
        &setting("OIDC_CLIENT_SECRET", ""),
        &setting("PUBLIC_URL", ""),
        &setting("OIDC_ALLOWED_GROUPS", ""),
        &setting("OIDC_PROVIDER_NAME", ""),
    )
    .unwrap_or_else(|cause| fatal("signing in through the provider is set up wrong", cause));
    let sessions = data.join("sessions.json");
    match auth::start(&setting("AUTH_USER", ""), &setting("AUTH_PASSWORD_HASH", ""), &setting("PUBLIC_URL", ""), sessions, provider) {
        Ok(true) => println!("login: on"),
        Ok(false) => {}
        Err(cause) => fatal("the login is set up wrong", cause),
    }
    let app = Arc::new(App {
        pages: images::Pages::new(api.clone()),
        library: Cached::watching(app::library_digest),
        categories: Cached::watching(app::categories_digest),
        updates: Cached::watching(app::updates_digest),
        sources: Cached::new(),
        results: browse::Results::default(),
        reading: AtomicI64::new(-1),
        saving: saving::Saving::default(),
        automation: automation::Automation::new(
            data.join("automation.json"),
            Arc::new(telegram::Telegram::new(
                data.join("telegram.json"),
                setting("TELEGRAM_API", "https://api.telegram.org"),
                setting("TELEGRAM_BOT_TOKEN", ""),
                setting("TELEGRAM_CHAT_ID", ""),
            )),
            setting("PUBLIC_URL", ""),
            Some(setting("DOWNLOADS_DIR", "")).filter(|d| !d.is_empty()).map(PathBuf::from),
        ),
        filters: Mutex::default(),
        filters_asked: Mutex::default(),
        covers: library::Covers::new(data.join("covers")),
        public_url: setting("PUBLIC_URL", "").trim_end_matches('/').to_string(),
        source_updates: extensions::Updates::default(),
        source_status: status::Statuses::default(),
        moves: moves::Moves::new(data.join("moves.json")),
        work: work::Work::default(),
        check_progress: Default::default(),
        hidden: hidden::Hidden::new(data.join("hidden-titles.json")),
        hidden_sources: hidden::Hidden::new(data.join("hidden-titles-sources.json")),
        queue_counts: Cached::new(),
        feed_key: feeds::Key::new(data.join("feed-key")),
        keeper: privacy::Keeper::new(data.join("privacy-key")),
        webhooks: Arc::new(webhooks::Webhooks::new(data.join("webhooks.json"))),
        calendar: Mutex::default(),
        read_dates: Cached::new(),
        not_duplicates: Cached::new(),
        push: push::Push::new(data.join("push-key"), data.join("push.json"), &setting("PUBLIC_URL", ""), &setting("PUSH_ENDPOINTS", "")),
        anilist: anilist::AniList::new(data.join("anilist.json"), setting("ANILIST_API", "https://graphql.anilist.co")),
        scanners: scanners::Scanners::new(
            |name| setting(name, ""),
            std::time::Duration::from_secs(setting("SCAN_CHECK_EVERY", "120").parse::<u64>().unwrap_or(120).max(1)),
            data.join("read-sync.json"),
        ),
        mangaupdates: mangaupdates::MangaUpdates::new(
            data.join("mangaupdates.json"),
            setting("MANGAUPDATES_API", "https://api.mangaupdates.com/v1"),
        ),
        places: places::Places::new(data.join("chapters.json")),
        tracking: Arc::new(tracking::Tracking::new(std::time::Duration::from_secs(
            setting("TRACK_RETRY_EVERY", "600").parse::<u64>().unwrap_or(600).max(1),
        ))),
        api,
    });
    // Ready before the first visit.
    tokio::spawn({
        let app = app.clone();
        async move { tokio::join!(app.frame(Settings::default()), app.latest_updates()) }
    });
    // The updates take Suwayomi a second or more to put together: ready before the first visit.
    tokio::spawn({
        let app = app.clone();
        async move {
            if let Err(cause) = app.latest_updates().await {
                eprintln!("updates at start: {cause}");
            }
        }
    });
    tokio::spawn(automation::Automation::watch(app.clone()));
    tokio::spawn(status::Statuses::watch(app.clone()));
    tokio::spawn(anilist::AniList::watch(app.clone()));
    tokio::spawn(mangaupdates::MangaUpdates::watch(app.clone()));
    tokio::spawn(scanners::Scanners::watch(app.clone()));
    tokio::spawn(scanners::Scanners::send(app.clone()));
    tokio::spawn(tracking::Tracking::watch(app.tracking.clone(), app.api.clone()));
    // The calendar's estimates, worked out again every hour.
    tokio::spawn({
        let app = app.clone();
        async move {
            loop {
                if let Err(cause) = app.make_calendar().await {
                    eprintln!("calendar: {cause}");
                }
                tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
            }
        }
    });
    moves::Moves::wake(app.clone()); // carries on with a list left by a restart
    tokio::spawn({
        let app = app.clone();
        async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                app.places.save();
            }
        }
    });
    tokio::spawn({
        let api = app.api.clone();
        async move {
            // Mangarove's read-only requests once, so a changed Suwayomi shows in the log right away.
            match api.version().await {
                Ok(version) if !suwayomi::is_tested(&version) => {
                    eprintln!("Suwayomi {version} is outside the tested builds {:?}", suwayomi::TESTED)
                }
                Ok(_) => {}
                Err(cause) => eprintln!("Suwayomi: {cause}"),
            }
            let checks = [
                api.library().await.err(),
                api.categories().await.err(),
                api.sources().await.err(),
                api.check().await.err(),
                api.downloads().await.err(),
                api.stored().await.err(),
                api.extensions().await.err(),
                api.check_settings().await.err(),
                api.updates(0).await.err(),
                api.history(0).await.err(),
                api.downloader_running().await.err(),
            ];
            let failed: Vec<String> = checks.into_iter().flatten().collect();
            if !failed.is_empty() {
                eprintln!("{} requests to Suwayomi failed at start: {}", failed.len(), failed.join("; "));
            }
        }
    });
    let header = |name, value| SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value));
    let router = Router::new()
        .merge(pages::library::routes())
        .merge(pages::favourites::routes())
        .merge(pages::finished::routes())
        .merge(pages::title::routes())
        .merge(pages::tracking::routes())
        .merge(pages::reader::routes())
        .merge(pages::browse::routes())
        .merge(pages::sources::routes())
        .merge(pages::moving::routes())
        .merge(pages::lists::routes())
        .merge(pages::offline::routes())
        .merge(pages::automation::routes())
        .merge(pages::categories::routes())
        .merge(pages::downloads::routes())
        .merge(pages::system::routes())
        .merge(pages::settings::routes())
        .merge(pages::setup::routes())
        .merge(pages::work::routes())
        .merge(pages::feeds::routes())
        .merge(pages::find::routes())
        .merge(pages::privacy::routes())
        .merge(pages::calendar::routes())
        .merge(pages::stats::routes())
        .merge(pages::duplicates::routes())
        .merge(pages::push::routes())
        .merge(pages::maintenance::routes())
        .merge(pages::login::routes())
        // Every route but a few needs a session when the built-in login is set up (src/auth.rs).
        .layer(axum::middleware::from_fn(auth::guard))
        .layer(axum::middleware::from_fn(slow::note))
        .layer(axum::middleware::from_fn(settings::renew))
        .layer(header(header::CONTENT_SECURITY_POLICY, CSP))
        .layer(header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        // Other sites may not load pictures and pages from here, nor keep a hold on its windows.
        .layer(header(axum::http::HeaderName::from_static("cross-origin-resource-policy"), "same-origin"))
        .layer(header(axum::http::HeaderName::from_static("cross-origin-opener-policy"), "same-origin"))
        .layer(header(header::REFERRER_POLICY, "same-origin"))
        .layer(header(header::CACHE_CONTROL, "private, no-cache"))
        .with_state(app);
    // Under a path, the path comes off before routing and goes back on the way out (src/base.rs).
    let router =
        if base::get().is_empty() { router } else { Router::new().fallback_service(router).layer(axum::middleware::from_fn(base::serve)) };
    // Every answer in its reader's language (src/i18n.rs).
    let router = router.layer(axum::middleware::from_fn(i18n::serve)).layer(CompressionLayer::new());

    let stop = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut term) => tokio::select! { _ = term.recv() => {}, _ = tokio::signal::ctrl_c() => {} },
            Err(e) => {
                eprintln!("no stop signal, only Ctrl+C: {e}");
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    };
    let listen = setting("LISTEN", "127.0.0.1:8080");
    app::LISTENS_OPENLY.store(app::is_open_address(&listen), std::sync::atomic::Ordering::Relaxed);
    if app::is_open_address(&listen) && auth::get().is_none() {
        eprintln!(
            "no login: anyone who can reach {listen} can read and change the library; set AUTH_USER and AUTH_PASSWORD_HASH, or put a proxy that asks for a login in front"
        );
    }
    if let Some(path) = listen.strip_prefix("unix:") {
        let _ = std::fs::remove_file(path);
        let socket = tokio::net::UnixListener::bind(path).unwrap_or_else(|e| fatal(&format!("cannot listen on {listen}"), e));
        println!("listening on {listen}");
        if let Err(e) = axum::serve(socket, router).with_graceful_shutdown(stop).await {
            fatal("stopped serving", e);
        }
    } else {
        let socket = tokio::net::TcpListener::bind(&listen).await.unwrap_or_else(|e| fatal(&format!("cannot listen on {listen}"), e));
        println!("listening on {listen}");
        if let Err(e) = axum::serve(socket, router).with_graceful_shutdown(stop).await {
            fatal("stopped serving", e);
        }
    }
}

/// Stops Mangarove with a message, for what it cannot do without: listening, or making requests at all.
pub fn fatal(what: &str, error: impl std::fmt::Display) -> ! {
    eprintln!("Mangarove stops: {what}: {error}");
    std::process::exit(1)
}

/// An HTTP client from its settings. Building one fails only when TLS cannot start, and every
/// client is made at start, so Mangarove stops then rather than later.
pub fn http_client(builder: reqwest::ClientBuilder) -> reqwest::Client {
    builder.build().unwrap_or_else(|e| fatal("cannot make an HTTP client", e))
}
