//! What other sites say about a title: details and comments from AniList, releases from MangaUpdates.
use super::*;

#[derive(Deserialize)]
pub struct Look {
    /// Look the title up now.
    #[serde(default, deserialize_with = "crate::library::flag")]
    find: bool,
    /// Another name to look for.
    #[serde(default)]
    q: String,
    /// Show the choices even when one is clear: the link was wrong.
    #[serde(default, deserialize_with = "crate::library::flag")]
    choose: bool,
}

/// The discussion section of a title, fetched by web/title.js so AniList never holds the page up.
pub async fn discussion(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    discussion_of(&app, &settings, id, Look { find: false, q: String::new(), choose: false }).await
}

pub async fn find_on_anilist(
    State(app): Shared,
    settings: Settings,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(look): Json<Look>,
) -> Result<Response, Failure> {
    if !is_own_request(&headers) {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    discussion_of(&app, &settings, id, Look { find: true, ..look }).await
}

async fn discussion_of(app: &App, settings: &Settings, id: i64, look: Look) -> Result<Response, Failure> {
    if app.privacy(settings).await.hides(id) || !app.automation.config().await.anilist {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let manga = app.api.manga(id).await?;
    let html = match (crate::anilist::linked(&manga.meta), look.find) {
        (Some(anilist), false) if anilist > 0 => match app.anilist.details(anilist).await {
            Ok(details) => discussion_html(&Discussion::Found(details)),
            Err(cause) => down(&cause),
        },
        (Some(0), false) => discussion_html(&Discussion::NotThere),
        (_, true) => {
            let name = if look.q.trim().is_empty() { manga.title.clone() } else { look.q.trim().chars().take(200).collect() };
            match app.anilist.search(&name).await {
                // Clear enough to use at once; it can still be changed.
                Ok(found) => match crate::anilist::clear_match(&name, &found).filter(|_| look.q.trim().is_empty() && !look.choose) {
                    Some(anilist) => {
                        app.api.set_manga_meta(id, crate::anilist::META, &anilist.to_string()).await?;
                        app.library.forget(); // its other names count in Browse and Duplicates
                        match app.anilist.details(anilist).await {
                            Ok(details) => discussion_html(&Discussion::Found(details)),
                            Err(cause) => down(&cause),
                        }
                    }
                    None => discussion_html(&Discussion::Choose(name, found)),
                },
                Err(cause) => down(&cause),
            }
        }
        _ => discussion_html(&Discussion::Ask),
    };
    Ok(html.into_response())
}

#[derive(Deserialize)]
pub struct AniListChoice {
    manga: i64,
    /// The AniList title; 0 for "not on AniList"; none to forget the choice.
    anilist: Option<i64>,
}

pub async fn set_anilist(State(app): Shared, headers: HeaderMap, Json(body): Json<AniListChoice>) -> Response {
    if !is_own_request(&headers) || body.anilist.is_some_and(|id| id < 0) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match body.anilist {
        Some(id) => app.api.set_manga_meta(body.manga, crate::anilist::META, &id.to_string()).await,
        None => app.api.delete_manga_meta(body.manga, crate::anilist::META).await,
    };
    app.library.forget(); // its other names count in Browse and Duplicates
    // Its names and details soon, in the background.
    if let (Ok(()), Some(id)) = (&result, body.anilist)
        && app.automation.config().await.anilist
    {
        app.anilist.want(id);
    }
    outcome(result)
}

/// What the About tab shows from AniList, fetched again by web/title.js after the link changed.
pub async fn about_anilist(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    if app.privacy(&settings).await.hides(id) || !app.automation.config().await.anilist {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let manga = app.api.manga(id).await?;
    let info = match crate::anilist::linked_id(&manga.meta) {
        // Just linked, so asked for now; when AniList does not answer, the background tries later.
        Some(anilist) => match app.anilist.kept_info(anilist) {
            Some(info) => Some(info),
            None => app.anilist.fetch_info(anilist).await.inspect_err(|cause| eprintln!("anilist: {cause}")).ok(),
        },
        None => None,
    };
    Ok(anilist_about(&manga, info.as_ref()).into_response())
}

enum Discussion {
    /// Not looked up yet.
    Ask,
    Choose(String, Vec<crate::anilist::Candidate>),
    Found(crate::anilist::Details),
    NotThere,
    Down,
}

/// AniList did not answer: the log says why, the page only that it did not.
fn down(cause: &str) -> Html {
    eprintln!("anilist: {cause}");
    discussion_html(&Discussion::Down)
}

fn discussion_html(state: &Discussion) -> Html {
    let ago = |seconds: i64| {
        let days = (jiff::Timestamp::now().as_second() - seconds).max(0) / 86400;
        match days {
            0 => tr!("title-ago-today"),
            1 => tr!("title-ago-yesterday"),
            d if d < 60 => tr!("title-ago-days", count = d),
            d => tr!("title-ago-months", count = d / 30),
        }
    };
    html! {
        p class="text-xs text-muted" { (tr!("title-from", source = "AniList")) }
        @match state {
            Discussion::Ask => {
                p class="mt-1 text-sm text-muted" { (tr!("title-anilist-ask")) }
                button class={ (BUTTON) " -ml-3" } data-anilist-find { (icon!("search")) (tr!("title-find-on-anilist")) }
            }
            Discussion::Choose(name, found) => {
                @if found.is_empty() {
                    p class="mt-1 text-sm text-muted" { (tr_html!("title-anilist-none", name = html! { q { (name) } })) }
                } @else {
                    p class="mt-1 text-sm text-muted" { (tr!("title-which")) }
                    ul class="mt-1" {
                        @for candidate in found {
                            li class="flex items-center gap-2 border-b border-line py-1" {
                                span class="min-w-0 flex-1 text-sm" {
                                    span class="block truncate font-medium" { (candidate.name()) }
                                    span class="block truncate text-xs text-muted" {
                                        @if let Some(year) = candidate.year { (year) }
                                        @if let Some(format) = &candidate.format { " " (format.replace('_', " ").to_lowercase()) }
                                        @if let Some(chapters) = candidate.chapters { ", " (tr!("title-candidate-chapters", count = chapters)) }
                                        @if candidate.names.len() > 1 { ", " (tr!("title-candidate-also", names = candidate.names[1..].iter().take(2).cloned().collect::<Vec<_>>().join(", "))) }
                                    }
                                }
                                button class={ (BUTTON) " border border-line" } data-anilist=(candidate.id) { (icon!("check2")) (tr!("title-this-one")) }
                            }
                        }
                    }
                }
                form class="mt-2 flex gap-2" data-anilist-search {
                    input name="q" value=(name) aria-label=(tr!("title-another-name")) autocomplete="off" class={ (FIELD) " min-w-0 flex-1" };
                    button class=(BUTTON) aria-label=(tr!("title-look-for-name")) { (icon!("search")) }
                }
                button class={ (BUTTON) " -ml-3" } data-anilist="0" { (icon!("x-circle")) (tr!("title-not-on-anilist")) }
            }
            Discussion::Found(details) => {
                // web/title.js refreshes what the About tab shows from AniList when this changes.
                span hidden data-linked=(details.id) {}
                p class="mt-1 text-sm" {
                    @if let Some(score) = details.score { (tr_html!("title-average-score", score = html! { b class="text-base" { (score) "%" } })) }
                    @if let Some(popularity) = details.popularity { span class="text-muted" { @if details.score.is_some() { ", " } (tr!("title-readers", count = popularity)) } }
                }
                @if !details.reviews.is_empty() {
                    h3 class="mt-3 text-xs font-semibold text-muted" { (tr!("title-reviews")) }
                    ul {
                        @for review in &details.reviews {
                            li class="py-1.5 text-sm" {
                                a class="hover:text-highlight" href=(review.url) target="_blank" rel="noopener noreferrer" { (review.summary) }
                                span class="block text-xs text-muted" {
                                    @if review.rated > 0 {
                                        (tr!("title-review-helpful", score = review.score, user = &review.user, helpful = review.helpful, rated = review.rated))
                                    } @else {
                                        (tr!("title-review", score = review.score, user = &review.user))
                                    }
                                }
                            }
                        }
                    }
                }
                @if !details.threads.is_empty() {
                    h3 class="mt-3 text-xs font-semibold text-muted" { (tr!("title-forum")) }
                    ul {
                        @for thread in &details.threads {
                            li class="py-1.5 text-sm" {
                                a class="hover:text-highlight" href=(thread.url) target="_blank" rel="noopener noreferrer" { (thread.title) }
                                span class="block text-xs text-muted" { (tr!("title-thread", replies = thread.replies, when = ago(thread.at))) }
                            }
                        }
                    }
                }
                @if details.reviews.is_empty() && details.threads.is_empty() { p class="mt-1 text-sm text-muted" { (tr!("title-no-discussion")) } }
                div class="mt-2 flex flex-wrap gap-x-3" {
                    a class={ (BUTTON) " -ml-3" } href=(details.url) target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) (tr!("title-open-on-anilist")) }
                    button class=(BUTTON) data-anilist-choose { (icon!("arrow-left-right")) (tr!("title-not-this")) }
                }
            }
            Discussion::NotThere => {
                span hidden data-linked="0" {}
                p class="mt-1 text-sm text-muted" { (tr!("title-marked-not-on-anilist")) }
                button class={ (BUTTON) " -ml-3" } data-anilist-find { (icon!("search")) (tr!("title-look-again")) }
            }
            Discussion::Down => {
                p class="mt-1 text-sm text-muted" { (tr!("title-anilist-down")) }
                button class={ (BUTTON) " -ml-3" } data-anilist-retry { (icon!("arrow-counterclockwise")) (tr!("title-try-again")) }
            }
        }
    }
}

/* ---- MangaUpdates: the newest chapter out anywhere, and who translates it ---- */

pub async fn mangaupdates_part(State(app): Shared, settings: Settings, Path(id): Path<i64>) -> Result<Response, Failure> {
    mangaupdates_of(&app, &settings, id, Look { find: false, q: String::new(), choose: false }).await
}

pub async fn find_on_mangaupdates(
    State(app): Shared,
    settings: Settings,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(look): Json<Look>,
) -> Result<Response, Failure> {
    if !is_own_request(&headers) {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    mangaupdates_of(&app, &settings, id, Look { find: true, ..look }).await
}

enum Updates {
    Ask,
    Choose(String, Vec<crate::mangaupdates::Candidate>),
    /// What MangaUpdates knows, and the newest chapter number the source has.
    Found(crate::mangaupdates::Info, f64),
    NotThere,
    Down,
}

async fn mangaupdates_of(app: &App, settings: &Settings, id: i64, look: Look) -> Result<Response, Failure> {
    if app.privacy(settings).await.hides(id) || !app.automation.config().await.mangaupdates {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let manga = app.api.manga(id).await?;
    let newest = manga.chapters.nodes.iter().map(|c| c.chapter_number).fold(0.0, f64::max);
    let found = |result: Result<crate::mangaupdates::Info, String>| match result {
        Ok(info) => Updates::Found(info, newest),
        Err(cause) => {
            eprintln!("mangaupdates: {cause}");
            Updates::Down
        }
    };
    let state = match (crate::mangaupdates::linked(&manga.meta), look.find) {
        (Some(series), false) if series > 0 => found(app.mangaupdates.info(series).await),
        (Some(0), false) => Updates::NotThere,
        (_, true) => {
            let name = if look.q.trim().is_empty() { manga.title.clone() } else { look.q.trim().chars().take(200).collect() };
            match app.mangaupdates.search(&name).await {
                // Clear enough to use at once; it can still be changed.
                Ok(candidates) => {
                    match crate::mangaupdates::clear_match(&name, &candidates).filter(|_| look.q.trim().is_empty() && !look.choose) {
                        Some(series) => {
                            app.api.set_manga_meta(id, crate::mangaupdates::META, &series.to_string()).await?;
                            found(app.mangaupdates.fetch(series).await)
                        }
                        None => Updates::Choose(name, candidates),
                    }
                }
                Err(cause) => found(Err(cause)),
            }
        }
        _ => Updates::Ask,
    };
    Ok(mangaupdates_html(&state).into_response())
}

#[derive(Deserialize)]
pub struct UpdatesChoice {
    manga: i64,
    /// The MangaUpdates series; 0 for "not there"; none to forget the choice.
    series: Option<i64>,
}

pub async fn set_mangaupdates(State(app): Shared, headers: HeaderMap, Json(body): Json<UpdatesChoice>) -> Response {
    if !is_own_request(&headers) || body.series.is_some_and(|id| id < 0) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = match body.series {
        Some(id) => app.api.set_manga_meta(body.manga, crate::mangaupdates::META, &id.to_string()).await,
        None => app.api.delete_manga_meta(body.manga, crate::mangaupdates::META).await,
    };
    outcome(result)
}

/// A chapter number as people write it: 12, or 12.5.
fn chapter_number(n: f64) -> String {
    if n.fract() == 0.0 { format!("{}", n as i64) } else { format!("{n}") }
}

fn mangaupdates_html(state: &Updates) -> Html {
    let find_again = |label: &str| html! { button class={ (BUTTON) " -ml-3" } data-mu-find { (icon!("search")) (label) } };
    html! {
        h3 class="text-xs text-muted" { (tr!("title-from", source = "MangaUpdates")) }
        @match state {
            Updates::Ask => {
                p class="mt-1 text-sm text-muted" { (tr!("title-mu-ask")) }
                (find_again(&tr!("title-find-on-mu")))
            }
            Updates::Choose(name, found) => {
                @if found.is_empty() {
                    p class="mt-1 text-sm text-muted" { (tr_html!("title-mu-none", name = html! { q { (name) } })) }
                } @else {
                    p class="mt-1 text-sm text-muted" { (tr!("title-which")) }
                    ul class="mt-1" {
                        @for candidate in found {
                            li class="flex items-center gap-2 border-b border-line py-1" {
                                span class="min-w-0 flex-1 text-sm" {
                                    span class="block truncate font-medium" { (candidate.name) }
                                    span class="block truncate text-xs text-muted" {
                                        @let kind = candidate.kind.as_deref().unwrap_or("");
                                        @if let Some(year) = &candidate.year { (tr!("title-mu-kind-year", kind = kind, year = year)) } @else { (kind) }
                                        @if let Some(other) = &candidate.matched { ", " (tr!("title-candidate-also", names = other)) }
                                    }
                                }
                                button class={ (BUTTON) " border border-line" } data-mu=(candidate.id) { (icon!("check2")) (tr!("title-this-one")) }
                            }
                        }
                    }
                }
                form class="mt-2 flex gap-2" data-mu-search {
                    input name="q" value=(name) aria-label=(tr!("title-another-name-mu")) autocomplete="off" class={ (FIELD) " min-w-0 flex-1" };
                    button class=(BUTTON) aria-label=(tr!("title-look-for-name")) { (icon!("search")) }
                }
                button class={ (BUTTON) " -ml-3" } data-mu="0" { (icon!("x-circle")) (tr!("title-not-on-mu")) }
            }
            Updates::Found(info, newest) => {
                p id="mu-latest" class="mt-1 text-sm" {
                    @match info.latest {
                        Some(latest) => {
                            @let number = html! { b { (chapter_number(latest)) } };
                            @if info.completed { (tr_html!("title-mu-newest-complete", number = number)) } @else { (tr_html!("title-mu-newest", number = number)) }
                            @match info.behind(*newest) {
                                Some(gap) => {
                                    " "
                                    (tr_html!("title-mu-behind", behind = html! { span class="font-semibold text-highlight" { (tr!("title-mu-behind-by", count = chapter_number(gap))) } }; newest = chapter_number(*newest)))
                                }
                                None => { " " span class="text-muted" { (tr!("title-mu-has-it")) } }
                            }
                        }
                        None => { span class="text-muted" { (tr!("title-mu-no-number")) } }
                    }
                }
                @if !info.groups.is_empty() {
                    p id="mu-groups" class="mt-1 text-sm text-muted" {
                        (tr_html!("title-mu-translated-by", groups = html! {
                            @for (i, group) in info.groups.iter().enumerate() {
                                @if i > 0 { ", " }
                                @let label = html! { @if group.active { (group.name) } @else { (tr!("title-mu-group-gone", name = &group.name)) } };
                                @if group.url.is_empty() { (label) } @else { a class="underline decoration-line underline-offset-4 hover:text-fg" href=(group.url) target="_blank" rel="noopener noreferrer" { (label) } }
                            }
                        }))
                    }
                }
                @if !info.releases.is_empty() {
                    details id="mu-releases" class="mt-1 text-sm" {
                        summary class="inline-flex min-h-11 cursor-pointer items-center gap-2 text-muted" { (icon!("clock-history")) (tr!("title-mu-releases")) }
                        ul class="text-muted" {
                            @for release in &info.releases {
                                li class="py-0.5" {
                                    @if release.groups.is_empty() { (tr!("title-mu-release", chapter = &release.chapter)) } @else { (tr!("title-mu-release-by", chapter = &release.chapter, groups = &release.groups)) }
                                    @if !release.date.is_empty() { ", " (release.date) }
                                }
                            }
                        }
                    }
                }
                div class="mt-1 flex flex-wrap gap-x-3" {
                    @if !info.url.is_empty() { a class={ (BUTTON) " -ml-3" } href=(info.url) target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) (tr!("title-open-on-mu")) } }
                    button class=(BUTTON) data-mu-choose { (icon!("arrow-left-right")) (tr!("title-not-this")) }
                }
            }
            Updates::NotThere => {
                p class="mt-1 text-sm text-muted" { (tr!("title-marked-not-on-mu")) }
                (find_again(&tr!("title-look-again")))
            }
            Updates::Down => {
                p class="mt-1 text-sm text-muted" { (tr!("title-mu-down")) }
                button class={ (BUTTON) " -ml-3" } data-mu-retry { (icon!("arrow-counterclockwise")) (tr!("title-try-again")) }
            }
        }
    }
}

/// One line of facts from AniList, such as "Manhwa from 2018, still coming out. Story by A, art by B."
fn anilist_facts(info: &crate::anilist::Info) -> String {
    let kind = info.kind.as_deref().and_then(crate::anilist::kind_text);
    let status = info.status.as_deref().and_then(|code| crate::anilist::status_text(code, false));
    let shape: String = [(kind.is_some(), 'k'), (info.year.is_some(), 'y'), (status.is_some(), 's')]
        .iter()
        .filter(|(has, _)| *has)
        .map(|(_, letter)| *letter)
        .collect();
    let first = if shape.is_empty() {
        String::new()
    } else {
        tr!(
            "title-facts-first",
            shape = shape,
            kind = kind.unwrap_or_default(),
            year = info.year.map(|y| y.to_string()).unwrap_or_default(),
            status = status.unwrap_or_default(),
            status_alone = info.status.as_deref().and_then(|code| crate::anilist::status_text(code, true)).unwrap_or_default()
        )
    };
    let names = |list: &[String]| list.join(", ");
    let people = match (info.story.is_empty(), info.art.is_empty()) {
        (false, false) if info.story == info.art => tr!("title-facts-story-art", names = names(&info.story)),
        (false, false) => tr!("title-facts-story-and-art", story = names(&info.story), art = names(&info.art)),
        (false, true) => tr!("title-facts-story", names = names(&info.story)),
        (true, false) => tr!("title-facts-art", names = names(&info.art)),
        (true, true) => String::new(),
    };
    [first, people].into_iter().filter(|part| !part.is_empty()).map(|part| part + ".").collect::<Vec<_>>().join(" ")
}

/// Related or similar titles from AniList, each a search in one's own sources.
fn anilist_titles(id: &str, heading: &str, titles: &[crate::anilist::Related]) -> Html {
    html! {
        @if !titles.is_empty() {
            h3 class="mt-3 text-xs font-semibold text-muted" { (heading) }
            ul id=(id) {
                @for related in titles {
                    li {
                        a class="flex min-h-11 flex-col justify-center py-1 text-sm hover:text-highlight" href={ "/browse?q=" (crate::library::encode(related.title.name())) } title=(tr!("title-search-sources")) {
                            span class="flex items-center gap-2" { span class="truncate" { (related.title.name()) } span class="shrink-0 text-muted" { (icon!("search")) } }
                            span class="text-xs text-muted" {
                                @let relation = crate::anilist::relation_text(&related.relation);
                                (relation)
                                @if let Some(year) = related.title.year { @if !relation.is_empty() { ", " } (year) }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// What the About tab shows from AniList: other names and a line of facts at a glance; its
/// description, tags and related titles on request. Each part says where it comes from.
pub fn anilist_about(manga: &Manga, info: Option<&crate::anilist::Info>) -> Html {
    let Some(info) = info else { return html! {} };
    let title = crate::search::key(&manga.title);
    let others: Vec<&str> = info.names.iter().map(String::as_str).filter(|n| crate::search::key(n) != title).collect();
    let facts = anilist_facts(info);
    let source_about = manga.description.as_deref().unwrap_or("").trim();
    // The same text as the source's says nothing new.
    let is_same_about = |a: &str, b: &str| {
        crate::search::key(&a.chars().take(120).collect::<String>()) == crate::search::key(&b.chars().take(120).collect::<String>())
    };
    let about = Some(info.description.as_str()).filter(|d| !d.is_empty() && !is_same_about(d, source_about));
    let has_more =
        (about.is_some() && !source_about.is_empty()) || !info.tags.is_empty() || !info.related.is_empty() || !info.similar.is_empty();
    html! {
        p class="mt-4 text-xs text-muted" {
            @let source = html! { @if info.url.is_empty() { "AniList" } @else { a class="underline hover:text-fg" href=(info.url) target="_blank" rel="noopener noreferrer" { "AniList" } } };
            (tr_html!("title-from", source = source))
        }
        @if !others.is_empty() {
            p id="names" class="folded mt-1 text-sm" data-fold { span class="text-muted" { (tr!("title-also-called")) " " } (others.join(", ")) }
            button class={ (BUTTON) " -ml-3" } data-unfold="names" aria-controls="names" aria-expanded="false" data-more=(tr!("title-all-names")) data-less=(tr!("title-fewer-names")) hidden { (icon!("chevron-down")) span class="fold-label" { (tr!("title-all-names")) } }
        }
        @if !facts.is_empty() { p id="anilist-facts" class="mt-1 text-sm text-muted" { (facts) } }
        @if let Some(about) = about.filter(|_| source_about.is_empty()) {
            p id="anilist-about" class="folded mt-2 whitespace-pre-line text-sm leading-relaxed text-muted" data-fold { (about) }
            button class={ (BUTTON) " -ml-3" } data-unfold="anilist-about" aria-controls="anilist-about" aria-expanded="false" data-more=(tr!("title-more")) data-less=(tr!("title-less")) hidden { (icon!("chevron-down")) span class="fold-label" { (tr!("title-more")) } }
        }
        @if has_more {
            details id="anilist-more" class="mt-1" {
                summary class="flex min-h-11 cursor-pointer items-center gap-1 text-sm font-medium" { (tr!("title-more-from-anilist")) (icon!("chevron-down")) }
                @if let Some(about) = about.filter(|_| !source_about.is_empty()) {
                    h3 class="mt-1 text-xs font-semibold text-muted" { (tr!("title-description")) }
                    p class="whitespace-pre-line text-sm leading-relaxed text-muted" { (about) }
                }
                @if !info.tags.is_empty() {
                    h3 class="mt-3 text-xs font-semibold text-muted" { (tr!("title-tags")) }
                    p id="anilist-tags" class="mt-1 flex flex-wrap gap-1.5 text-sm" { @for tag in &info.tags { span class="rounded-full bg-surface px-3 py-1" { (tag) } } }
                }
                (anilist_titles("anilist-related", &tr!("title-related"), &info.related))
                (anilist_titles("anilist-similar", &tr!("title-similar"), &info.similar))
                @if !info.related.is_empty() || !info.similar.is_empty() { p class="mt-1 text-xs text-muted" { (tr!("title-name-opens-search")) } }
            }
        }
    }
}
