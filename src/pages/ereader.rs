//! E-readers in Settings: the address of Suwayomi's catalogue for them (OPDS), what Suwayomi's
//! settings decide, and its KOReader sync. Mangarove builds neither again: both are Suwayomi's.
use crate::app::*;
use crate::suwayomi::{Ereader, KoSync, KoSyncRules, CHECKSUMS, STRATEGIES};
use crate::ui::*;
use axum::{extract::State, http::{HeaderMap, StatusCode}, response::{IntoResponse, Response}, routing::post, Json, Router};
use maud::{html, Html};
use serde::Deserialize;
use std::{sync::{Arc, Mutex}, time::{Duration, Instant}};

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/api/kosync", post(change_kosync))
}

/// Where Suwayomi serves its catalogue.
pub const OPDS_PATH: &str = "/api/opds/v1.2";
/// The KOReader sync server that KOReader itself suggests.
const PUBLIC_SYNC_SERVER: &str = "https://sync.koreader.rocks/";

/// The catalogue's address for e-readers: on `SUWAYOMI_PUBLIC_URL` when Suwayomi has an address
/// of its own, otherwise on this site's, where the proxy sends Suwayomi's paths to it.
pub fn opds_address(site: &str, suwayomi_public: Option<&str>) -> String {
    let base = suwayomi_public.map(str::trim).filter(|s| !s.is_empty()).unwrap_or(site);
    format!("{}{OPDS_PATH}", base.trim_end_matches('/'))
}

fn suwayomi_public() -> Option<String> {
    std::env::var("SUWAYOMI_PUBLIC_URL").ok().filter(|s| !s.trim().is_empty())
}

/// Whether Suwayomi is signed in to a KOReader sync server, asked at most once a minute.
static SIGNED_IN: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
const SIGNED_IN_FOR: Duration = Duration::from_secs(60);

pub async fn kosync_on(app: &App) -> bool {
    if let Some((at, is_on)) = *SIGNED_IN.lock().unwrap() {
        if at.elapsed() < SIGNED_IN_FOR {
            return is_on;
        }
    }
    // A Suwayomi without KOReader sync does not understand the question: off.
    let is_on = app.api.kosync_status().await.is_ok_and(|s| s.is_logged_in);
    remember_signed_in(is_on);
    is_on
}

fn remember_signed_in(is_on: bool) {
    *SIGNED_IN.lock().unwrap() = Some((Instant::now(), is_on));
}

#[derive(Deserialize)]
pub struct KoChange {
    op: String,
    #[serde(default)]
    server: String,
    #[serde(default)]
    user: String,
    #[serde(default)]
    password: String,
    #[serde(default)]
    forward: String,
    #[serde(default)]
    backward: String,
    #[serde(default)]
    checksum: String,
}

/// Sign in, sign out, and the rules. A refused sign in answers 400 with the sync server's reason.
pub async fn change_kosync(State(app): Shared, headers: HeaderMap, Json(change): Json<KoChange>) -> Response {
    if !is_own_request(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match change.op.as_str() {
        "connect" => {
            let server = change.server.trim();
            if !(server.starts_with("https://") || server.starts_with("http://")) || change.user.trim().is_empty() || change.password.is_empty() {
                return (StatusCode::BAD_REQUEST, "Fill in the server's address, a user name and a password.").into_response();
            }
            match app.api.kosync_connect(server, change.user.trim(), &change.password).await {
                Ok(_) => {
                    remember_signed_in(true);
                    StatusCode::NO_CONTENT.into_response()
                }
                Err(cause) => (StatusCode::BAD_REQUEST, format!("The sync server said: {}", crate::failure::short(&cause))).into_response(),
            }
        }
        "logout" => {
            let done = app.api.kosync_logout().await;
            if done.is_ok() {
                remember_signed_in(false);
            }
            outcome(done)
        }
        "rules" => {
            let rules = KoSyncRules {
                koreader_sync_strategy_forward: change.forward,
                koreader_sync_strategy_backward: change.backward,
                koreader_sync_checksum_method: change.checksum,
            };
            if !rules.is_known() {
                return StatusCode::BAD_REQUEST.into_response();
            }
            outcome(app.api.set_kosync_rules(&rules).await)
        }
        _ => StatusCode::BAD_REQUEST.into_response(),
    }
}

fn yes_no(is_on: bool) -> &'static str {
    if is_on { "Yes" } else { "No" }
}

/// What Suwayomi's login means for an e-reader.
fn login_note(mode: &str) -> (&'static str, &'static str) {
    match mode {
        "BASIC_AUTH" => ("Basic", "KOReader signs in with Suwayomi's user name and password."),
        "SIMPLE_LOGIN" | "UI_LOGIN" => (
            if mode == "SIMPLE_LOGIN" { "Simple" } else { "UI" },
            "KOReader can browse and read page by page with Suwayomi's user name and password, but downloading whole chapters needs Basic.",
        ),
        "NONE" => ("None", "Anyone who reaches the catalogue can use it. Give Suwayomi a login (Basic) before you let it past your proxy's login."),
        _ => ("Unknown", ""),
    }
}

/// The Settings section. `site`: this site's address.
pub fn ereader_section(site: &str, found: Option<&Ereader>) -> Html {
    let public = suwayomi_public();
    let address = opds_address(site, public.as_deref());
    html! {
        details id="ereaders" class="settings-section" {
            (section_head(icon!("tablet"), "E-readers"))
            p class="text-sm text-muted" {
                "Read on a Kobo, Kindle or other e-reader with KOReader. Suwayomi has a catalogue for e-readers and can share progress with KOReader, "
                "so pages read there count here too. The documentation, under E-readers, says how to set it up. For reading Mangarove itself on e-ink, see E-ink screen under This device."
            }
            div data-unit {
                h3 class="mt-4 text-sm font-semibold" { "Catalogue address (OPDS)" }
                div class="mt-1 flex items-center gap-1" {
                    input id="opds-address" class={ (FIELD) " min-w-0 flex-1 font-mono text-xs" } readonly value=(address) aria-label="Catalogue address" autocomplete="off";
                    button class=(BUTTON) data-copy=(address) title="Copy" { (icon!("check2-circle")) "Copy" }
                }
                p class="mt-1 text-xs text-muted" {
                    @if public.is_some() {
                        "Suwayomi's own address, from SUWAYOMI_PUBLIC_URL."
                    } @else {
                        "On this site's address: your proxy sends " code { "/api/opds/" } " and " code { "/api/v1/" } " to Suwayomi, past its own login. "
                        "When Suwayomi has an address of its own, set SUWAYOMI_PUBLIC_URL."
                    }
                }
            }
            @match found {
                None => {
                    p class="mt-4 text-sm text-muted" { "Suwayomi did not say how it is set up for e-readers. KOReader sync needs a newer Suwayomi." }
                }
                Some(found) => {
                    @let (login, note) = login_note(&found.auth_mode);
                    div data-unit {
                        h3 class="mt-5 text-sm font-semibold" { "What Suwayomi does" }
                        dl id="opds-facts" class="facts" {
                            dt { "Login" } dd data-fact="login" { (login) }
                            dt { "Pages read page by page count as progress" } dd data-fact="progress" { (yes_no(found.opds_enable_page_read_progress)) }
                            dt { "Chapters are saved as CBZ files" } dd data-fact="cbz" { (yes_no(found.download_as_cbz)) }
                            dt { "Only downloaded chapters are listed" } dd data-fact="downloaded" { (yes_no(found.opds_show_only_downloaded_chapters)) }
                            dt { "Downloading a chapter marks it read" } dd data-fact="read" { (yes_no(found.opds_mark_as_read_on_download)) }
                        }
                        @if !note.is_empty() {
                            p class={ "mt-2 text-xs " @if found.auth_mode == "NONE" { "text-highlight" } @else { "text-muted" } } role=[(found.auth_mode == "NONE").then_some("alert")] { (note) }
                        }
                        p class="mt-1 text-xs text-muted" { "These are changed in Suwayomi's own settings." }
                    }
                    (kosync_unit(found))
                }
            }
        }
    }
}

const STRATEGY_LABELS: [&str; 4] = ["Ask", "Go to KOReader's page", "Keep this page", "Do not sync"];

fn kosync_unit(found: &Ereader) -> Html {
    let KoSync { is_logged_in, server_address, username } = &found.sync;
    let choice = |name: &str, label: &str, chosen: &str| html! {
        fieldset class="mt-4" {
            legend class="setting-legend" { (icon!("arrow-repeat")) (label) }
            div class="choices" {
                @for (value, text) in STRATEGIES.iter().zip(STRATEGY_LABELS) {
                    // Suwayomi calls them by what is kept: "local" is its own progress, "remote" KOReader's.
                    label { input type="radio" name=(name) value=(value) autocomplete="off" checked[chosen == *value]; span { (text) } }
                }
            }
        }
    };
    html! {
        div id="kosync" data-unit {
            h3 class="mt-5 text-sm font-semibold" { "KOReader sync" }
            @if *is_logged_in {
                p class="mt-1 text-sm" {
                    "Suwayomi is signed in as " b { (username.as_deref().unwrap_or("")) } " at " span class="break-all" { (server_address.as_deref().unwrap_or("")) } "."
                }
                p class="mt-1 text-xs text-muted" {
                    "Sign in to the same server and user in KOReader: Tools, Progress sync. When a chapter opens here, Suwayomi asks the server where KOReader is, "
                    "and pages read here are sent to it."
                }
                (choice("ko-forward", "When KOReader read it more recently", &found.koreader_sync_strategy_forward))
                (choice("ko-backward", "When this side read it more recently", &found.koreader_sync_strategy_backward))
                fieldset class="mt-4" {
                    legend class="setting-legend" { (icon!("fingerprint")) "Find the same chapter by" }
                    div class="choices" {
                        @for (value, text) in CHECKSUMS.iter().zip(["What is in the file", "The file name"]) {
                            label { input type="radio" name="ko-checksum" value=(value) autocomplete="off" checked[found.koreader_sync_checksum_method == *value]; span { (text) } }
                        }
                    }
                    p class="mt-1 text-xs text-muted" { "Choose the same in KOReader under Progress sync, Document matching method (Binary or Filename)." }
                }
                p id="kosync-error" class="mt-2 text-sm text-highlight" role="alert" hidden {}
                button id="kosync-logout" class={ (BUTTON) " -ml-3 mt-3" } { (icon!("lock")) "Sign out" }
            } @else {
                p class="mt-1 text-xs text-muted" {
                    "Share progress with KOReader through a KOReader sync server: the public one, or your own. A user that does not exist yet is made on the server."
                }
                form id="kosync-form" class="mt-3 grid gap-2" {
                    label class="grid gap-1 text-sm" { "Server" input name="server" type="url" class=(FIELD) value=(server_address.as_deref().filter(|s| !s.is_empty()).unwrap_or(PUBLIC_SYNC_SERVER)) autocomplete="off" required; }
                    label class="grid gap-1 text-sm" { "User name" input name="user" class=(FIELD) value=(username.as_deref().unwrap_or("")) autocomplete="username" required; }
                    label class="grid gap-1 text-sm" { "Password" input name="password" type="password" class=(FIELD) autocomplete="current-password" required; }
                    p id="kosync-error" class="text-sm text-highlight" role="alert" hidden {}
                    div { button class={ (PRIMARY) " mt-1" } { (icon!("unlock")) "Sign in" } }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_is_on_suwayomis_own_address_when_it_has_one() {
        assert_eq!(opds_address("https://manga.example.com", None), "https://manga.example.com/api/opds/v1.2");
        assert_eq!(opds_address("https://manga.example.com", Some("https://suwayomi.example.com/")), "https://suwayomi.example.com/api/opds/v1.2");
        assert_eq!(opds_address("https://manga.example.com/", Some("  ")), "https://manga.example.com/api/opds/v1.2");
    }

    #[test]
    fn every_login_mode_is_explained() {
        for mode in ["NONE", "BASIC_AUTH", "SIMPLE_LOGIN", "UI_LOGIN"] {
            assert!(!login_note(mode).1.is_empty());
        }
        assert_eq!(login_note("SOMETHING").0, "Unknown");
    }
}
