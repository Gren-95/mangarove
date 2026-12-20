//! The built-in login (#1): one account that guards the one library, set by `AUTH_USER` and
//! `AUTH_PASSWORD_HASH` (Argon2id, made with `mangarove --hash-password`), and/or signing in
//! through an identity provider (#2, src/oidc.rs). Without either there is no login, as before,
//! and a proxy in front is expected to ask for one.
//!
//! Sessions are 256 random bits in an `HttpOnly` cookie; only their SHA-256 is kept, in
//! `sessions.json`, so a restart signs nobody out and the file is no key. Five wrong tries in
//! fifteen minutes and the login rests, and a wrong name takes as long as a wrong password.
use crate::locked::Locked;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use axum::{
    extract::Request,
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{path::PathBuf, sync::Mutex, sync::OnceLock};

pub const COOKIE: &str = "mangarove_session";
/// The state of a sign in at the identity provider, while it lasts.
pub const FLOW_COOKIE: &str = "mangarove_oidc";
/// How long a login lasts.
const LIFETIME: i64 = 30 * 24 * 3600;
const MOST_TRIES: usize = 5;
const TRY_WINDOW: i64 = 15 * 60;

/// What anyone may reach: the health check, the login page and what it is drawn with (also the
/// accent's sheets), and feeds, which carry a key of their own in their address.
const OPEN: [&str; 8] = [
    "/healthz",
    "/login",
    "/login/oidc",
    "/login/oidc/callback",
    "/static/app.css",
    "/static/m-plus-2.woff2",
    "/static/m-plus-2-latin-ext.woff2",
    "/static/icon.svg",
];

static AUTH: OnceLock<Auth> = OnceLock::new();

/// The login, when one is set up.
pub fn get() -> Option<&'static Auth> {
    AUTH.get()
}

pub struct Auth {
    /// The name and password hash, when the password login is set up.
    password: Option<(String, String)>,
    /// Signing in through an identity provider, when set up.
    oidc: Option<crate::oidc::Oidc>,
    /// The site's address starts with https, so the cookie is only sent over it.
    https: bool,
    file: PathBuf,
    sessions: Mutex<Sessions>,
    failures: Mutex<Vec<i64>>,
}

#[derive(Serialize, Deserialize, Default)]
struct Sessions {
    /// SHA-256 of each session's token, hex, and when it began.
    list: Vec<(String, i64)>,
    /// Who signed in, by the same digest.
    #[serde(default)]
    names: std::collections::HashMap<String, String>,
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

fn digest(token: &str) -> String {
    crate::privacy::hex(&Sha256::digest(token.as_bytes()))
}

/// The password login from its settings: none when neither is set; refused when one is missing or
/// the hash is not an Argon2id hash.
fn password(user: &str, hash: &str) -> Result<Option<(String, String)>, String> {
    match (user.is_empty(), hash.is_empty()) {
        (true, true) => return Ok(None),
        (false, true) => return Err("AUTH_USER is set, AUTH_PASSWORD_HASH is not".into()),
        (true, false) => return Err("AUTH_PASSWORD_HASH is set, AUTH_USER is not".into()),
        _ => {}
    }
    let parsed = PasswordHash::new(hash)
        .map_err(|e| format!("AUTH_PASSWORD_HASH is not a password hash ({e}); make one with: mangarove --hash-password"))?;
    if parsed.algorithm.as_str() != "argon2id" {
        return Err("AUTH_PASSWORD_HASH must be an Argon2id hash; make one with: mangarove --hash-password".into());
    }
    Ok(Some((user.to_string(), hash.to_string())))
}

/// Sets up the login: on when the password login, the identity provider or both are set up.
pub fn start(user: &str, hash: &str, public_url: &str, file: PathBuf, oidc: Option<crate::oidc::Oidc>) -> Result<bool, String> {
    let password = password(user, hash)?;
    if password.is_none() && oidc.is_none() {
        return Ok(false);
    }
    let sessions: Sessions = crate::store::read(&file, &crate::store::PLAIN);
    let auth = Auth {
        password,
        oidc,
        https: public_url.starts_with("https://"),
        file,
        sessions: Mutex::new(sessions),
        failures: Mutex::default(),
    };
    AUTH.set(auth).map_err(|_| "the login was set up twice".to_string())?;
    Ok(true)
}

/// An Argon2id hash of a password, for `AUTH_PASSWORD_HASH`.
pub fn hash_password(password: &str) -> Result<String, String> {
    let mut salt = [0u8; 16];
    SystemRandom::new().fill(&mut salt).map_err(|_| "no random numbers".to_string())?;
    let salt = argon2::password_hash::SaltString::encode_b64(&salt).map_err(|e| e.to_string())?;
    Argon2::default().hash_password(password.as_bytes(), &salt).map(|h| h.to_string()).map_err(|e| e.to_string())
}

/// Equal strings, in a time that does not tell how much of them matched.
fn same(a: &str, b: &str) -> bool {
    let (a, b) = (Sha256::digest(a.as_bytes()), Sha256::digest(b.as_bytes()));
    a.iter().zip(b.iter()).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

impl Auth {
    pub fn has_password(&self) -> bool {
        self.password.is_some()
    }

    pub fn oidc(&self) -> Option<&crate::oidc::Oidc> {
        self.oidc.as_ref()
    }

    /// The password is always checked, so a wrong name takes as long as a wrong password.
    pub fn verify(&self, user: &str, password: &str) -> bool {
        let Some((own_user, hash)) = &self.password else { return false };
        let password_ok = PasswordHash::new(hash).is_ok_and(|hash| Argon2::default().verify_password(password.as_bytes(), &hash).is_ok());
        let user_ok = same(user, own_user);
        password_ok && user_ok
    }

    /// Who is signed in with this browser.
    pub fn name_of(&self, headers: &HeaderMap) -> Option<String> {
        let at = now();
        let sessions = self.sessions.locked();
        let fallback = || self.password.as_ref().map(|(user, _)| user.clone()).unwrap_or_default();
        tokens(headers).iter().map(|t| digest(t)).find_map(|wanted| {
            let (known, _) = sessions.list.iter().find(|(known, began)| at - began < LIFETIME && same(known, &wanted))?;
            Some(sessions.names.get(known).cloned().unwrap_or_else(fallback))
        })
    }

    /// Seconds until the login takes tries again, after too many wrong ones.
    pub fn resting(&self, at: i64) -> Option<i64> {
        let mut failures = self.failures.locked();
        failures.retain(|t| at - t < TRY_WINDOW);
        (failures.len() >= MOST_TRIES).then(|| failures.iter().min().map_or(TRY_WINDOW, |first| first + TRY_WINDOW - at))
    }

    pub fn failed(&self, at: i64) {
        self.failures.locked().push(at);
    }

    /// A new session for someone: its token for the cookie.
    pub fn begin(&self, name: &str) -> Result<String, String> {
        let mut bytes = [0u8; 32];
        SystemRandom::new().fill(&mut bytes).map_err(|_| "no random numbers".to_string())?;
        let token = crate::privacy::hex(&bytes);
        let at = now();
        let mut sessions = self.sessions.locked();
        sessions.list.retain(|(_, began)| at - began < LIFETIME);
        let kept: std::collections::HashSet<String> = sessions.list.iter().map(|(d, _)| d.clone()).collect();
        sessions.names.retain(|d, _| kept.contains(d));
        sessions.list.push((digest(&token), at));
        sessions.names.insert(digest(&token), name.to_string());
        crate::store::write(&self.file, &*sessions)?;
        Ok(token)
    }

    pub fn is_session(&self, token: &str) -> bool {
        let (wanted, at) = (digest(token), now());
        self.sessions.locked().list.iter().any(|(known, began)| at - began < LIFETIME && same(known, &wanted))
    }

    pub fn end(&self, token: &str) {
        let wanted = digest(token);
        let mut sessions = self.sessions.locked();
        sessions.list.retain(|(known, _)| *known != wanted);
        sessions.names.remove(&wanted);
        if let Err(e) = crate::store::write(&self.file, &*sessions) {
            eprintln!("sessions: {e}");
        }
    }

    /// The cookie that ties a sign in at the identity provider to this browser (empty: ends it).
    pub fn flow_cookie(&self, state: &str, headers: &HeaderMap) -> String {
        let secure = if self.https || crate::app::is_https(headers) { "; Secure" } else { "" };
        let age = if state.is_empty() { 0 } else { 600 };
        format!("{FLOW_COOKIE}={state}; Path=/; Max-Age={age}; SameSite=Lax; HttpOnly{secure}")
    }

    /// The cookie of a new session, or the one that ends it (an empty token).
    pub fn cookie(&self, token: &str, headers: &HeaderMap) -> String {
        let secure = if self.https || crate::app::is_https(headers) { "; Secure" } else { "" };
        let age = if token.is_empty() { 0 } else { LIFETIME };
        format!("{COOKIE}={token}; Path=/; Max-Age={age}; SameSite=Lax; HttpOnly{secure}")
    }
}

/// The values of a cookie the browser sent: more than one when an old one of another path is left.
pub fn cookies_named(headers: &HeaderMap, wanted: &str) -> Vec<String> {
    let cookies = headers.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'));
    cookies.filter_map(|c| c.trim().split_once('=')).filter(|(name, _)| *name == wanted).map(|(_, value)| value.to_string()).collect()
}

/// The session tokens the browser sent.
pub fn tokens(headers: &HeaderMap) -> Vec<String> {
    cookies_named(headers, COOKIE)
}

pub fn is_signed_in(headers: &HeaderMap) -> bool {
    get().is_none_or(|auth| tokens(headers).iter().any(|t| auth.is_session(t)))
}

/// A request another site started: browsers say so, and send an Origin with forms.
pub fn is_from_elsewhere(headers: &HeaderMap) -> bool {
    let site = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok());
    !matches!(site, None | Some("same-origin") | Some("none"))
}

/// Every request but the open ones needs a session. A page opened in the browser goes to the login
/// page and comes back after; anything else, such as a script or the service worker keeping a
/// chapter, is refused, so a login page is never kept in place of what was asked for.
pub async fn guard(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    if get().is_none()
        || OPEN.contains(&path)
        || path.starts_with("/feed/")
        || path.starts_with("/static/accent-")
        || is_signed_in(request.headers())
    {
        return next.run(request).await;
    }
    let is_page = request.method() == axum::http::Method::GET
        && request.headers().get("sec-fetch-mode").and_then(|v| v.to_str().ok()).map_or_else(
            || request.headers().get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("text/html")),
            |mode| mode == "navigate",
        );
    if is_page {
        let wanted = request.uri().path_and_query().map_or("/", |p| p.as_str());
        let back: String = form_urlencoded::byte_serialize(wanted.as_bytes()).collect();
        return Redirect::to(&format!("/login?next={back}")).into_response();
    }
    // Marked, so the pages' scripts go to the login page (web/nav.js); shown as a page, it goes there itself.
    let wanted = request.uri().path_and_query().map_or("/", |p| p.as_str());
    let back: String = form_urlencoded::byte_serialize(wanted.as_bytes()).collect();
    let login = format!("/login?next={back}");
    let page = maud::html! {
        (maud::DOCTYPE)
        meta charset="utf-8";
        meta http-equiv="refresh" content={ "0;url=" (crate::base::get()) (login) };
        title { (tr!("common-login-title")) }
        p { a href=(login) { (tr!("common-login-needed")) } }
    };
    (
        StatusCode::UNAUTHORIZED,
        [(header::CACHE_CONTROL, "no-store"), (header::HeaderName::from_static("x-mangarove-login"), "required")],
        page,
    )
        .into_response()
}

/// Where to go after signing in: only a path on this site. Under a path (`BASE_PATH`) the form's
/// field comes back with it in front, which the way out adds again.
pub fn safe_next(next: &str) -> &str {
    let base = crate::base::get();
    let next = match next.strip_prefix(base) {
        Some(rest) if !base.is_empty() && (rest.is_empty() || rest.starts_with(['/', '?'])) => {
            if rest.is_empty() {
                "/"
            } else {
                rest
            }
        }
        _ => next,
    };
    if next.starts_with('/') && !next.starts_with("//") && !next.starts_with("/\\") && !next.starts_with("/login") {
        next
    } else {
        "/"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth(dir: &std::path::Path) -> Auth {
        Auth {
            password: Some(("reader".into(), hash_password("open sesame").expect("a hash"))),
            oidc: None,
            https: false,
            file: dir.join("sessions.json"),
            sessions: Mutex::default(),
            failures: Mutex::default(),
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mangarove-auth-{name}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn the_password_and_the_name_must_both_be_right() {
        let auth = auth(&folder("verify"));
        assert!(auth.password.as_ref().is_some_and(|(_, hash)| hash.starts_with("$argon2id$")));
        assert!(auth.verify("reader", "open sesame"));
        assert!(!auth.verify("reader", "open sesame "));
        assert!(!auth.verify("someone", "open sesame"));
        assert!(!auth.verify("", ""));
    }

    #[test]
    fn sessions_are_random_kept_as_digests_and_end() {
        let dir = folder("sessions");
        let auth = auth(&dir);
        let (one, two) = (auth.begin("reader").expect("a session"), auth.begin("someone@example").expect("a session"));
        assert_eq!(one.len(), 64);
        assert_ne!(one, two);
        assert!(auth.is_session(&one) && auth.is_session(&two) && !auth.is_session("nothing"));
        let saved = std::fs::read_to_string(dir.join("sessions.json")).expect("saved");
        assert!(!saved.contains(&one), "only digests are saved");
        let mut headers = HeaderMap::new();
        headers.insert(header::COOKIE, format!("{COOKIE}={two}").parse().expect("a header"));
        assert_eq!(auth.name_of(&headers).as_deref(), Some("someone@example"));
        auth.end(&one);
        assert!(!auth.is_session(&one) && auth.is_session(&two));
    }

    #[test]
    fn five_wrong_tries_rest_the_login_for_fifteen_minutes() {
        let auth = auth(&folder("rest"));
        for i in 0..4 {
            auth.failed(1000 + i);
        }
        assert_eq!(auth.resting(1010), None);
        auth.failed(1010);
        assert_eq!(auth.resting(1011), Some(TRY_WINDOW - 11));
        assert_eq!(auth.resting(1000 + TRY_WINDOW), None, "the oldest try is out of the window");
    }

    #[test]
    fn settings_are_checked() {
        let file = folder("settings").join("s.json");
        assert_eq!(start("", "", "", file.clone(), None), Ok(false));
        assert!(start("reader", "", "", file.clone(), None).is_err());
        assert!(start("", "$argon2id$x", "", file.clone(), None).is_err());
        assert!(start("reader", "plain password", "", file.clone(), None).is_err());
    }

    #[test]
    fn only_paths_of_this_site_are_returned_to() {
        assert_eq!(safe_next("/m/12?x=1"), "/m/12?x=1");
        for wrong in ["https://elsewhere.example/", "//elsewhere.example", "/\\elsewhere", "", "/login?next=/"] {
            assert_eq!(safe_next(wrong), "/");
        }
    }
}
