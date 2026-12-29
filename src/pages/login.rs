//! The login page, signing in through the identity provider (#2, src/oidc.rs) and signing out
//! (#1, src/auth.rs). The page stands alone: no scripts, nothing that needs a session, only the
//! styles and the font.
use crate::app::*;
use crate::auth;
use crate::ui::*;
use axum::{
    Router,
    extract::Query,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::{DOCTYPE, html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/login", get(page).post(sign_in))
        .route("/login/oidc", get(provider_begin))
        .route("/login/oidc/callback", get(provider_back))
        .route("/logout", post(sign_out))
}

#[derive(Deserialize, Default)]
pub struct Next {
    #[serde(default)]
    next: String,
    /// What went wrong at the identity provider (`crate::oidc::Problem::code`).
    #[serde(default)]
    problem: String,
    /// Just signed out: stay on the page rather than going straight back to the provider.
    #[serde(default)]
    out: String,
}

#[derive(Deserialize, Default)]
pub struct Back {
    #[serde(default)]
    code: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    error: String,
}

fn problem_text(problem: crate::oidc::Problem, provider: &str) -> String {
    use crate::oidc::Problem::*;
    match problem {
        Down => tr!("common-login-oidc-down", provider = provider),
        Refused => tr!("common-login-oidc-refused", provider = provider),
        Stale => tr!("common-login-oidc-stale"),
        Token => tr!("common-login-oidc-token", provider = provider),
        Group => tr!("common-login-oidc-group"),
    }
}

#[derive(Default)]
pub struct Login {
    user: String,
    password: String,
    next: String,
}

impl Login {
    /// The fields of the form, as the browser sends them.
    fn read(body: &[u8]) -> Self {
        let mut login = Login::default();
        for (name, value) in form_urlencoded::parse(body) {
            match name.as_ref() {
                "user" => login.user = value.into_owned(),
                "password" => login.password = value.into_owned(),
                "next" => login.next = value.into_owned(),
                _ => {}
            }
        }
        login
    }
}

fn login_page(headers: &HeaderMap, next: &str, problem: Option<String>, status: StatusCode) -> Response {
    let (password, provider) = auth::get().map_or((true, None), |auth| (auth.has_password(), auth.oidc().map(|o| o.name.clone())));
    let back: String = form_urlencoded::byte_serialize(auth::safe_next(next).as_bytes()).collect();
    // The theme and accent this device chose, from its cookies, as on every other page.
    let settings = crate::settings::Settings::from_cookies(headers.get(header::COOKIE).and_then(|c| c.to_str().ok()).unwrap_or(""));
    let page = html! {
        (DOCTYPE)
        html lang=(crate::i18n::current().code) data-theme=(settings.get("theme")) data-accent=(settings.get("accent")) data-pattern=(settings.get("pattern")) data-strength=(settings.get("strength")) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width,initial-scale=1";
                meta name="robots" content="noindex";
                title { (tr!("common-login-title")) " · Mangarove" }
                link rel="preload" href="/static/m-plus-2.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href={ "/static/app.css?v=" (*VERSION) };
                @if let Some(accent) = settings.accent() { link rel="stylesheet" href={ "/static/accent-" (accent) ".css?v=" (*VERSION) }; }
                link rel="icon" href={ "/static/icon.svg?v=" (*VERSION) };
            }
            body class="grid min-h-dvh place-items-center bg-canvas p-4 text-fg" {
                main class="w-full max-w-sm" {
                    div class="mb-6 flex items-center gap-3 text-2xl font-extrabold tracking-tight" {
                        img src={ "/static/icon.svg?v=" (*VERSION) } alt="" width="40" height="40" class="size-10";
                        "Mangarove"
                    }
                    div class="grid gap-4 rounded-lg bg-surface p-5" {
                        h1 class="text-lg font-bold" { (tr!("common-login-title")) }
                        @if let Some(problem) = &problem { p role="alert" class="text-sm text-highlight" { (problem) } }
                        @if let Some(provider) = &provider {
                            a class={ (if password { BUTTON } else { PRIMARY }) " border border-line" } href={ "/login/oidc?next=" (back) } {
                                (tr!("common-login-oidc", provider = provider))
                            }
                        }
                        @if password {
                            form method="post" action="/login" class="grid gap-4" {
                                input type="hidden" name="next" value=(auth::safe_next(next));
                                label class="grid gap-1 text-sm" {
                                    span { (tr!("common-login-user")) }
                                    input class=(FIELD) name="user" autocomplete="username" required autofocus[problem.is_none() && provider.is_none()];
                                }
                                label class="grid gap-1 text-sm" {
                                    span { (tr!("common-login-password")) }
                                    input class=(FIELD) type="password" name="password" autocomplete="current-password" required autofocus[problem.is_some()];
                                }
                                button class=(PRIMARY) { (tr!("common-login-button")) }
                            }
                        }
                    }
                }
            }
        }
    };
    (status, [(header::CACHE_CONTROL, "no-store")], page).into_response()
}

async fn page(headers: HeaderMap, Query(ask): Query<Next>) -> Response {
    match auth::get() {
        None => Redirect::to("/").into_response(),
        Some(_) if auth::is_signed_in(&headers) => Redirect::to(auth::safe_next(&ask.next)).into_response(),
        Some(auth) => {
            let problem =
                crate::oidc::Problem::from_code(&ask.problem).zip(auth.oidc()).map(|(problem, oidc)| problem_text(problem, &oidc.name));
            // Only the identity provider signs in here: straight there. After a problem, the page
            // says what it was, so this never goes round in circles.
            let problem = problem.or_else(|| (!ask.out.is_empty()).then(|| tr!("common-login-signed-out")));
            if problem.is_none() && auth.oidc().is_some() && !auth.has_password() {
                let back: String = form_urlencoded::byte_serialize(auth::safe_next(&ask.next).as_bytes()).collect();
                return Redirect::to(&format!("/login/oidc?next={back}")).into_response();
            }
            login_page(&headers, &ask.next, problem, StatusCode::OK)
        }
    }
}

/// Back to the login page, saying what went wrong at the identity provider.
fn provider_problem(headers: &HeaderMap, problem: crate::oidc::Problem, next: &str) -> Response {
    let flow = auth::get().map(|auth| auth.flow_cookie("", headers)).unwrap_or_default();
    let back: String = form_urlencoded::byte_serialize(auth::safe_next(next).as_bytes()).collect();
    let location = format!("/login?problem={}&next={back}", problem.code());
    (StatusCode::SEE_OTHER, [(header::SET_COOKIE, flow), (header::LOCATION, location)]).into_response()
}

/// Off to the identity provider, with a state this browser keeps in a cookie for the way back.
async fn provider_begin(headers: HeaderMap, Query(ask): Query<Next>) -> Response {
    let Some((auth, oidc)) = auth::get().and_then(|auth| auth.oidc().map(|oidc| (auth, oidc))) else {
        return Redirect::to("/login").into_response();
    };
    match oidc.begin(auth::safe_next(&ask.next)).await {
        Ok((address, state)) => {
            (StatusCode::SEE_OTHER, [(header::SET_COOKIE, auth.flow_cookie(&state, &headers)), (header::LOCATION, address)]).into_response()
        }
        Err(problem) => provider_problem(&headers, problem, &ask.next),
    }
}

/// Back from the identity provider: its answer must belong to a sign in this browser started.
async fn provider_back(headers: HeaderMap, Query(back): Query<Back>) -> Response {
    let Some((auth, oidc)) = auth::get().and_then(|auth| auth.oidc().map(|oidc| (auth, oidc))) else {
        return Redirect::to("/login").into_response();
    };
    use crate::oidc::Problem;
    if !back.error.is_empty() {
        eprintln!("oidc: the provider answered {}", back.error.chars().take(60).collect::<String>());
        return provider_problem(&headers, Problem::Refused, "/");
    }
    let ours = !back.state.is_empty() && auth::cookies_named(&headers, auth::FLOW_COOKIE).contains(&back.state);
    if !ours {
        eprintln!("oidc: an answer for a sign in this browser did not start");
        return provider_problem(&headers, Problem::Stale, "/");
    }
    match oidc.finish(&back.code, &back.state).await {
        Ok((name, next)) => match auth.begin(&name) {
            Ok(token) => {
                let cookies = [auth.cookie(&token, &headers), auth.flow_cookie("", &headers)];
                let mut response = (StatusCode::SEE_OTHER, [(header::LOCATION, auth::safe_next(&next).to_string())]).into_response();
                for cookie in cookies {
                    if let Ok(value) = cookie.parse() {
                        response.headers_mut().append(header::SET_COOKIE, value);
                    }
                }
                response
            }
            Err(cause) => {
                eprintln!("login: {cause}");
                login_page(&headers, &next, Some(tr!("common-login-failed")), StatusCode::INTERNAL_SERVER_ERROR)
            }
        },
        Err(problem) => provider_problem(&headers, problem, "/"),
    }
}

async fn sign_in(headers: HeaderMap, body: axum::body::Bytes) -> Response {
    let login = Login::read(&body);
    let Some(auth) = auth::get() else { return Redirect::to("/").into_response() };
    if auth::is_from_elsewhere(&headers) {
        return login_page(&headers, &login.next, Some(tr!("common-login-elsewhere")), StatusCode::FORBIDDEN);
    }
    let at = jiff::Timestamp::now().as_second();
    // Counted as wrong until it proves right, so tries sent side by side all count.
    let attempt = match auth.begin_try(at, &auth::client_of(&headers)) {
        Ok(attempt) => attempt,
        Err(seconds) => {
            let minutes = (seconds + 59) / 60;
            return login_page(&headers, &login.next, Some(tr!("common-login-resting", minutes = minutes)), StatusCode::TOO_MANY_REQUESTS);
        }
    };
    // The hash takes a while on purpose: off the threads that answer other requests, two at a time.
    let Some(right) = auth.check(login.user.clone(), login.password.clone()).await else {
        auth.succeeded(&attempt); // not checked, so not wrong
        return login_page(&headers, &login.next, Some(tr!("common-login-resting", minutes = 1)), StatusCode::TOO_MANY_REQUESTS);
    };
    if !right {
        eprintln!("login: wrong name or password");
        return login_page(&headers, &login.next, Some(tr!("common-login-wrong")), StatusCode::UNAUTHORIZED);
    }
    auth.succeeded(&attempt);
    match auth.begin(&login.user) {
        Ok(token) => {
            let back = auth::safe_next(&login.next).to_string();
            (StatusCode::SEE_OTHER, [(header::SET_COOKIE, auth.cookie(&token, &headers)), (header::LOCATION, back)]).into_response()
        }
        Err(cause) => {
            eprintln!("login: {cause}");
            login_page(&headers, &login.next, Some(tr!("common-login-failed")), StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn sign_out(headers: HeaderMap) -> Response {
    let Some(auth) = auth::get() else { return Redirect::to("/").into_response() };
    if auth::is_from_elsewhere(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    for token in auth::tokens(&headers) {
        auth.end(&token);
    }
    (StatusCode::SEE_OTHER, [(header::SET_COOKIE, auth.cookie("", &headers)), (header::LOCATION, "/login?out=1".to_string())])
        .into_response()
}
