//! Running under a path, such as example.com/manga (`BASE_PATH`). The pages are written as if at
//! the root; a request has the path taken off before it is routed, and on the way out the site's
//! own addresses get it put in front: in HTML attributes, redirects and cookies. The scripts read
//! it from `<html data-base>` (web/nav.js). Proxies that keep the path and ones that remove it
//! both work, since a request without it is served as it is. Unset, none of this runs.
use axum::{
    body::Body,
    extract::Request,
    http::{header, HeaderValue},
    middleware::Next,
    response::Response,
};
use std::sync::OnceLock;

static BASE: OnceLock<String> = OnceLock::new();
/// The largest page rewritten; bigger ones go out as they are (none is near it).
const LARGEST: usize = 64 << 20;

/// "/manga" from "manga", "/manga/" or "/manga"; "" for nothing or "/". None if it has
/// characters that do not belong in a path.
pub fn normalize(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Some(String::new());
    }
    let fits = trimmed.split('/').all(|part| {
        !part.is_empty() && part != "." && part != ".." && part.chars().all(|c| c.is_ascii_alphanumeric() || "-._~".contains(c))
    });
    fits.then(|| format!("/{trimmed}"))
}

pub fn set(base: String) {
    let _ = BASE.set(base);
}

/// The path Mangarove runs under, "" at the root.
pub fn get() -> &'static str {
    BASE.get().map_or("", String::as_str)
}

/// The rest of a path under `base`: "/manga/r/1" gives "/r/1", "/manga" gives "/".
fn strip<'a>(path: &'a str, base: &str) -> Option<&'a str> {
    match path.strip_prefix(base)? {
        "" => Some("/"),
        rest if rest.starts_with('/') => Some(rest),
        _ => None, // "/mangarove" is not under "/manga"
    }
}

/// Puts `base` in front of every attribute value that is an address on this site (`="/…"`, not
/// `="//…"`), and names it on `<html>` for the scripts. Text is escaped by the templates, so a
/// quote in what a title or a source says never looks like an attribute here.
pub fn rewrite_html(page: &str, base: &str) -> String {
    let mut out = String::with_capacity(page.len() + page.len() / 50);
    let mut rest = page;
    while let Some(at) = rest.find("=\"/") {
        out.push_str(&rest[..at + 2]);
        rest = &rest[at + 2..];
        if !rest.starts_with("//") {
            out.push_str(base);
        }
    }
    out.push_str(rest);
    out.replacen("<html ", &format!("<html data-base=\"{base}\" "), 1)
}

/// A redirect to a path on this site, under `base`.
fn rewrite_location(location: &str, base: &str) -> Option<String> {
    (location.starts_with('/') && !location.starts_with("//")).then(|| format!("{base}{location}"))
}

/// A cookie for the whole site, for this path only.
fn rewrite_cookie(cookie: &str, base: &str) -> String {
    cookie
        .split("; ")
        .map(|part| if part.eq_ignore_ascii_case("path=/") { format!("Path={base}") } else { part.to_string() })
        .collect::<Vec<_>>()
        .join("; ")
}

pub async fn serve(mut request: Request, next: Next) -> Response {
    let base = get();
    if let Some(rest) = strip(request.uri().path(), base) {
        let target = match request.uri().query() {
            Some(query) => format!("{rest}?{query}"),
            None => rest.to_string(),
        };
        if let Ok(uri) = target.parse() {
            *request.uri_mut() = uri;
        }
    }
    let response = next.run(request).await;
    let (mut parts, body) = response.into_parts();
    if let Some(location) = parts.headers.get(header::LOCATION).and_then(|v| v.to_str().ok()).and_then(|v| rewrite_location(v, base)) {
        if let Ok(value) = HeaderValue::from_str(&location) {
            parts.headers.insert(header::LOCATION, value);
        }
    }
    let cookies: Vec<HeaderValue> = parts
        .headers
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|v| HeaderValue::from_str(&rewrite_cookie(v, base)).ok())
        .collect();
    if !cookies.is_empty() {
        parts.headers.remove(header::SET_COOKIE);
        for cookie in cookies {
            parts.headers.append(header::SET_COOKIE, cookie);
        }
    }
    let is_html = parts.headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("text/html"));
    if !is_html {
        return Response::from_parts(parts, body);
    }
    match axum::body::to_bytes(body, LARGEST).await {
        Ok(bytes) => {
            let page = rewrite_html(&String::from_utf8_lossy(&bytes), base);
            parts.headers.remove(header::CONTENT_LENGTH);
            Response::from_parts(parts, Body::from(page))
        }
        Err(_) => Response::from_parts(parts, Body::empty()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_base_is_one_clean_path() {
        assert_eq!(normalize("").as_deref(), Some(""));
        assert_eq!(normalize("/").as_deref(), Some(""));
        assert_eq!(normalize("manga").as_deref(), Some("/manga"));
        assert_eq!(normalize("/apps/manga/").as_deref(), Some("/apps/manga"));
        assert_eq!(normalize("/a b"), None);
        assert_eq!(normalize("/a/../b"), None);
        assert_eq!(normalize("/a\"b"), None);
    }

    #[test]
    fn only_paths_under_the_base_lose_it() {
        assert_eq!(strip("/manga/r/1", "/manga"), Some("/r/1"));
        assert_eq!(strip("/manga", "/manga"), Some("/"));
        assert_eq!(strip("/mangarove", "/manga"), None);
        assert_eq!(strip("/r/1", "/manga"), None);
    }

    #[test]
    fn the_sites_own_addresses_get_the_base() {
        let page = r#"<html lang="en"><a href="/r/1">x</a><img src="//cdn.example/a.png"><a href="https://example.org/">y</a><option value="/?sort=a">"#;
        assert_eq!(
            rewrite_html(page, "/manga"),
            r#"<html data-base="/manga" lang="en"><a href="/manga/r/1">x</a><img src="//cdn.example/a.png"><a href="https://example.org/">y</a><option value="/manga/?sort=a">"#
        );
        assert_eq!(rewrite_location("/settings#automation", "/manga").as_deref(), Some("/manga/settings#automation"));
        assert_eq!(rewrite_location("https://example.org/", "/manga"), None);
        assert_eq!(rewrite_cookie("a=1; Path=/; Max-Age=0", "/manga"), "a=1; Path=/manga; Max-Age=0");
    }
}
