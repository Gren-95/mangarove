//! Requests that took long, in the log: which page waited, and for how long. Most slowness comes
//! from sources and other sites, and this says where it is felt. Pictures and parts that wait on a
//! source are expected to be slow, so only pages and the app's own calls are counted.
use axum::{extract::Request, middleware::Next, response::Response};
use std::time::{Duration, Instant};

/// Longer than this is written down.
const SLOW: Duration = Duration::from_secs(2);

/// Paths that wait on a source or another site by their nature: page images, covers, icons,
/// a source's results, the reader's next chapter, AniList and MangaUpdates parts, feeds polled.
fn is_expected_slow(path: &str) -> bool {
    ["/img/", "/cover/", "/source-icon/", "/extension-icon/", "/tracker-icon/", "/browse/", "/part/", "/feed/", "/healthz"]
        .iter()
        .any(|prefix| path.starts_with(prefix))
        || path.ends_with("/anilist")
        || path.ends_with("/mangaupdates")
        || path.ends_with("/part")
}

pub async fn note(request: Request, next: Next) -> Response {
    let (method, path) = (request.method().clone(), request.uri().path().to_string());
    let started = Instant::now();
    let response = next.run(request).await;
    let took = started.elapsed();
    if took > SLOW && !is_expected_slow(&path) {
        // The path only: the query can hold a search, and feed paths hold their key.
        eprintln!("slow: {method} {path} took {:.1} s ({})", took.as_secs_f64(), response.status().as_u16());
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_and_source_parts_are_not_counted() {
        assert!(is_expected_slow("/img/12/3"));
        assert!(is_expected_slow("/browse/1001/part"));
        assert!(is_expected_slow("/m/12/anilist"));
        assert!(!is_expected_slow("/m/12"));
        assert!(!is_expected_slow("/r/120001"));
        assert!(!is_expected_slow("/"));
    }
}
