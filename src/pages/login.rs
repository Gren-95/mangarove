//! The login page and signing out (#1, src/auth.rs). The page stands alone: no scripts, nothing that
//! needs a session, only the styles and the font.
use crate::app::*;
use crate::auth;
use crate::ui::*;
use axum::{
    extract::Query,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Router,
};
use maud::{html, DOCTYPE};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new().route("/login", get(page).post(sign_in)).route("/logout", post(sign_out))
}

#[derive(Deserialize, Default)]
pub struct Next {
    #[serde(default)]
    next: String,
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
    // The theme and accent this device chose, from its cookies, as on every other page.
    let settings = crate::settings::Settings::from_cookies(headers.get(header::COOKIE).and_then(|c| c.to_str().ok()).unwrap_or(""));
    let page = html! {
        (DOCTYPE)
        html lang=(crate::i18n::current().code) data-theme=(settings.get("theme")) data-accent=(settings.get("accent")) {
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
                    form method="post" action="/login" class="grid gap-4 rounded-lg bg-surface p-5" {
                        h1 class="text-lg font-bold" { (tr!("common-login-title")) }
                        @if let Some(problem) = &problem { p role="alert" class="text-sm text-highlight" { (problem) } }
                        input type="hidden" name="next" value=(auth::safe_next(next));
                        label class="grid gap-1 text-sm" {
                            span { (tr!("common-login-user")) }
                            input class=(FIELD) name="user" autocomplete="username" required autofocus[problem.is_none()];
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
    };
    (status, [(header::CACHE_CONTROL, "no-store")], page).into_response()
}

async fn page(headers: HeaderMap, Query(ask): Query<Next>) -> Response {
    match auth::get() {
        None => Redirect::to("/").into_response(),
        Some(_) if auth::is_signed_in(&headers) => Redirect::to(auth::safe_next(&ask.next)).into_response(),
        Some(_) => login_page(&headers, &ask.next, None, StatusCode::OK),
    }
}

async fn sign_in(headers: HeaderMap, body: axum::body::Bytes) -> Response {
    let login = Login::read(&body);
    let Some(auth) = auth::get() else { return Redirect::to("/").into_response() };
    if auth::is_from_elsewhere(&headers) {
        return login_page(&headers, &login.next, Some(tr!("common-login-elsewhere")), StatusCode::FORBIDDEN);
    }
    let at = jiff::Timestamp::now().as_second();
    if let Some(seconds) = auth.resting(at) {
        let minutes = (seconds + 59) / 60;
        return login_page(&headers, &login.next, Some(tr!("common-login-resting", minutes = minutes)), StatusCode::TOO_MANY_REQUESTS);
    }
    // The hash takes a while on purpose: off the threads that answer other requests.
    let (user, password) = (login.user.clone(), login.password.clone());
    let right = tokio::task::spawn_blocking(move || auth.verify(&user, &password)).await.unwrap_or(false);
    if !right {
        auth.failed(at);
        eprintln!("login: wrong name or password");
        return login_page(&headers, &login.next, Some(tr!("common-login-wrong")), StatusCode::UNAUTHORIZED);
    }
    match auth.begin() {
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
    (StatusCode::SEE_OTHER, [(header::SET_COOKIE, auth.cookie("", &headers)), (header::LOCATION, "/login".to_string())]).into_response()
}
