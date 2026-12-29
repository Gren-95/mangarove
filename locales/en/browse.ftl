# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = Browse
# The label of the search buttons, for screen readers.
browse-search = Search
browse-back = Back
# The button that opens the page of installed sources.
browse-manage = Manage sources
browse-manage-hint = Add sources, switch them on and off, change their settings, or remove them
browse-search-all = Search all sources
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = Latest titles
browse-latest-hint = What your sources added or updated last
browse-latest-none = None of your sources lists its latest titles, or none answers now.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = Hide mature
browse-hide-mature-hint = Leave out sources that are only for adults
browse-hide-source = Leave { $source } out of Latest titles
browse-saved = Saved searches
browse-no-sources = No sources yet
browse-no-sources-text = Sources are the sites titles come from. Each comes in an extension, and extensions come from a repository.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
    [one] { $count } source does not answer
   *[other] { $count } sources do not answer
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = Each one is asked now and then whether it still answers.
browse-only-answering = Only those that answer
browse-checking = Checking…
browse-check-now = Check now
# While a search through every source runs; the page counts up as they answer.
browse-searching = Searching { $count } sources

## Source updates, at the top of Browse

browse-up-to-date = Sources are up to date.
browse-updates = { $count ->
    [one] { $count } source update
   *[other] { $count } source updates
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = Looked { $when }.
browse-not-looked = Not looked for updates since Mangarove started.
browse-look-hint = Ask the extension stores for new versions
browse-look-now = Look now
browse-update-all = Update all
# The state of one source update.
browse-update-waiting = Waiting
browse-update-running = Updating…
browse-update-failed = Failed
browse-try-again = Try again
browse-update-available = Update available
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi stayed busy with this source; try again later
browse-obsolete = { $count ->
    [one] { $count } extension no longer gets updates
   *[other] { $count } extensions no longer get updates
}
browse-obsolete-text = When their sites change, these break for good. Move their titles to another source.
browse-move-all = Move all
browse-move = Move
browse-obsolete-unused = No titles in your library use it.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = Matches
browse-exact = Exact matches
browse-all-results = All results
browse-in-library = In your library
browse-show = Show
browse-show-all = All
browse-show-owned = In library
browse-show-not-owned = Not in library
browse-elsewhere = In your library from another source
browse-hide = Hide from browsing
browse-hide-title = Hide { $title } from browsing
browse-hide-dupes = Hide duplicates
browse-hide-dupes-hint = Leave out titles you have from another source
browse-show-hidden = Show hidden
# Under a title found under another of its names.
browse-other-name = Another name, says AniList
browse-saved-remove = Remove the saved search { $name }
browse-remove = Remove

## One source

browse-check = Check
browse-check-hint = Ask this source now whether it answers
browse-move-source = Move all titles
browse-move-source-hint = Move every title in your library from this source to others
# For screen readers: the tabs Popular and Latest.
browse-lists = Lists
browse-popular = Popular
browse-latest = Latest
browse-search-source = Search { $source }
browse-filters = Filters
browse-filters-count = Filters ({ $count })
browse-save-search = Save search
browse-save-search-hint = Keep this search and its filters under a name, for every device
# $filters are the names of the filters, as the source calls them.
browse-lost = This source no longer has some filters of the saved search, so they were left out: { $filters }.
browse-asking = Asking { $source } for titles
browse-no-exact-page = No exact match on this page. { $count } looser results are under All results.
browse-nothing = Nothing found. Try fewer words.
browse-nothing-here = This source has nothing to show here.
# For screen readers: the links to other pages of results.
browse-pages = Pages
browse-previous = Previous
browse-more = More titles
browse-next = Next
browse-loading = Loading
browse-clear = Clear
browse-show-results = Show results

## Sources: installed extensions, adding them, and repositories

sources-title = Sources
sources-tab-installed = Installed
sources-add = Add sources
sources-repos = Repositories
sources-browse = Browse
sources-settings = Settings
sources-remove = Remove
sources-cancel = Cancel
sources-no-extensions = No extensions are installed yet. Sources come in extensions.
sources-installed-text = Each extension holds one source or more. A source that is switched off stays installed, but leaves Browse.
sources-titles = { $count ->
    [0] No titles in your library
    [one] { $count } title in your library
   *[other] { $count } titles in your library
}
# $repo is the name or address of a repository.
sources-from = From { $repo }
sources-obsolete = No longer gets updates
# Opens the list of sources of one extension.
sources-own = { $count ->
    [one] Its source
   *[other] { $count } sources
}
sources-switch-on = Switch { $source } on
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] No titles
    [one] { $count } title
   *[other] { $count } titles
}
sources-remove-warning = { $titles } in your library use { $extension }. Without it they get no new chapters, and chapters not downloaded do not open. Move them to another source first.
sources-move-first = Move them first
sources-remove-anyway = Remove anyway
sources-in-use = { $count ->
    [one] { $count } title in your library uses it. Move it first, or remove it anyway.
   *[other] { $count } titles in your library use it. Move them first, or remove it anyway.
}
sources-remove-failed = It was not removed. Suwayomi said: { $cause }
sources-failed = That did not work. Suwayomi said: { $cause }

## Adding sources

sources-need-repo = A repository is needed first
sources-need-repo-text = Sources come in extensions, and extensions come from repositories: lists kept by other people. Add one, and what it offers shows up here.
sources-add-repo = Add a repository
sources-search = Search extensions
sources-language = Language
sources-languages-in-use = Languages you use
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = Languages you use ({ $languages })
sources-all-languages = All languages
sources-found = { $count ->
    [one] { $count } extension
   *[other] { $count } extensions
}
sources-found-left-out = { $count ->
    [one] { $count } extension
   *[other] { $count } extensions
}. { $left } with a content warning left out.
sources-hide-warned = Hide content warnings
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = The repositories did not answer just now, so this list may be old. { $cause }
sources-look-timeout = no answer in 30 seconds
sources-nothing-offered = The repositories offer nothing yet. Look again later, or check their addresses under Repositories.
sources-nothing-fits = Nothing fits. Try fewer words, or All languages.
sources-page = Page { $page } of { $pages }
sources-warning = Content warning
sources-warning-adults = Its titles are for adults only
sources-warning-some-adults = Some of its titles are for adults only
# That an extension is installed.
sources-installed = Installed
sources-install = Install
sources-install-failed = It did not install. Suwayomi said: { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi did not install it. Its repository may no longer have it: look for new versions and try again.
sources-install-unread = It was installed, but its sources could not be read: { $cause }
sources-languages-question = Installed. It has sources in { $count } languages. Which do you want?
sources-languages-others = The others stay installed but switched off. You can change this later under Installed.
sources-switch-on-chosen = Switch on
sources-browse-popular = Browse popular
sources-open = Open
sources-choose-language = Choose at least one language.

## The settings of one source

sources-settings-text = Settings of this source, kept in Suwayomi. Each change is saved right away.
sources-no-settings = This source has no settings.
sources-not-saved = Not saved. Suwayomi said: { $cause }

## Repositories

sources-repo-warning = Sources come in extensions, and extensions come from repositories. An extension is code written by other people, and it runs on the server, where Suwayomi is. Only add a repository you trust.
sources-repo-no-suggestions = Mangarove does not suggest any. A repository's address usually ends in index.min.json.
sources-repo-before = Before you add one
sources-repo-used = { $count ->
    [0] None of your extensions come from it
    [one] { $count } of your extensions comes from it
   *[other] { $count } of your extensions come from it
}
sources-repo-remove-hint = Remove this repository
sources-repo-what = What is a repository?
sources-repo-add-label = Add a repository by its address
sources-repo-add = Add
sources-repo-understood = I understand that extensions are code from other people, which runs on the server.
sources-repo-not-address = That is not a web address. A repository address starts with https://
sources-repo-added-already = That repository is added already.
sources-repo-unreadable = Suwayomi could not read a repository at that address. It said: { $cause }

## Names of the languages of extensions

sources-lang-many = Many languages
sources-lang-en = English
sources-lang-es = Spanish
sources-lang-es-419 = Spanish (Latin America)
sources-lang-fr = French
sources-lang-de = German
sources-lang-it = Italian
sources-lang-pt = Portuguese
sources-lang-pt-br = Portuguese (Brazil)
sources-lang-ru = Russian
sources-lang-uk = Ukrainian
sources-lang-pl = Polish
sources-lang-tr = Turkish
sources-lang-ar = Arabic
sources-lang-ja = Japanese
sources-lang-ko = Korean
sources-lang-zh = Chinese
sources-lang-zh-hans = Chinese (simplified)
sources-lang-zh-hant = Chinese (traditional)
sources-lang-id = Indonesian
sources-lang-vi = Vietnamese
sources-lang-th = Thai

## Moving one title to another source

moving-title = Move to another source
# $title is the title being moved.
moving-heading = Move { $title }
moving-text = Pick the same title in another source. Read chapters, bookmarks and categories come along.
moving-look-for = Title to look for
# $names are other names of the title, from AniList.
moving-other-names = Where this name finds nothing, also looks for { $names }.
moving-to-itself = A title cannot be moved to itself
moving-no-chapters-short = The new source has no chapters
moving-confirm = Move this title?
# Above the old and the new title.
moving-from = From
moving-to = To
moving-not-installed = Source not installed
moving-chapters = { $count } chapters
moving-plan-read = Chapters to mark as read: { $count }. Read in the old source: { $read }.
moving-plan-started = Started chapters that keep their page: { $count }.
moving-plan-bookmarks = Bookmarks that come along: { $count }.
moving-plan-leaves = The old title leaves your library. Chapters already downloaded from it stay on the server.
moving-no-chapters = The new source has no chapters for this title, so it cannot be moved there.
moving-use-in-list = Use this one in the move list
moving-move = Move title

## Moving many titles at once

moving-many-title = Move titles
moving-many-heading = { $count ->
    [one] Move { $count } title to other sources
   *[other] Move { $count } titles to other sources
}
moving-many-none = No titles to move.
# $titles are the first five titles.
moving-titles-and-more = { $titles } and { $count } more
moving-sources-order = Look in these sources, in this order
moving-sources-order-text = Each title is looked for in the first source; if it is not there, in the next. Nothing moves before you accept it.
moving-source-up = Move { $source } up
moving-source-down = Move { $source } down
moving-look = Look for them
moving-list-title = Moving titles
moving-list-empty = Nothing is being moved. Choose titles in the library and pick Move.
moving-list-count = { $count ->
    [one] { $count } title.
   *[other] { $count } titles.
}
moving-list-looking = Looking for { $count } more.
moving-list-summary = { $moved } moved, { $check } to check, { $missing } not found, { $failed } failed, { $skipped } skipped.
moving-accept-sure = Accept { $count } exact matches that keep every chapter
moving-clear = Clear the list
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, { $chapters } chapters, { $read } read
moving-looking = Looking…
moving-did-not-move = Did not move: { $why }
moving-skipped = Skipped
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, { $chapters } chapters
moving-candidate-author = { $source }, { $chapters } chapters, { $author }
moving-similar = A similar name
moving-missing = { $count } chapters missing
moving-other-matches = { $count ->
    [one] { $count } other match
   *[other] { $count } other matches
}
moving-moving = Moving…
moving-moved = Moved
moving-no-match = No match
moving-accept = Accept
moving-choose-another = Choose another
moving-by-hand = Look by hand
moving-skip = Skip
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = Not found. { $errors }
moving-not-in-sources = No title with this name in the chosen sources
moving-gone = The title is gone from Suwayomi
moving-source-no-answer = { $source }: no answer

## Texts for scripts

js-browse-failed = That did not work. Please try again.
js-browse-loading = Loading more titles
js-browse-the-end = No more titles
js-browse-hidden = Hidden from browsing. It still shows when moving a title.
js-browse-source-hidden = Left out of Latest titles. Show hidden brings it back.
js-browse-searched = Searched { $done } of { $total } sources
js-browse-found-in = Found in { $count } of { $total } sources
js-browse-no-exact = No exact match
js-browse-nothing = Nothing found. Try fewer words.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
    [one] { $count } looser result is under All results
   *[other] { $count } looser results are under All results
}
js-browse-no-answer = { $count } did not answer
js-browse-no-filters = This source has no filters.
js-browse-filters-failed = The filters did not load. Close this and try again.
js-browse-checking = Checking…
js-browse-save-as = Save this search as:
js-browse-save = Save
js-browse-updating = Updating…
js-browse-installing = Installing…
js-browse-installed = Installed
js-browse-try-again = Try again
js-browse-choose-language = Choose at least one language.
js-browse-remove-extension = Remove { $name }?
js-browse-remove = Remove
js-browse-saving = Saving…
js-browse-saved = Saved
js-browse-adding = Adding…
js-browse-add = Add
js-browse-remove-repo = Remove this repository?
js-browse-remove-repo-used = { $count ->
    [one] Remove this repository? The extension that came from it stays, but gets no more updates.
   *[other] Remove this repository? The { $count } extensions that came from it stay, but get no more updates.
}
js-browse-choose-source = Choose at least one source.
