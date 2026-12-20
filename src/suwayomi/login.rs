//! Signing in to a Suwayomi that asks for a login, in each of its modes. The password never
//! leaves this file: not in errors, not in the log.
use reqwest::{RequestBuilder, Response, StatusCode};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// Errors where Suwayomi refused the user name or password start with this.
pub const REFUSED: &str = "Suwayomi refused the login: "; // not text
/// After a failed sign in, wait this long before trying again, so a wrong password does not
/// turn into a storm of attempts.
const PAUSE_AFTER_FAILURE: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// HTTP basic authentication on every request.
    Basic,
    /// A login form that sets a session cookie.
    Simple,
    /// The `login` mutation, then a bearer token that is renewed with a refresh token.
    Ui,
}

impl Mode {
    /// Suwayomi's own names (`BASIC_AUTH`, `SIMPLE_LOGIN`, `UI_LOGIN`) or short ones.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "basic" | "basic_auth" => Some(Self::Basic),
            "simple" | "simple_login" => Some(Self::Simple),
            "ui" | "ui_login" | "user" => Some(Self::Ui),
            _ => None,
        }
    }
}

pub struct Login {
    pub mode: Mode,
    user: String,
    password: String,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// `JSESSIONID=…` for the simple login.
    cookie: Option<String>,
    access: Option<String>,
    refresh: Option<String>,
    /// When signing in last failed, and why.
    failed: Option<(Instant, String)>,
}

/// What a request carries to be let in.
#[derive(Clone, Default)]
pub struct Pass {
    cookie: Option<String>,
    access: Option<String>,
}

impl Login {
    pub fn new(mode: Mode, user: String, password: String) -> Self {
        Self { mode, user, password, state: Mutex::default() }
    }

    /// The current pass, signing in first when there is none.
    pub async fn pass(&self, http: &reqwest::Client, base: &str) -> Result<Pass, String> {
        let mut state = self.state.lock().await;
        if self.mode != Mode::Basic && state.cookie.is_none() && state.access.is_none() {
            self.sign_in(&mut state, http, base).await?;
        }
        Ok(Pass { cookie: state.cookie.clone(), access: state.access.clone() })
    }

    /// The pass was refused: renew it once. `used` is the pass that was refused, so requests that
    /// were refused at the same time renew it only once.
    pub async fn renew(&self, http: &reqwest::Client, base: &str, used: &Pass) -> Result<Pass, String> {
        let mut state = self.state.lock().await;
        let is_same = state.cookie == used.cookie && state.access == used.access;
        if is_same {
            match self.mode {
                Mode::Basic => return Err(format!("{REFUSED}check SUWAYOMI_USER and SUWAYOMI_PASSWORD")),
                Mode::Ui if state.refresh.is_some() && self.refresh(&mut state, http, base).await.is_ok() => {}
                _ => {
                    state.cookie = None;
                    state.access = None;
                    self.sign_in(&mut state, http, base).await?;
                }
            }
        }
        Ok(Pass { cookie: state.cookie.clone(), access: state.access.clone() })
    }

    pub fn apply(&self, request: RequestBuilder, pass: &Pass) -> RequestBuilder {
        match self.mode {
            Mode::Basic => request.basic_auth(&self.user, Some(&self.password)),
            Mode::Simple => match &pass.cookie {
                Some(cookie) => request.header(reqwest::header::COOKIE, cookie),
                None => request,
            },
            Mode::Ui => match &pass.access {
                Some(token) => request.bearer_auth(token),
                None => request,
            },
        }
    }

    async fn sign_in(&self, state: &mut State, http: &reqwest::Client, base: &str) -> Result<(), String> {
        if let Some((at, why)) = &state.failed {
            if at.elapsed() < PAUSE_AFTER_FAILURE {
                return Err(why.clone());
            }
        }
        let result = match self.mode {
            Mode::Basic => Ok(()),
            Mode::Simple => self.simple(state, http, base).await,
            Mode::Ui => self.ui(state, http, base).await,
        };
        match &result {
            Ok(()) => state.failed = None,
            Err(why) => {
                eprintln!("signing in to Suwayomi: {why}");
                state.failed = Some((Instant::now(), why.clone()));
            }
        }
        result
    }

    /// The login form: its page gives a session and a token against forged forms.
    async fn simple(&self, state: &mut State, http: &reqwest::Client, base: &str) -> Result<(), String> {
        let unreachable = |e: reqwest::Error| format!("{}{}", crate::failure::UNREACHABLE, e.without_url());
        let page = http.get(format!("{base}/login.html")).send().await.map_err(unreachable)?;
        let cookie = session_cookie(&page).ok_or("Suwayomi's login page gave no session")?;
        let html = page.text().await.map_err(unreachable)?;
        let token = csrf_token(&html).unwrap_or_default();
        let form = form_urlencoded::Serializer::new(String::new())
            .extend_pairs([("user", &self.user), ("pass", &self.password), ("csrf-token", &token)])
            .finish();
        let reply = http
            .post(format!("{base}/login.html"))
            .header(reqwest::header::COOKIE, &cookie)
            .header(reqwest::header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(form)
            .send()
            .await
            .map_err(unreachable)?;
        // A new session may come with the answer; the page it ends on tells whether it worked.
        let cookie = session_cookie(&reply).unwrap_or(cookie);
        if reply.url().path().ends_with("login.html")
            || reply.status() == StatusCode::UNAUTHORIZED
            || reply.status() == StatusCode::FORBIDDEN
        {
            return Err(format!("{REFUSED}check SUWAYOMI_USER and SUWAYOMI_PASSWORD"));
        }
        state.cookie = Some(cookie);
        Ok(())
    }

    async fn ui(&self, state: &mut State, http: &reqwest::Client, base: &str) -> Result<(), String> {
        let query = "mutation($u:String!,$p:String!){login(input:{username:$u,password:$p}){accessToken refreshToken}}";
        let data = graphql(http, base, query, json!({ "u": self.user, "p": self.password })).await?;
        let tokens = &data["login"];
        match (tokens["accessToken"].as_str(), tokens["refreshToken"].as_str()) {
            (Some(access), refresh) => {
                state.access = Some(access.to_string());
                state.refresh = refresh.map(str::to_string);
                Ok(())
            }
            _ => Err(format!("{REFUSED}check SUWAYOMI_USER and SUWAYOMI_PASSWORD")),
        }
    }

    async fn refresh(&self, state: &mut State, http: &reqwest::Client, base: &str) -> Result<(), String> {
        let query = "mutation($r:String!){refreshToken(input:{refreshToken:$r}){accessToken}}";
        let data = graphql(http, base, query, json!({ "r": state.refresh })).await?;
        let access = data["refreshToken"]["accessToken"].as_str().ok_or("no new token")?;
        state.access = Some(access.to_string());
        Ok(())
    }
}

/// A sign in request: refused logins come back as errors, never with the password.
async fn graphql(http: &reqwest::Client, base: &str, query: &str, variables: Value) -> Result<Value, String> {
    let reply: Value = http
        .post(format!("{base}/api/graphql"))
        .json(&json!({ "query": query, "variables": variables }))
        .send()
        .await
        .map_err(|e| format!("{}{}", crate::failure::UNREACHABLE, e.without_url()))?
        .json()
        .await
        .map_err(|_| format!("{REFUSED}Suwayomi did not answer the login as expected"))?;
    if reply["errors"][0]["message"].is_string() {
        return Err(format!("{REFUSED}check SUWAYOMI_USER and SUWAYOMI_PASSWORD"));
    }
    Ok(reply["data"].clone())
}

/// Whether an answer means the pass was not accepted.
pub fn is_refused(reply: &Response, mode: Mode) -> bool {
    reply.status() == StatusCode::UNAUTHORIZED
        || reply.status() == StatusCode::FORBIDDEN
        || (mode == Mode::Simple && reply.url().path().ends_with("login.html"))
}

/// Whether a GraphQL error means the token was not accepted.
pub fn is_refused_message(message: &str) -> bool {
    let lower = message.to_lowercase();
    lower.contains("unauthorized") || lower.contains("unauthenticated") || lower.contains("not logged in")
}

fn session_cookie(reply: &Response) -> Option<String> {
    reply
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|v| v.starts_with("JSESSIONID="))
        .and_then(|v| v.split(';').next())
        .map(str::to_string)
}

fn csrf_token(html: &str) -> Option<String> {
    let at = html.find("name=\"csrf-token\"")?;
    let rest = &html[at..];
    let value = rest.split("value=\"").nth(1)?.split('"').next()?;
    Some(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locked::Locked;
    use crate::suwayomi::Suwayomi;
    use axum::{
        extract::State,
        http::{header, HeaderMap, StatusCode as Status},
        response::{IntoResponse, Redirect, Response as Answer},
        routing::{get, post},
        Router,
    };
    use std::sync::{Arc, Mutex as Plain};

    /// A stand-in for a Suwayomi that asks for a login, in one mode.
    #[derive(Default)]
    struct Server {
        mode: Option<Mode>,
        sessions: Vec<String>,
        tokens: Vec<String>,
        refresh: Vec<String>,
        sign_ins: usize,
        made: usize,
    }
    type Shared = State<Arc<Plain<Server>>>;

    const BASIC: &str = "Basic cmVhZGVyOnJpZ2h0"; // reader:right
    const DENIED: &str = r#"{"errors":[{"message":"Unauthorized"}]}"#;

    fn json(body: String) -> Answer {
        ([(header::CONTENT_TYPE, "application/json")], body).into_response()
    }

    /// Whether the request is let in, or what to answer instead.
    fn allowed(server: &Server, headers: &HeaderMap) -> Result<(), Answer> {
        let header = |name| headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        match server.mode {
            Some(Mode::Basic) if header(header::AUTHORIZATION) != BASIC => Err(Status::UNAUTHORIZED.into_response()),
            Some(Mode::Simple) if !server.sessions.iter().any(|s| header(header::COOKIE).contains(s.as_str())) => {
                Err(Redirect::to("/login.html").into_response())
            }
            Some(Mode::Ui) if !server.tokens.iter().any(|t| header(header::AUTHORIZATION) == format!("Bearer {t}")) => {
                Err(json(DENIED.into()))
            }
            _ => Ok(()),
        }
    }

    async fn graphql(State(server): Shared, headers: HeaderMap, body: String) -> Answer {
        let mut server = server.locked();
        if body.contains("login(") {
            server.sign_ins += 1;
            if !body.contains("\"p\":\"right\"") {
                return json(DENIED.into());
            }
            server.made += 1;
            let (access, refresh) = (format!("a{}", server.made), format!("r{}", server.made));
            server.tokens.push(access.clone());
            server.refresh.push(refresh.clone());
            return json(format!(r#"{{"data":{{"login":{{"accessToken":"{access}","refreshToken":"{refresh}"}}}}}}"#));
        }
        if body.contains("refreshToken(") {
            let known = server.refresh.iter().any(|r| body.contains(r.as_str()));
            if !known {
                return json(DENIED.into());
            }
            server.made += 1;
            let access = format!("a{}", server.made);
            server.tokens.push(access.clone());
            return json(format!(r#"{{"data":{{"refreshToken":{{"accessToken":"{access}"}}}}}}"#));
        }
        match allowed(&server, &headers) {
            Ok(()) => json(r#"{"data":{"ok":true}}"#.into()),
            Err(answer) => answer,
        }
    }

    async fn thumbnail(State(server): Shared, headers: HeaderMap) -> Answer {
        match allowed(&server.locked(), &headers) {
            Ok(()) => ([(header::CONTENT_TYPE, "image/png")], "png").into_response(),
            Err(answer) => answer,
        }
    }

    async fn login_page(State(server): Shared) -> Answer {
        let mut server = server.locked();
        server.made += 1;
        let cookie = format!("JSESSIONID=s{}", server.made);
        (
            [(header::SET_COOKIE, format!("{cookie}; Path=/; HttpOnly"))],
            r#"<form method="POST"><input type="hidden" name="csrf-token" value="tok"/></form>"#,
        )
            .into_response()
    }

    async fn login_form(State(server): Shared, headers: HeaderMap, body: String) -> Answer {
        let mut server = server.locked();
        server.sign_ins += 1;
        let cookie = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        if body.contains("user=reader")
            && body.contains("pass=right")
            && body.contains("csrf-token=tok")
            && cookie.starts_with("JSESSIONID=")
        {
            server.sessions.push(cookie);
            return Redirect::to("/").into_response();
        }
        Redirect::to("/login.html").into_response()
    }

    async fn start(mode: Mode, password: &str) -> (Suwayomi, Arc<Plain<Server>>) {
        let server = Arc::new(Plain::new(Server { mode: Some(mode), ..Server::default() }));
        let app = Router::new()
            .route("/api/graphql", post(graphql))
            .route("/api/v1/manga/1/thumbnail", get(thumbnail))
            .route("/login.html", get(login_page).post(login_form))
            .route("/", get(|| async { "home" }))
            .with_state(server.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (Suwayomi::new(base, Some(Login::new(mode, "reader".into(), password.into()))), server)
    }

    #[tokio::test]
    async fn every_mode_signs_in_for_the_api_and_for_pictures() {
        for mode in [Mode::Basic, Mode::Simple, Mode::Ui] {
            let (api, _) = start(mode, "right").await;
            assert_eq!(api.gql("{ok}", json!({})).await, Ok(json!({ "ok": true })), "{mode:?}");
            let (mime, bytes) = api.bytes("/api/v1/manga/1/thumbnail").await.unwrap_or_else(|e| panic!("{mode:?}: {e}"));
            assert_eq!((mime.as_str(), &bytes[..]), ("image/png", &b"png"[..]), "{mode:?}");
        }
    }

    #[tokio::test]
    async fn a_wrong_password_says_so_and_is_not_tried_again_and_again() {
        for mode in [Mode::Basic, Mode::Simple, Mode::Ui] {
            let (api, server) = start(mode, "wrong").await;
            let first = api.gql("{ok}", json!({})).await.unwrap_err();
            assert!(first.starts_with(REFUSED) && !first.contains("wrong"), "{mode:?}: {first}");
            assert_eq!(crate::failure::Why::of(&first), crate::failure::Why::SuwayomiLogin);
            let _ = api.gql("{ok}", json!({})).await;
            let _ = api.bytes("/api/v1/manga/1/thumbnail").await;
            assert!(server.locked().sign_ins <= 1, "{mode:?}: signed in {} times", server.locked().sign_ins);
        }
    }

    #[tokio::test]
    async fn an_expired_session_is_renewed_once_by_itself() {
        for mode in [Mode::Simple, Mode::Ui] {
            let (api, server) = start(mode, "right").await;
            api.gql("{ok}", json!({})).await.unwrap();
            {
                let mut server = server.locked();
                server.sessions.clear();
                server.tokens.clear();
            }
            assert_eq!(api.gql("{ok}", json!({})).await, Ok(json!({ "ok": true })), "{mode:?}");
            api.bytes("/api/v1/manga/1/thumbnail").await.unwrap();
            let server = server.locked();
            // The simple login signs in anew; the user login renews its token with the refresh token.
            assert_eq!(server.sign_ins, if mode == Mode::Simple { 2 } else { 1 }, "{mode:?}");
        }
    }

    #[test]
    fn reads_modes_and_the_form_token() {
        assert_eq!(Mode::parse("UI_LOGIN"), Some(Mode::Ui));
        assert_eq!(Mode::parse(" basic "), Some(Mode::Basic));
        assert_eq!(Mode::parse("SIMPLE_LOGIN"), Some(Mode::Simple));
        assert_eq!(Mode::parse("none"), None);
        let html = r#"<input type="hidden" name="csrf-token" value="0e99dfb8-dd22"/>"#;
        assert_eq!(csrf_token(html).as_deref(), Some("0e99dfb8-dd22"));
        assert!(is_refused_message("Unauthorized"));
    }
}
