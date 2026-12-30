//! The page of a title as HTML: the book at the top, its details in tabs, and its chapters.
use super::about::anilist_about;
use super::*;
use crate::filter_ui::{self, Chip, Choice};

/// A part of the page that lies above the rest.
const PANEL: &str = "-mx-1 rounded-2xl border border-line bg-surface p-3.5 \
                     shadow-[inset_0_1px_0_rgb(255_255_255/.05),0_12px_32px_-16px_rgb(0_0_0/.35)] sm:mx-0 sm:p-4";

/// The button to read on.
const READ_ON: &str = "inline-flex min-h-14 min-w-0 flex-1 items-center justify-center gap-2 rounded-xl bg-brand px-4 text-base font-bold text-on-brand \
                       shadow-[inset_0_1px_0_rgb(255_255_255/.4),0_8px_20px_-6px_color-mix(in_srgb,var(--color-brand)_60%,transparent)] \
                       hover:brightness-110 sm:min-w-60 sm:flex-initial";

/// Beside it while the title is not in the library: green, so the two are not mistaken for each other.
const ADD: &str = "inline-flex min-h-14 min-w-0 flex-1 cursor-pointer items-center justify-center gap-2 rounded-xl bg-emerald-700 px-4 text-base \
                   font-bold leading-tight text-white hover:brightness-110 disabled:opacity-40 sm:flex-none sm:px-6";

/// The buttons under it: the picture above its word on a phone, beside it on larger screens.
const TILE: &str = "inline-flex min-h-16 min-w-11 flex-[1_1_4.5rem] flex-col items-center justify-center gap-2 rounded-xl border border-line \
                    bg-surface px-3 py-2 text-sm font-medium text-fg hover:bg-raised disabled:opacity-40 \
                    sm:min-h-11 sm:flex-initial sm:flex-row sm:py-0";

/// What the page of a title is made from.
pub struct TitlePage<'a> {
    pub manga: &'a Manga,
    pub categories: &'a [Category],
    pub view: &'a ChapterView,
    /// Tags the source can be searched by, with the address of that search.
    pub source_tags: &'a HashMap<String, String>,
    pub source_status: &'a crate::status::Status,
    /// When the next chapter is expected, in words.
    pub expected: Option<&'a str>,
    pub has_discussion: bool,
    pub has_updates: bool,
    pub from_anilist: Option<&'a crate::anilist::Info>,
    /// Titles in the library that seem to be this one: id, name and source.
    pub same: &'a [(i64, String, String)],
    /// Where it could move once it is read to the end (`finished`).
    pub finished: Option<&'a str>,
    pub frame: &'a Frame,
}

/// The chapters of a title, and how far one has read.
struct Chapters<'a> {
    all: &'a [Chapter],
    choice: Groups,
    groups: Vec<&'a str>,
    /// Each chapter counts once, whichever groups made it.
    unread: usize,
    next: Option<&'a Chapter>,
    started: bool,
}

impl<'a> Chapters<'a> {
    fn of(manga: &'a Manga) -> Self {
        let all = &manga.chapters.nodes;
        let choice = Groups::for_title(manga);
        Self {
            all,
            groups: groups::all(all),
            unread: choice.unread(all),
            next: choice.first_unread(all).map(|i| &all[i]),
            started: all.iter().any(|c| c.is_read || c.last_page_read > 0),
            choice,
        }
    }

    /// One group for every chapter says nothing; only name groups when they differ.
    fn has_groups(&self) -> bool {
        self.groups.len() > 1
    }
}

pub fn title_page(page: &TitlePage) -> Html {
    let &TitlePage { manga, frame, .. } = page;
    let list = Chapters::of(manga);
    layout(
        &manga.title,
        Place::Manga,
        frame,
        &View::default(),
        &["title.js", "touch.js"],
        html! {
            // Loads again once background work on this title is done (web/app.js).
            main class="relative isolate max-w-7xl px-3 pb-12 sm:px-6" data-work-title=(manga.id) {
                // The cover again, blurred: every title lights its own page.
                div class="pointer-events-none absolute inset-x-0 top-0 -z-10 h-136 overflow-hidden mask-[linear-gradient(#000_35%,transparent)] min-[95rem]:mask-[linear-gradient(#000_35%,transparent),linear-gradient(90deg,#000_70%,transparent)] min-[95rem]:mask-intersect" aria-hidden="true" {
                    // Blurred small and then enlarged: a sixteenth of the work for the same glow.
                    img class="absolute inset-[37.5%] size-1/4 scale-[5.2] object-cover opacity-32 blur-md saturate-180" src={ "/cover/" (manga.id) } alt="" width="320" height="480";
                }
                // Solid over the list, and clear over the glow at the top (web/title.js).
                div class="title-bar bg-canvas [&.at-top]:bg-transparent md:bg-transparent sticky top-0 z-5 -mx-3 flex items-center px-3 py-2 sm:-mx-6 sm:px-6 md:static md:pt-5" {
                    (back(&frame.settings.library.address(), &tr!("title-back")))
                }
                (hero(page, &list))
                div class="gap-6 lg:grid lg:grid-cols-[22rem_minmax(0,1fr)]" {
                    // On large screens this column scrolls by itself, so a long description is
                    // always in reach and never waits for the end of the chapter list.
                    section class={ (PANEL) " side-column pt-2 sm:pt-2 lg:sticky lg:top-4 lg:max-h-[calc(100dvh-2rem)] lg:self-start lg:overflow-y-auto" } {
                        // About, comments and the rest, one at a time. web/title.js switches between them and
                        // remembers the last one on this device.
                        div class="title-tabs" {
                            div class="tabs" role="tablist" aria-label=(tr!("title-tabs")) {
                                @for (key, symbol, label) in [("about", icon!("info-circle"), tr!("title-tab-about")), ("comments", icon!("chat-left-text"), tr!("title-tab-comments")), ("other", icon!("three-dots"), tr!("title-tab-other"))] {
                                    button type="button" role="tab" id={ "tab-" (key) } aria-controls={ "panel-" (key) } aria-selected=(key == "about")
                                        tabindex=(if key == "about" { "0" } else { "-1" }) data-tab=(key) { (symbol) (label) }
                                }
                            }
                            (about_panel(page))
                            (comments_panel(page))
                            (other_panel(page))
                        }
                    }
                    (chapter_list(page, &list))
                }
            }
            (categories_panel(page))
            (chapter_menu())
            @if list.has_groups() { (groups_dialog(manga.id, &list.groups, &list.choice)) }
            (note_dialog(manga))
            (cover_dialog(manga))
            (selection_bar())
        },
    )
}

/// The book, its name, and what to do with it.
fn hero(page: &TitlePage, list: &Chapters) -> Html {
    let &TitlePage { manga, expected, same, finished, categories, .. } = page;
    let &Chapters { all: chapters, unread, next, started, .. } = list;
    html! {
        section class="grid grid-cols-[auto_minmax(0,1fr)] gap-5 pt-4 pb-6 sm:gap-7 lg:grid-rows-[1fr_auto] lg:gap-x-12 lg:gap-y-5 lg:pt-2 lg:pb-10" {
                    button type="button" class="cover book [view-transition-name:cover] w-34 self-end rounded-[2px_4px_4px_2px] sm:w-44 lg:row-[1/3] lg:mx-4 lg:w-64" data-open="cover-view" title=(tr!("title-larger-cover")) {
                        // Named by the picture's words and the unread count it shows.
                        img src={ "/cover/" (manga.id) } alt=(tr!("title-larger-cover")) width="320" height="480";
                        (obi(unread as i64))
                    }
                    div class="self-end [overflow-wrap:anywhere]" {
                        h1 class="text-2xl font-extrabold leading-tight tracking-tight text-balance sm:text-3xl lg:text-5xl" { (manga.title) }
                        @if let Some(author) = manga.author.as_deref().filter(|a| !a.is_empty()) { p class="mt-2 text-sm font-medium lg:text-base" { (author) } }
                        @if let Some(expected) = expected { p id="next-chapter" class="mt-1 text-sm" { a class="hover:text-highlight" href="/calendar" { (expected) } } }
                    }
                div class="col-span-full lg:col-[2]" {
                @if !manga.in_library && !same.is_empty() {
                    div id="already-there" data-when="out" class="mb-3 rounded-lg bg-surface p-3 text-sm" {
                        p { (tr!("title-already-there")) }
                        ul class="mt-1" {
                            @for (other, name, source) in same {
                                li { a class="underline hover:text-highlight" href={ "/m/" (other) } { (name) } span class="text-muted" { " " (tr!("title-already-from", source = source)) } }
                            }
                        }
                        a class={ (BUTTON) " -ml-3 mt-1" } href={ "/duplicates/compare?ids=" (manga.id) @for (other, ..) in same { "," (other) } } { (icon!("layout-split")) (tr!("title-compare")) }
                    }
                }
                @if let Some(shelf) = finished.filter(|_| unread == 0 && started) { (crate::pages::finished::title_note(manga.id, shelf)) }
                div class="flex gap-2" data-id=(manga.id) {
                    @if let Some(chapter) = next.or(chapters.last()) {
                        a class=(READ_ON) href={ "/m/" (manga.id) "/continue" } {
                            (icon!("play-fill"))
                            span class="line-clamp-2 text-center leading-tight wrap-anywhere" { (if next.is_none() { tr!("title-reread", chapter = &chapter.name) } else if started { tr!("title-continue", chapter = &chapter.name) } else { tr!("title-start", chapter = &chapter.name) }) }
                        }
                    }
                    // What only makes sense in the library, or out of it, is here either way: web/title.js shows
                    // the one or the other at once when the title is added or removed.
                    button class=(ADD) data-when="out" hidden[manga.in_library] data-manga-do="add" { (icon!("bookmark-plus")) (tr!("title-add")) }
                }
                div class="mt-3 flex flex-wrap gap-2" data-id=(manga.id) {
                    button class=(TILE) data-when="in" hidden[!manga.in_library] data-manga-do="remove" data-yes=(tr!("title-remove")) data-confirm=(tr!("title-remove-question")) title=(tr!("title-in-library")) { (act(icon!("bookmark-check-fill"), &tr!("title-in-library"))) }
                    @if categories.iter().any(|c| c.id != DEFAULT_CATEGORY) {
                        @let own = categories.iter().filter(|c| c.id != DEFAULT_CATEGORY && manga.categories.nodes.iter().any(|own| own.id == c.id));
                        @let names = own.map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
                        button id="category" type="button" class={ (TILE) " max-w-60" } data-when="in" hidden[!manga.in_library] data-open="title-categories" aria-haspopup="dialog" title=(tr!("title-categories")) {
                            (icon!("collection")) span class="label max-w-full truncate max-sm:max-w-[calc(100%+1rem)]" data-none=(tr!("title-categories")) { @if names.is_empty() { (tr!("title-categories")) } @else { (names) } }
                        }
                    }
                    @if crate::favourites::is_on() {
                        @let is_favourite = crate::favourites::is_marked(&manga.meta);
                        button id="favourite" class={ (TILE) " group aria-pressed:text-highlight" } data-when="in" hidden[!manga.in_library] data-manga-do=(if is_favourite { "unfavourite" } else { "favourite" })
                            aria-pressed=(is_favourite) title=(tr!("title-favourite-hint")) {
                            span class="group-aria-pressed:hidden" { (icon!("star")) } span class="hidden group-aria-pressed:inline" { (icon!("star-fill")) }
                            span class="label" { (tr!("title-favourite")) }
                        }
                    }
                    @if manga.source.is_some() {
                        button class=(TILE) data-refresh-work title=(tr!("title-refresh-hint")) { (act(icon!("arrow-repeat"), &tr!("title-refresh"))) }
                    }
                    button class=(TILE) data-share=(manga.title) title=(tr!("title-share-hint")) { (act(icon!("share"), &tr!("title-share"))) }
                }
                @if manga.source.is_none() {
                    p class="mt-3 text-sm text-highlight" { (tr!("title-source-gone")) }
                }
                }
        }
    }
}

/// The About tab: status, tags, the description, and what other sites add.
fn about_panel(page: &TitlePage) -> Html {
    let &TitlePage { manga, source_tags, source_status, has_discussion, has_updates, from_anilist, frame, .. } = page;
    let description = manga.description.as_deref().filter(|d| !d.is_empty());
    html! {
        div id="panel-about" role="tabpanel" aria-labelledby="tab-about" class="tab-panel" {
            p id="status" class="text-sm text-muted" {
                @if let Some(source) = &manga.source {
                    (tr!("title-status-on", status = library::status(&manga.status), source = &source.display_name)) " " (source_dot(source_status))
                } @else {
                    (library::status(&manga.status))
                }
            }
            // A tag opens the library with it. Two rows at first; web/title.js offers the rest.
            div id="tags" class="folded mt-2 flex flex-wrap gap-1.5 text-sm" data-fold {
                @if manga.genre.is_empty() {
                    p class="text-muted" { (tr!("title-no-tags")) }
                    @if manga.source.is_some() { span data-id=(manga.id) { button class={ (BUTTON) " min-h-8 py-0 text-xs" } data-manga-do="refresh" { (icon!("arrow-repeat")) (tr!("title-refresh")) } } }
                }
                @for tag in &manga.genre {
                    @let key = crate::tags::key(tag);
                    span class="inline-flex items-center rounded-full bg-raised" {
                        a class="inline-flex min-h-8 items-center px-3 hover:text-highlight" href=(frame.settings.library.with(|v| { v.category = None; v.tag = key.clone(); })) title=(tr!("title-tag-in-library", tag = tag)) { (tag) }
                        @if let Some(address) = source_tags.get(&key) {
                            a class="inline-flex min-h-8 items-center pr-2 text-muted hover:text-highlight" href=(address) aria-label=(tr!("title-tag-in-source", tag = tag)) title=(tr!("title-tag-in-source-hint")) { (icon!("search")) }
                        }
                    }
                }
            }
            button class={ (BUTTON) " -ml-3" } data-unfold="tags" aria-controls="tags" aria-expanded="false" data-more=(tr!("title-show-all", count = manga.genre.len())) data-less=(tr!("title-show-fewer")) hidden {
                (icon!("chevron-down")) span class="fold-label" { (tr!("title-show-all", count = manga.genre.len())) }
            }
            @if let Some(text) = description {
                p id="about" class="folded mt-3 whitespace-pre-line text-sm leading-relaxed text-muted" data-fold { (text) }
                button class={ (BUTTON) " -ml-3" } data-unfold="about" aria-controls="about" aria-expanded="false" data-more=(tr!("title-more")) data-less=(tr!("title-less")) hidden { (icon!("chevron-down")) span class="fold-label" { (tr!("title-more")) } }
            } @else if from_anilist.is_none_or(|info| info.description.is_empty()) {
                p class="mt-3 text-sm text-muted" { (tr!("title-no-description")) }
            }
            // Names and details from AniList beside the source's, when the title is linked there.
            @if has_discussion {
                section id="from-anilist" data-src={ "/m/" (manga.id) "/anilist/about" } data-linked=[from_anilist.map(|info| info.id)] {
                    (anilist_about(manga, from_anilist))
                }
            }
            // Filled in by web/title.js, so MangaUpdates never holds the page up.
            @if has_updates {
                section id="from-mangaupdates" class="mt-4" data-src={ "/m/" (manga.id) "/mangaupdates" } data-manga=(manga.id) aria-live="polite" {
                    p class="flex items-center gap-2 text-sm text-muted" { (spinner()) (tr!("title-loading")) }
                }
            }
        }
    }
}

/// The Comments tab.
fn comments_panel(page: &TitlePage) -> Html {
    let &TitlePage { manga, has_discussion, .. } = page;
    html! {
        div id="panel-comments" role="tabpanel" aria-labelledby="tab-comments" class="tab-panel" hidden {
            // Filled in by web/title.js from AniList when the tab is opened, so it never holds the page up.
            @if has_discussion {
                section id="discussion" data-src={ "/m/" (manga.id) "/anilist" } data-manga=(manga.id) aria-live="polite" {
                    p class="flex items-center gap-2 text-sm text-muted" { (spinner()) (tr!("title-loading")) }
                }
            } @else {
                p class="text-sm text-muted" {
                    (tr_html!("title-comments-off", link = html! { a class="underline hover:text-fg" href="/settings#automation" { (tr!("title-comments-off-link")) } }))
                }
            }
        }
    }
}

/// The categories of the title, ticked and saved one by one (web/title.js).
fn categories_panel(page: &TitlePage) -> Html {
    let &TitlePage { manga, categories, .. } = page;
    filter_ui::panel(
        "title-categories",
        &tr!("title-categories"),
        None,
        html! {
            div id="categories" data-manga=(manga.id) {
                @for category in categories.iter().filter(|c| c.id != DEFAULT_CATEGORY) {
                    label class="flex min-h-12 cursor-pointer items-center gap-3 text-sm text-muted has-checked:font-semibold has-checked:text-fg" {
                        input type="checkbox" value=(category.id) data-name=(category.name) autocomplete="off" class="size-5 shrink-0 accent-highlight"
                            checked[manga.categories.nodes.iter().any(|c| c.id == category.id)];
                        @if let Some(icon) = shelf_icon(category) { (icon) }
                        span class="min-w-0 truncate" { (category.name) }
                    }
                }
            }
        },
    )
}

/// The Other tab: moving, the source's page, trackers and one's own note.
fn other_panel(page: &TitlePage) -> Html {
    let manga = page.manga;
    // Only links to a web site, never anything a source made up.
    let at_source = manga.real_url.as_deref().filter(|url| url.starts_with("https://") || url.starts_with("http://"));
    let note = note_in(&manga.meta);
    html! {
        div id="panel-other" role="tabpanel" aria-labelledby="tab-other" class="tab-panel" hidden {
            @if manga.in_library || at_source.is_some() || manga.source.is_some() {
                div id="other-actions" class="-ml-3 mb-3 flex flex-wrap gap-x-2" {
                    a data-when="in" hidden[!manga.in_library] class=(BUTTON) href={ "/m/" (manga.id) "/move" } { (icon!("shuffle")) (tr!("title-move")) }
                    @if let Some(url) = at_source {
                        a class=(BUTTON) href=(url) target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) (tr!("title-open-at-source")) }
                    }
                    // Covers are kept for good, so a new one at the source only comes when asked for.
                    @if manga.source.is_some() {
                        button class=(BUTTON) data-new-cover=(manga.id) title=(tr!("title-new-cover-hint")) { (icon!("image")) (tr!("title-new-cover")) }
                    }
                }
            }
            // Filled in by web/title.js when the tab opens, so trackers never hold the page up.
            section id="tracking" class="mb-4" data-src={ "/m/" (manga.id) "/tracking" } data-manga=(manga.id) aria-live="polite" {
                p class="flex items-center gap-2 text-sm text-muted" { (spinner()) (tr!("title-loading")) }
            }
            // A note of one's own; Suwayomi keeps it, so every device shows it.
            section id="note" data-manga=(manga.id) {
                div class="flex items-center justify-between gap-2" {
                    h2 class="text-sm font-semibold" hidden[note.is_none()] { (tr!("title-note")) }
                    button class={ (BUTTON) " -ml-3" } data-open="note-edit" title=(tr!("title-note-hint")) {
                        (icon!("pencil")) span id="note-button" { @if note.is_some() { (tr!("title-edit-note")) } @else { (tr!("title-add-note")) } }
                    }
                }
                p id="note-text" class="whitespace-pre-line break-words text-sm leading-relaxed" hidden[note.is_none()] { (note.unwrap_or_default()) }
            }
        }
    }
}

/// The chapters. On phones the ordering, filters and downloads open from one button.
fn chapter_list(page: &TitlePage, list: &Chapters) -> Html {
    let &TitlePage { manga, view, .. } = page;
    let &Chapters { all: chapters, ref choice, unread, next, started, .. } = list;
    let has_groups = list.has_groups();
    let hidden_count = chapters.iter().filter(|c| !choice.is_group_shown(c)).count();
    // Notes between chapters (crate::notes) stay in the list, out of sight until asked for.
    let note_count = chapters.iter().filter(|c| choice.is_group_shown(c) && choice.is_note(c)).count();
    let keeps_notes = crate::notes::keeps(&manga.meta)
        && crate::notes::rule() != crate::notes::Rule::Off
        && chapters.iter().any(|c| crate::notes::is_in_between(c.chapter_number));
    // Of a chapter from several groups one copy is listed; the others are there when asked for.
    let spare: std::collections::HashSet<i64> = choice.spare(chapters, next.map(|c| c.id)).into_iter().collect();
    // Gaps only make sense in the whole list, in an order of chapters.
    let gaps = if view.filters.is_empty() && view.by != chapters::By::Date { groups::gaps(chapters, choice) } else { Vec::new() };
    let gap_after = |index: usize| gaps.iter().find(|g| g.after == index);
    html! {
        section id="chapter-tools" class={ (PANEL) " mt-4 lg:mt-0" } {
            @let listed = chapters.len() - hidden_count - note_count - spare.len();
            @let shown = chapters.iter().filter(|c| choice.is_shown(c) && !spare.contains(&c.id) && view.admits(c)).count();
            div class="flex flex-wrap items-center gap-1 border-b border-line pb-2" {
                h2 class="flex flex-1 flex-wrap items-baseline gap-x-2 text-xl font-extrabold tracking-tight" {
                    (tr!("title-chapter-count", count = listed))
                    @if shown < listed { span id="chapters-shown" class="whitespace-nowrap text-sm font-normal tracking-normal text-muted" { (tr!("title-chapters-shown", count = shown)) } }
                }
                button type="button" class=(BUTTON) data-open="chapters-download" aria-haspopup="dialog" title=(tr!("title-download-to-server")) { (act_wide(icon!("cloud-download"), &tr!("title-download"))) }
                button id="chapters-select" class=(BUTTON) title=(tr!("title-select-hint")) { (act_wide(icon!("check2-circle"), &tr!("title-select"))) }
            }
            (filter_ui::panel("chapters-download", &tr!("title-download"), None, html! {
                div class="-mx-2" {
                    button class=(MENU_LINE) data-download-next="5" title=(tr!("title-next-5-hint")) { (icon!("cloud-download")) (tr!("title-next-5")) }
                    button class=(MENU_LINE) data-download-next="9999" title=(tr!("title-all-unread-hint")) { (icon!("cloud-download")) (tr!("title-all-unread")) }
                }
            }))
            (chapter_controls(manga.id, view, next.is_some() || started, has_groups))
            @if chapters.is_empty() { p class=(EMPTY) { (tr!("title-no-chapters")) } }
            // Every chapter is in the list, in reading order in data-order, so "Next 5" and
            // the chapter menu mean the same whatever is shown.
            @if hidden_count > 0 {
                p class="pt-2 text-sm text-muted" {
                    (tr!("title-hidden-groups", count = hidden_count)) " "
                    button class="underline hover:text-fg" data-open="groups-edit" { (tr!("title-groups")) }
                }
            }
            @if !spare.is_empty() {
                p id="copies-line" class="pt-2 text-sm text-muted" {
                    (tr!("title-copies-left-out", count = spare.len())) " "
                    button type="button" class="underline hover:text-fg" data-show="copies" aria-controls="chapters" aria-expanded="false" { (tr!("title-show-notes")) }
                }
            }
            @if note_count > 0 {
                p id="notes-line" class="pt-2 text-sm text-muted" data-manga=(manga.id) {
                    (tr!("title-notes-left-out", count = note_count)) " "
                    button type="button" class="underline hover:text-fg" data-show="notes" aria-controls="chapters" aria-expanded="false" { (tr!("title-show-notes")) }
                    " · "
                    button type="button" class="underline hover:text-fg" data-notes-keep="1" { (tr!("title-keep-notes")) }
                }
            } @else if keeps_notes {
                p id="notes-line" class="pt-2 text-sm text-muted" data-manga=(manga.id) {
                    (tr!("title-notes-kept")) " "
                    button type="button" class="underline hover:text-fg" data-notes-keep="" { (tr!("title-leave-notes-out")) }
                }
            }
            ul id="chapters" class="pt-2" data-device-filter=[view.state(chapters::Flag::Device).map(|keep| if keep { "only" } else { "out" })] {
                @for index in view.order(chapters).into_iter().filter(|i| choice.is_group_shown(&chapters[*i])) {
                    @let chapter = &chapters[index];
                    @if view.newest_first { @if let Some(gap) = gap_after(index) { (gap_row(manga, gap)) } }
                    (chapter_row(chapter, index, has_groups, !view.admits(chapter), next.is_some_and(|n| n.id == chapter.id), choice.is_note(chapter), spare.contains(&chapter.id)))
                    @if !view.newest_first { @if let Some(gap) = gap_after(index) { (gap_row(manga, gap)) } }
                }
            }
            p id="chapters-none" class=(EMPTY) hidden[shown > 0 || chapters.is_empty()] {
                @if view.state(chapters::Flag::Unread) == Some(true) && unread == 0 { (tr!("title-all-read")) } @else { (tr!("title-none-match")) }
            }
        }
    }
}

/// Writing a note of one's own.
fn note_dialog(manga: &Manga) -> Html {
    let note = note_in(&manga.meta);
    dialog(
        "note-edit",
        &tr!("title-note"),
        html! {
            form id="note-form" data-manga=(manga.id) {
                label class="sr-only" for="note-field" { (tr!("title-note")) }
                textarea id="note-field" name="note" rows="5" maxlength=(NOTE_MOST) autocomplete="off" class={ (FIELD) " w-full" }
                    placeholder=(tr!("title-note-example")) { (note.unwrap_or_default()) }
                p class="mt-1 text-xs text-muted" { (tr!("title-note-kept")) }
                div class="mt-4 flex justify-end gap-2" {
                    button type="button" class=(BUTTON) data-close { (tr!("title-cancel")) }
                    button class=(PRIMARY) { (icon!("check2")) (tr!("title-save")) }
                }
            }
        },
    )
}

/// The cover in full size.
fn cover_dialog(manga: &Manga) -> Html {
    dialog(
        "cover-view",
        &manga.title,
        html! {
            img id="cover-full" data-src={ "/cover/" (manga.id) "/full" } alt=(tr!("title-cover-of", title = &manga.title)) class="mx-auto max-h-[75dvh] w-auto rounded";
            div class="mt-4 flex justify-end gap-2" {
                a class=(BUTTON) href={ "/cover/" (manga.id) "/full" } download=(tr!("title-cover-file", title = &manga.title)) { (icon!("download")) (tr!("title-save")) }
                button class=(PRIMARY) data-close { (icon!("check2")) (tr!("title-done")) }
            }
        },
    )
}

/// Choosing several chapters: web/title.js shows this bar and does the work.
fn selection_bar() -> Html {
    crate::ui::selection_bar(
        &tr!("title-selected"),
        html! {
            button class=(BUTTON) data-select="read" data-needs title=(tr!("title-mark-read")) { (act_wide(icon!("check2"), &tr!("title-read"))) }
            button class=(BUTTON) data-select="bookmark" data-needs title=(tr!("title-bookmark")) { (act_wide(icon!("bookmark"), &tr!("title-bookmark"))) }
            button class=(BUTTON) data-select="download" data-needs title=(tr!("title-download-to-server")) { (act_wide(icon!("cloud-download"), &tr!("title-download"))) }
        },
        html! {
            button class=(MENU_LINE) data-select="all" title=(tr!("title-all-shown-hint")) { (icon!("check2-circle")) (tr!("title-all-shown")) }
            button class=(MENU_LINE) data-select="unread" data-needs title=(tr!("title-mark-unread")) { (icon!("arrow-counterclockwise")) (tr!("title-unread")) }
            button class=(MENU_LINE) data-select="unbookmark" data-needs title=(tr!("title-remove-bookmarks")) { (icon!("bookmark-fill")) (tr!("title-unbookmark")) }
            button class=(MENU_LINE) data-select="keep" data-needs title=(tr!("title-keep-on-device")) { (icon!("phone")) (tr!("title-keep-here")) }
            button class=(MENU_LINE) data-select="delete" data-needs title=(tr!("title-delete-from-server")) { (icon!("trash3")) (tr!("title-delete")) }
        },
        &tr!("title-done"),
    )
}

/// Filters, order and jumps for the chapter list of a title.
fn chapter_controls(manga: i64, view: &ChapterView, has_place: bool, has_groups: bool) -> Html {
    let here = |query: String| format!("/m/{manga}{query}");
    let name = |flag| match flag {
        chapters::Flag::Unread => tr!("title-filter-unread"),
        chapters::Flag::Bookmarked => tr!("title-filter-bookmarked"),
        chapters::Flag::Downloaded => tr!("title-filter-downloaded"),
        chapters::Flag::Device => tr!("title-filter-device"),
    };
    let by = |by| match by {
        chapters::By::Source => tr!("title-by-source"),
        chapters::By::Number => tr!("title-by-number"),
        chapters::By::Date => tr!("title-by-date"),
    };
    let on: Vec<Chip> = view.filters.iter().map(|(flag, keep)| Chip::of(&name(*flag), *keep, here(view.with_flag(*flag, None)))).collect();
    html! {
        div class="flex flex-wrap items-center gap-2 py-3" {
            (filter_ui::filter_button(on.len()))
            (filter_ui::order_button(&if view.newest_first { tr!("title-newest-first") } else { tr!("title-oldest-first") }))
            button type="button" class={ (BUTTON) " ml-auto" } data-open="chapters-more" aria-haspopup="dialog" aria-label=(tr!("title-more")) title=(tr!("title-more")) { (icon!("three-dots-vertical")) }
            (filter_ui::chips(&on))
        }
        (filter_ui::panel("chapters-more", &tr!("title-more"), None, html! {
            div class="-mx-2" {
                @if has_place { button class=(MENU_LINE) data-jump="stopped" title=(tr!("title-where-stopped-hint")) { (icon!("play-fill")) (tr!("title-where-stopped")) } }
                @if has_groups { button class=(MENU_LINE) data-open="groups-edit" title=(tr!("title-groups-hint")) { (icon!("people")) (tr!("title-groups")) } }
            }
            form class="mt-1 flex items-center gap-2 px-1 text-sm" data-jump="number" {
                label for="jump-number" class="flex-1 text-muted" { (tr!("title-go-to-number")) }
                input id="jump-number" name="n" type="number" step="any" min="0" placeholder=(tr!("title-chapter-short")) autocomplete="off" class={ (FIELD) " w-24" };
                button class=(BUTTON) aria-label=(tr!("title-go-to")) title=(tr!("title-go-to")) { (icon!("arrow-right")) }
            }
        }))
        (filter_ui::panel("filters", &tr!("common-filters"), (!on.is_empty()).then(|| here(view.with(|v| v.filters.clear()))), html! {
            @for (flag, _, _) in chapters::FLAGS {
                (filter_ui::any_only_hide(&name(flag), view.state(flag), |state| here(view.with_flag(flag, state))))
            }
        }))
        (filter_ui::panel("order", &tr!("title-order"), None, html! {
            (filter_ui::row(&tr!("title-order"), &[
                Choice::new(tr!("title-newest-first"), view.newest_first, here(view.with(|v| v.newest_first = true))),
                Choice::new(tr!("title-oldest-first"), !view.newest_first, here(view.with(|v| v.newest_first = false))),
            ]))
            (filter_ui::row(&tr!("title-order-by"), &chapters::BY.map(|(value, _, _)| Choice::new(by(value), view.by == value, here(view.with(|v| v.by = value))))))
        }))
    }
}

/// Notes between chapters and copies from other groups: in the list, out of sight until asked for
/// (web/title.js). A copy kept on this device is listed.
const ASIDE: &str =
    "[#chapters:not(.notes-shown)>&[data-note]]:hidden [#chapters:not(.copies-shown)>&[data-copy]:not([data-device])]:hidden";

fn chapter_row(chapter: &Chapter, order: usize, has_groups: bool, is_hidden: bool, is_next: bool, is_note: bool, is_spare: bool) -> Html {
    let uploaded = jiff::Timestamp::from_millisecond(chapters::upload(chapter))
        .ok()
        .filter(|_| chapters::upload(chapter) > 0)
        .map(|t| crate::i18n::date("day-mon-year", &t.to_zoned_datetime(jiff::tz::TimeZone::system())));
    html! {
        li class={ "chapter relative flex touch-pan-y items-center " (ASIDE) } data-id=(chapter.id) data-swipe=(chapter.id) data-name=(chapter.name) data-order=(order) data-number=(chapter.chapter_number)
            data-read[chapter.is_read] data-saved[chapter.is_downloaded] data-marked[chapter.is_bookmarked] data-next[is_next] data-note[is_note] data-copy[is_spare] hidden[is_hidden] {
            a href={ "/r/" (chapter.id) } class="min-w-0 flex-1 px-2 py-3" {
                span class="name block truncate font-medium" { (chapter.name) }
                span class="block truncate text-xs text-muted" {
                    @if !chapter.is_read && chapter.last_page_read > 0 {
                        span class="text-highlight" { (tr!("title-stopped-at-page", page = chapter.last_page_read + 1)) }
                    } @else if let Some(group) = chapter.scanlator.as_deref().filter(|g| has_groups && !g.is_empty()) {
                        (group)
                    }
                    @if let Some(date) = &uploaded {
                        @if (!chapter.is_read && chapter.last_page_read > 0) || chapter.scanlator.as_deref().is_some_and(|g| has_groups && !g.is_empty()) { " · " }
                        (date)
                    }
                }
            }
            span class="flex items-center gap-2 px-2 text-muted" {
                span class="if-marked text-highlight" role="img" aria-label=(tr!("title-bookmarked")) title=(tr!("title-bookmarked")) { (icon!("bookmark-fill")) }
                span class="if-device" role="img" aria-label=(tr!("title-on-device")) title=(tr!("title-on-device")) { (icon!("phone-fill")) }
                span class="if-saved" role="img" aria-label=(tr!("title-on-server")) title=(tr!("title-on-server")) { (icon!("hdd")) }
            }
            button class=(BUTTON) data-toggle="read" aria-label=(tr!("title-read-chapter", chapter = &chapter.name)) aria-pressed=(chapter.is_read) title=(tr!("title-read-or-unread")) { (icon!("check2")) }
            button class=(BUTTON) data-menu aria-label=(tr!("title-more-for", chapter = &chapter.name)) title=(tr!("title-more")) { (icon!("three-dots")) }
        }
    }
}

/// Where chapters are missing between two in the list.
fn gap_row(manga: &Manga, gap: &groups::Gap) -> Html {
    html! {
        li class="gap-row flex flex-wrap items-center gap-x-3 px-2 py-2 text-sm text-muted" role="note" {
            span class="flex items-center gap-2" { (icon!("exclamation-triangle")) (gap.text()) }
            @if manga.in_library { a class="underline hover:text-fg" href={ "/m/" (manga.id) "/move" } { (tr!("title-look-elsewhere")) } }
        }
    }
}

/// Order the groups of a title, and hide some. Kept in Suwayomi, for every device.
fn groups_dialog(manga: i64, all: &[&str], choice: &Groups) -> Html {
    // The chosen order first, then the others as the source lists them.
    let mut ordered: Vec<&str> = choice.order.iter().map(String::as_str).filter(|g| all.contains(g)).collect();
    let others: Vec<&str> = all.iter().copied().filter(|g| !ordered.contains(g)).collect();
    ordered.extend(others);
    dialog(
        "groups-edit",
        &tr!("title-groups"),
        html! {
            p class="text-sm text-muted" { (tr!("title-groups-about")) }
            ol id="group-order" class="mt-4" data-manga=(manga) {
                @for name in &ordered {
                    @let label = if name.is_empty() { tr!("title-no-group") } else { name.to_string() };
                    li class="flex items-center gap-1 border-b border-line" data-group=(name) {
                        label class="flex min-h-11 min-w-0 flex-1 cursor-pointer items-center gap-3 text-sm" {
                            input type="checkbox" class="size-5 accent-brand" autocomplete="off" checked[!choice.hidden.iter().any(|h| h == name)];
                            span class="truncate" { (label) }
                        }
                        button type="button" class=(BUTTON) data-step="-1" aria-label=(tr!("title-group-up", group = &label)) { (icon!("arrow-up")) }
                        button type="button" class=(BUTTON) data-step="1" aria-label=(tr!("title-group-down", group = &label)) { (icon!("arrow-down")) }
                    }
                }
            }
            div class="mt-6 flex items-center justify-between" {
                button type="button" class={ (BUTTON) " -ml-3" } id="groups-reset" { (tr!("title-reset")) }
                button type="button" class=(PRIMARY) id="groups-save" { (tr!("title-save")) }
            }
        },
    )
}

/// One menu for all rows; web/app.js points it at the row that opened it.
fn chapter_menu() -> Html {
    let item = "side-link w-full";
    dialog(
        "chapter-menu",
        &tr!("title-chapter"),
        html! {
            div id="chapter-actions" class="-mx-2" {
                button class={ (item) " unless-marked" } data-act="bookmark" { (icon!("bookmark")) (tr!("title-bookmark")) }
                button class={ (item) " if-marked" } data-act="unbookmark" { (icon!("bookmark-fill")) (tr!("title-remove-bookmark")) }
                button class={ (item) " unless-device" } data-act="keep" { (icon!("phone")) (tr!("title-keep-on-device")) }
                button class={ (item) " unless-device" } data-act="keep-5" { (icon!("phone")) (tr!("title-keep-next-5")) }
                button class={ (item) " if-device" } data-act="drop" { (icon!("phone-fill")) (tr!("title-drop-from-device")) }
                button class={ (item) " unless-saved" } data-act="download" { (icon!("cloud-download")) (tr!("title-download-to-server")) }
                button class={ (item) " if-saved" } data-act="delete" { (icon!("trash3")) (tr!("title-delete-from-server")) }
                button class=(item) data-act="read-before" { (icon!("check2")) (tr!("title-read-before")) }
                a id="chapter-source" class=(item) target="_blank" rel="noopener noreferrer" { (icon!("box-arrow-up-right")) (tr!("title-open-at-source")) }
            }
        },
    )
}
