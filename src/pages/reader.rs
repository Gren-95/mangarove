//! The reader: chapters, page images, progress, and why a chapter does not open.
use crate::app::*;
use crate::groups::{self, Groups};
use crate::library::View;
use crate::settings::Settings;
use crate::suwayomi::*;
use crate::ui::*;
use crate::{extensions, failure, quality, suwayomi};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use maud::{Html, html};
use serde::Deserialize;
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/r/{id}", get(reader))
        .route("/part/{id}", get(reader_part))
        .route("/img/{manga}/{order}/{page}", get(image))
        .route("/api/progress", post(progress))
        .route("/api/stale", get(stale))
}

pub async fn part(app: &Arc<App>, id: i64) -> Result<(suwayomi::Manga, maud::Html), Failure> {
    let manga = app.api.manga(app.api.manga_id_of(id).await?).await?;
    let index = manga.chapters.nodes.iter().position(|c| c.id == id).ok_or("No such chapter".to_string())?;
    let list = &manga.chapters.nodes;
    let count = app.pages.count(id).await?;
    let sizes = app.pages.sizes(id, count);
    let shape = sizes.iter().any(Option::is_none).then(|| app.pages.shape(&list.iter().map(|c| c.id).collect())).flatten();
    let groups = Groups::for_title(&manga);
    app.pages.warm_from(manga.id, list, index, &groups);
    app.places.note(list.iter().map(|c| (c.id, manga.id, c.chapter_number)));
    let (previous, next) = (groups.previous(list, index), groups.next(list, index));
    let copies: Vec<(i64, &str)> =
        groups.copies(list, index).into_iter().filter(|i| *i != index).map(|i| (list[i].id, groups::group(&list[i]))).collect();
    let gap = next.and_then(|n| groups::between(list[index].chapter_number, list[n].chapter_number)).map(|(first, last)| groups::Gap {
        after: index,
        first,
        last,
    });
    let html = part_html(
        &manga,
        &list[index],
        &sizes,
        previous.map(|i| list[i].id),
        next.map(|i| list[i].id),
        &Around { copies: &copies, gap, shape },
    );
    Ok((manga, html))
}

pub async fn reader(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Response {
    match part(&app, id).await {
        Ok((manga, _)) if app.privacy(&settings).await.hides(manga.id) => match app.hidden(&settings, manga.id).await {
            Some(page) => page,
            None => StatusCode::NOT_FOUND.into_response(),
        },
        Ok((manga, html)) => {
            let categories = app.category_list().await.unwrap_or_default();
            let finished = crate::pages::finished::offer(&manga, &categories, &app.privacy(&settings).await);
            reader_page(&manga, id, html, finished.as_deref(), &app.frame(settings.for_title(manga.id)).await).into_response()
        }
        Err(Failure(cause)) => {
            // An old link to a chapter the source renumbered: the same number in the list now.
            if let Some(current) = same_number_now(&app, id).await {
                return Redirect::to(&format!("/r/{current}")).into_response();
            }
            let explained = explain(&app, id, cause).await;
            // The explanation names the title: not one that is out of sight.
            if let Some(manga) = &explained.manga
                && let Some(page) = app.hidden(&settings, manga.id).await
            {
                return page;
            }
            (StatusCode::BAD_GATEWAY, [("x-mangarove-error", "1")], chapter_failure(&explained)).into_response()
        }
    }
}

/// The next chapter, for the reader. When it does not open, a short explanation in its place.
pub async fn reader_part(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Response {
    match part(&app, id).await {
        Ok((manga, _)) if app.privacy(&settings).await.hides(manga.id) => StatusCode::NOT_FOUND.into_response(),
        Ok((_, html)) => html.into_response(),
        Err(Failure(cause)) => {
            let explained = explain(&app, id, cause).await;
            if let Some(manga) = &explained.manga
                && app.hides_picture(&settings, manga.id).await
            {
                return StatusCode::NOT_FOUND.into_response();
            }
            (StatusCode::BAD_GATEWAY, [("x-mangarove-error", "1")], part_failure(&explained)).into_response()
        }
    }
}

/// When a chapter left its title's list (the source renumbered it and the list was refreshed),
/// the chapter that has its number now.
async fn same_number_now(app: &App, chapter: i64) -> Option<i64> {
    // Suwayomi knows the chapter while it is kept; after that, what Mangarove remembers of it.
    let (manga, number) = match app.api.chapter_place(chapter).await {
        Ok(place) => place,
        Err(_) => app.places.of(chapter)?,
    };
    if number < 0.0 {
        return None;
    }
    let list = app.api.manga(manga).await.ok()?.chapters.nodes;
    if list.iter().any(|c| c.id == chapter) {
        return None;
    }
    list.iter().find(|c| c.chapter_number == number).map(|c| c.id)
}

/// What is known about a chapter that did not open.
pub struct Explained {
    pub why: failure::Why,
    pub cause: String,
    pub manga: Option<suwayomi::Manga>,
    /// The chapter after the one that failed.
    pub next: Option<i64>,
    /// Its number, to find it again after the chapter list was refreshed.
    pub number: Option<f64>,
    /// The extension of its source, when it has an update that may fix this.
    pub update: Option<extensions::Extension>,
}

pub async fn explain(app: &App, chapter: i64, cause: String) -> Explained {
    eprintln!("chapter {chapter}: {cause}");
    let why = failure::Why::of(&cause);
    let manga = match why {
        failure::Why::SuwayomiDown | failure::Why::SuwayomiLogin => None,
        _ => match app.api.manga_id_of(chapter).await {
            Ok(id) => app.api.manga(id).await.ok(),
            Err(_) => None,
        },
    };
    let number =
        manga.as_ref().and_then(|m| m.chapters.nodes.iter().find(|c| c.id == chapter)).map(|c| c.chapter_number).filter(|n| *n >= 0.0);
    let next = manga.as_ref().and_then(|manga| {
        let list = &manga.chapters.nodes;
        let index = list.iter().position(|c| c.id == chapter)?;
        Groups::for_title(manga).next(list, index).map(|i| list[i].id)
    });
    let pkg = manga.as_ref().and_then(|m| m.source.as_ref()?.extension.as_ref().map(|e| e.pkg_name.clone()));
    let update = match (pkg, why) {
        (Some(pkg), failure::Why::GoneAtSource | failure::Why::SourceFailed) => {
            app.api.extensions().await.ok().and_then(|all| all.into_iter().find(|e| e.pkg_name == pkg && e.has_update))
        }
        _ => None,
    };
    Explained { why, cause, manga, next, number, update }
}

#[derive(Deserialize)]
pub struct ImageQuery {
    /// Chapter id: page URLs use the position, which moves when a source inserts a chapter.
    c: i64,
    #[serde(default)]
    q: quality::Quality,
    /// 1: without empty borders.
    t: Option<u8>,
    /// Width of the device's screen in pixels, for grey pages.
    w: Option<u32>,
}

pub async fn image(
    State(app): Shared,
    settings: Settings,
    Path((manga, order, page)): Path<(i64, i64, usize)>,
    Query(query): Query<ImageQuery>,
) -> Response {
    if app.hides_picture(&settings, manga).await {
        return StatusCode::NOT_FOUND.into_response();
    }
    match app.pages.fetch(query.c, manga, order, page).await {
        Ok((mime, bytes)) => match app.pages.shrink(bytes.clone(), query.q, query.t == Some(1), query.w).await {
            Some(small) => picture("image/jpeg", PAGE_CACHE, small.into()),
            None => picture(&mime, PAGE_CACHE, bytes.into()),
        },
        Err(cause) => {
            eprintln!("page {manga}/{order}/{page}: {cause}");
            StatusCode::BAD_GATEWAY.into_response()
        }
    }
}

#[derive(Deserialize)]
pub struct Made {
    /// The `data-made` time of a page, in ms.
    made: u64,
}

/// Whether a page misses progress saved after it was made: "1" or "0". A page asks when it
/// opened right after reading, as the last progress can reach the server after the page did.
pub async fn stale(State(app): Shared, Query(page): Query<Made>) -> &'static str {
    if app.saving.is_stale(page.made).await { "1" } else { "0" }
}

#[derive(Deserialize)]
pub struct Progress {
    id: i64,
    page: i64,
    read: bool,
}

pub async fn progress(State(app): Shared, headers: HeaderMap, Json(body): Json<Progress>) -> Response {
    if !is_own_request(&headers) || body.page < 0 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let mut read = vec![body.id];
    let result = {
        let _turn = app.saving.start();
        let mut result = app.api.save_progress(body.id, body.page, body.read).await;
        // Copies of a finished chapter from other groups are read too.
        if body.read && result.is_ok() {
            let copies: Vec<i64> =
                app.api.with_copies(&[body.id]).await.unwrap_or_default().into_iter().filter(|id| *id != body.id).collect();
            if !copies.is_empty() {
                result = app.api.set_read(&copies, true).await;
                read.extend(copies);
            }
        }
        app.forget();
        if result.is_ok() {
            app.saving.mark_changed();
        }
        result
    };
    if body.read && result.is_ok() {
        app.mark_updates(&[body.id], true);
        app.read_elsewhere(&read).await;
    }
    if result.is_ok() && (body.read || app.is_new_chapter(body.id)) {
        tokio::spawn(async move {
            if let Err(cause) = app.automation.reading(&app, body.id, body.read).await {
                eprintln!("automatic downloads: {cause}");
            }
        });
    }
    outcome(result)
}

pub fn reader_page(manga: &Manga, id: i64, first: Html, finished: Option<&str>, frame: &Frame) -> Html {
    // Newest first, as on the page of the title. In the side list of wide screens, and in the drawer.
    // Each chapter once: the copies reading passes, not those of other groups.
    let list = &manga.chapters.nodes;
    let way = list.iter().position(|c| c.id == id).map(|index| Groups::for_title(manga).way_through(list, index)).unwrap_or_default();
    // Whoever gets to the end from here has read all of it.
    let finished = finished.filter(|_| way.iter().take_while(|i| list[**i].id != id).all(|i| list[*i].is_read));
    let chapter_links = html! {
        @for chapter in way.iter().rev().map(|i| &list[*i]) {
            a class="side-link chapter-link" href={ "/r/" (chapter.id) } data-read[chapter.is_read] { span class="truncate" { (chapter.name) } }
        }
    };
    document(
        &manga.title,
        &["reader.js"],
        "",
        frame,
        html! {
            // Sits in the empty margin of wide screens, so the pages do not move.
            aside id="contents" class="fixed inset-y-0 left-0 z-20 hidden w-60 flex-col bg-surface xl:flex" {
                a class="side-link m-3 mb-0" href={ "/m/" (manga.id) } data-back { (icon!("chevron-left")) span class="truncate" { (manga.title) } }
                nav id="toc" aria-label=(tr!("reader-chapters")) class="flex-1 overflow-y-auto p-3 text-sm" { (chapter_links) }
            }
            header id="top" class="bar top-0 border-b xl:pl-62" {
                a class=(BUTTON) href={ "/m/" (manga.id) } data-back aria-label=(tr!("reader-back")) { (icon!("chevron-left")) }
                div class="min-w-0 flex-1" {
                    h1 class="truncate text-sm font-semibold" { (manga.title) }
                    p id="where" class="truncate text-xs text-muted" {}
                }
                button id="auto" class=(BUTTON) aria-label=(tr!("reader-auto")) title=(tr!("reader-auto-key")) aria-pressed="false" { (icon!("play-fill")) }
                // On phones web/reader.js moves these three into the reader settings, so the title has room.
                span id="bar-actions" class="contents" {
                button id="mark" class=(BUTTON) aria-label=(tr!("reader-bookmark")) aria-pressed="false" title=(tr!("reader-bookmark-short")) { span class="unless-marked" { (icon!("bookmark")) } span class="if-marked text-highlight" { (icon!("bookmark-fill")) } }
                button id="keep" class=(BUTTON) aria-label=(tr!("reader-keep")) aria-pressed="false" title=(tr!("reader-keep")) { span class="unless-device" { (icon!("phone")) } span class="if-device text-highlight" { (icon!("phone-fill")) } }
                // Shown by web/reader.js where the browser can do it.
                button id="full" hidden class=(BUTTON) aria-label=(tr!("reader-full")) title=(tr!("reader-full-key")) aria-pressed="false" { span class="unless-full" { (icon!("arrows-fullscreen")) } span class="if-full" { (icon!("fullscreen-exit")) } }
                }
                button class=(BUTTON) data-open="settings" aria-label=(tr!("reader-settings")) title=(tr!("reader-settings")) { (icon!("gear")) }
            }
            main id="strip" { (first) }
            // While the next chapter is on its way (web/reader.js).
            div id="coming" hidden class="grid place-items-center p-12 text-2xl" { (spinner()) }
            // Part of the page, reached by scrolling, with the way out in reach of a thumb.
            div id="end" hidden class="end" {
                p id="end-text" class="text-muted" {
                    @if matches!(manga.status.as_str(), "COMPLETED" | "PUBLISHING_FINISHED") { (tr!("reader-end-finished")) } @else { (tr!("reader-end-latest")) }
                }
                a class={ (PRIMARY) " min-h-14 min-w-48 text-base" } href={ "/m/" (manga.id) } data-back { (icon!("chevron-left")) (tr!("reader-back")) }
                @if let Some(shelf) = finished {
                    button type="button" class={ (BUTTON) " border border-line" } data-finished="move" data-ids=(manga.id) data-done=(tr!("finished-moved", shelf = shelf)) title=(tr!("finished-leaves")) { (icon!("trophy")) (tr!("finished-move", shelf = shelf)) }
                }
            }
            // web/reader.js puts this in place of a page that did not load.
            template id="failed-page" {
                div class="page page-failed" role="group" aria-label=(tr!("reader-failed-page")) {
                    (spinner())
                    p class="failed-text text-sm text-muted" {}
                    div class="flex flex-wrap justify-center gap-2" {
                        button type="button" class=(PRIMARY) data-retry hidden { (icon!("arrow-counterclockwise")) (tr!("reader-try-again")) }
                        button type="button" class={ (BUTTON) " border border-line" } data-retry-all hidden { (tr!("reader-try-all-again")) }
                    }
                }
            }
            div id="stuck" hidden class="p-12 text-center" {
                div id="stuck-why" { p class="mb-4 text-muted" { (tr!("reader-stuck")) } }
                button id="again" class=(PRIMARY) { (icon!("arrow-counterclockwise")) (tr!("reader-try-again")) }
            }
            footer id="bottom" class="bar bottom-0 border-t xl:pl-62" {
                a id="prev" class=(BUTTON) role="link" aria-disabled="true" aria-label=(tr!("reader-previous")) { (icon!("arrow-left")) }
                div class="flex flex-1 justify-center" {
                    button id="count" class={ (BUTTON) " tabular-nums" } data-open="chapters-drawer" aria-label=(tr!("reader-count")) title=(tr!("reader-count-key")) {}
                }
                a id="next" class=(BUTTON) role="link" aria-disabled="true" aria-label=(tr!("reader-next")) { (icon!("arrow-right")) }
            }
            // While it scrolls by itself: stays when the bars hide, so it can be paused and adjusted.
            div id="autoscroll" hidden role="group" aria-label=(tr!("reader-auto-bar")) {
                button id="auto-stop" class=(BUTTON) aria-label=(tr!("reader-auto-stop")) title=(tr!("reader-auto-stop-key")) { (icon!("pause-circle")) }
                button id="auto-slower" class=(BUTTON) aria-label=(tr!("reader-slower")) title=(tr!("reader-slower-key")) { (icon!("dash-lg")) }
                span id="auto-speed" class="min-w-10 text-center text-sm tabular-nums" {}
                button id="auto-faster" class=(BUTTON) aria-label=(tr!("reader-faster")) title=(tr!("reader-faster-key")) { (icon!("plus-lg")) }
            }
            // The first time the reader opens: what is where. Once put away it is kept in a cookie
            // (web/reader.js), and the page leaves it out.
            @if !frame.settings.hints_seen {
                div id="reader-hints" class="hints" role="note" aria-labelledby="hints-title" hidden {
                    p id="hints-title" class="font-bold" { (tr!("reader-hints-title")) }
                    ul class="mt-1 list-disc space-y-1 pl-5 text-sm" {
                        li { (tr!("reader-hint-bars")) }
                        li { (tr!("reader-hint-count")) }
                        li { (tr!("reader-hint-gear")) }
                    }
                    button type="button" class={ (PRIMARY) " mt-3" } id="hints-done" { (tr!("reader-hints-done")) }
                }
            }
            // The chapters, from the page count: newest at the top, opened at the one being read.
            dialog id="chapters-drawer" class="drawer" aria-labelledby="drawer-title" {
                div class="drawer-head" {
                    div class="min-w-0 flex-1" {
                        h2 id="drawer-title" class="truncate font-bold" { (manga.title) }
                        p id="drawer-where" class="truncate text-xs text-muted" {}
                    }
                    button class=(BUTTON) data-open="page" title=(tr!("reader-page-key")) { (icon!("hash")) (tr!("reader-page")) }
                    button class=(BUTTON) data-close aria-label=(tr!("reader-close")) { (icon!("x-lg")) }
                }
                nav id="drawer-toc" aria-label=(tr!("reader-chapters")) class="drawer-list text-sm" { (chapter_links) }
            }
            // Dims and warms the pages, as chosen in the settings; the bars stay as they are.
            div id="shade" aria-hidden="true" {}
            (dialog("page", &tr!("reader-page"), html! {
                form id="jump" class="flex items-end gap-2" novalidate {
                    label class="grid flex-1 gap-1 text-sm" {
                        span id="jump-label" { (tr!("reader-go-to-page")) }
                        input id="jump-to" type="number" min="1" inputmode="numeric" required autocomplete="off" class={ (FIELD) " w-full" };
                    }
                    button class=(PRIMARY) { (icon!("arrow-right")) (tr!("reader-go")) }
                }
                div class="mt-5 flex flex-wrap gap-2" {
                    button id="page-save" type="button" class={ (BUTTON) " border border-line" } { (icon!("download")) (tr!("reader-save-page")) }
                    button id="page-share" type="button" hidden class={ (BUTTON) " border border-line" } { (icon!("share")) (tr!("reader-share-page")) }
                }
                p id="page-error" role="alert" hidden class="mt-3 text-sm text-muted" { (tr!("reader-page-error")) }
            }))
            (dialog("keys", &tr!("reader-keys"), html! {
                dl class="facts" {
                    @for (keys, what) in keys() {
                        dt { (what) } dd { @for (i, key) in keys.iter().enumerate() { @if i > 0 { " " } kbd { (crate::ui::key_cap(key)) } } }
                    }
                }
                (crate::ui::letters_off_note())
                p class="mt-4 text-sm text-muted" { (tr!("reader-zoom-note")) }
            }))
        },
    )
}

/// The reader's keys, for the list opened with `?`. Keep in step with web/reader.js.
fn keys() -> [(&'static [&'static str], String); 13] {
    [
        (&["n", "→"], tr!("reader-key-next")),
        (&["p", "←"], tr!("reader-key-previous")),
        (&["←", "→"], tr!("reader-key-turn")),
        (&["Space", "↓"], tr!("reader-key-down")),
        (&["+", "−", "0"], tr!("reader-key-zoom")),
        (&["s"], tr!("reader-key-auto")),
        (&["+", "-"], tr!("reader-key-speed")),
        (&["c"], tr!("reader-key-chapters")),
        (&["g"], tr!("reader-key-page")),
        (&["f"], tr!("reader-key-full")),
        (&["b"], tr!("reader-key-bookmark")),
        (&["Esc"], tr!("reader-key-back")),
        (&["?"], tr!("reader-key-list")),
    ]
}

/// What is around a chapter: copies from other groups, and chapters missing after it.
pub struct Around<'a> {
    /// How tall pages of the title usually are for their width, for those of unknown size.
    pub shape: Option<f64>,
    pub copies: &'a [(i64, &'a str)],
    pub gap: Option<groups::Gap>,
}

fn group_name(group: &str) -> String {
    if group.is_empty() { tr!("reader-no-group") } else { group.to_string() }
}

pub fn part_html(
    manga: &Manga,
    chapter: &Chapter,
    sizes: &[Option<(usize, usize)>],
    previous: Option<i64>,
    next: Option<i64>,
    around: &Around,
) -> Html {
    let start = if chapter.is_read { 0 } else { chapter.last_page_read.clamp(0, sizes.len() as i64 - 1) as usize };
    html! {
        section class="part" data-id=(chapter.id) data-name=(chapter.name) data-start=(start)
            data-prev=[previous] data-next=[next] data-shape=[around.shape.map(|s| format!("{s:.3}"))] data-read[chapter.is_read] data-saved[chapter.is_downloaded] data-marked[chapter.is_bookmarked] {
            h2 class={ "pt-20 text-center text-sm text-muted" @if around.copies.is_empty() { " pb-6" } } {
                (chapter.name)
                @if !around.copies.is_empty() { " · " (group_name(groups::group(chapter))) }
            }
            // Another group's copy, to change group while reading.
            @if !around.copies.is_empty() {
                p class="copies flex flex-wrap items-center justify-center gap-x-1 pb-4 text-xs text-muted" {
                    (tr!("reader-also-from"))
                    @for (id, group) in around.copies {
                        a class="inline-flex min-h-11 items-center px-1 underline hover:text-highlight" href={ "/r/" (id) } data-copy { (group_name(group)) }
                    }
                }
            }
            @for (page, size) in sizes.iter().enumerate() {
                // A spread (wider than tall) takes a whole row when two pages are shown.
                img class={ "page" @if size.is_none() { " unsized" } @if size.is_some_and(|(w, h)| w > h) { " wide" } } alt=(tr!("reader-page-alt", page = page + 1, total = sizes.len())) decoding="async"
                    width=[size.map(|s| s.0)] height=[size.map(|s| s.1)]
                    data-src={ "/img/" (manga.id) "/" (chapter.source_order) "/" (page) "?c=" (chapter.id) };
            }
            // Said before going on, so a jump in the story does not come as a surprise.
            @if let Some(gap) = &around.gap {
                div class="gap-note" role="note" {
                    p {
                        @if gap.first == gap.last { (tr!("reader-gap-one", first = gap.first.to_string())) }
                        @else { (tr!("reader-gap-many", first = gap.first.to_string(), last = gap.last.to_string())) }
                    }
                    a class={ (BUTTON) " border border-line" } href={ "/m/" (manga.id) "/move" } { (icon!("search")) (tr!("reader-other-sources")) }
                }
            }
        }
    }
}

/// A chapter that did not open: why, what the source said, and what helps.
pub fn chapter_failure(explained: &Explained) -> Html {
    use crate::failure::Why;
    let why = explained.why;
    let title = explained.manga.as_ref();
    document(
        why.title(),
        &["app.js", "sources.js"],
        "",
        &Frame::default(),
        html! {
            main class="mx-auto grid min-h-dvh max-w-md content-center gap-4 p-6" {
                @if let Some(manga) = title { p class="text-sm text-muted" { (manga.title) } }
                h1 class="text-2xl font-bold" { (why.title()) }
                @if why == Why::SourceFailed { p { (crate::failure::said(&explained.cause)) } }
                p class="text-muted" { (why.advice()) }
                @if matches!(why, Why::GoneAtSource | Why::SourceFailed) { (crate::failure::details(&explained.cause)) }
                @if let Some(extension) = &explained.update {
                    div class="flex flex-wrap items-center gap-3 rounded-md bg-surface p-3 text-sm" {
                        p class="min-w-0 flex-1" { (tr!("reader-update-offer")) }
                        button class=(PRIMARY) data-extensions="update" data-pkg=(extension.pkg_name) data-then-reload { (icon!("cloud-download")) (tr!("reader-update")) }
                    }
                }
                div class="flex flex-wrap gap-2" {
                    @match (why, title) {
                        (Why::GoneAtSource, Some(manga)) => {
                            span data-id=(manga.id) {
                                button class=(PRIMARY) data-manga-do="refresh" data-after={ "/m/" (manga.id) (explained.number.map_or(String::new(), |n| format!("/number/{n}"))) } { (icon!("arrow-repeat")) (tr!("reader-refresh")) }
                            }
                        }
                        (Why::Unknown, Some(manga)) => { a class=(PRIMARY) href={ "/m/" (manga.id) } data-back { (icon!("book")) (tr!("reader-open-title")) } }
                        _ => { button class=(PRIMARY) data-reload { (icon!("arrow-counterclockwise")) (tr!("reader-try-again")) } }
                    }
                    @if let Some(next) = explained.next {
                        a class={ (BUTTON) " border border-line" } href={ "/r/" (next) } data-replace { (tr!("reader-next")) (icon!("arrow-right")) }
                    }
                    @if let Some(manga) = title.filter(|m| m.in_library && why != Why::SuwayomiDown) {
                        a class=(BUTTON) href={ "/m/" (manga.id) "/move" } { (icon!("shuffle")) (tr!("reader-move")) }
                    }
                    @match title {
                        Some(manga) => { a class=(BUTTON) href={ "/m/" (manga.id) } data-back { (icon!("chevron-left")) (tr!("reader-title")) } }
                        None => { a class=(BUTTON) href=(View::default().address()) { (icon!("collection")) (tr!("reader-library")) } }
                    }
                }
            }
        },
    )
}

/// In the reader, where the next chapter should come: the same reasons, short.
pub fn part_failure(explained: &Explained) -> Html {
    use crate::failure::Why;
    html! {
        p class="mb-1 font-semibold" { (explained.why.title()) }
        p class="mx-auto mb-4 max-w-md text-sm text-muted" {
            @if explained.why == Why::SourceFailed { (crate::failure::said(&explained.cause)) " " }
            (explained.why.advice())
        }
        @if let Some(next) = explained.next.filter(|_| matches!(explained.why, Why::GoneAtSource | Why::Unknown)) {
            p class="mb-4" { a class=(BUTTON) href={ "/r/" (next) } data-replace { (tr!("reader-skip")) (icon!("arrow-right")) } }
        }
        @if let Some(manga) = explained.manga.as_ref().filter(|_| explained.why == Why::GoneAtSource) {
            p class="mb-4" { a class=(BUTTON) href={ "/m/" (manga.id) } data-back { (icon!("arrow-repeat")) (tr!("reader-refresh-on-title")) } }
        }
    }
}
