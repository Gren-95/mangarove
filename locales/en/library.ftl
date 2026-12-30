# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = Library
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
    [one] Search { $count } title
   *[other] Search { $count } titles
}
library-search-label = Search titles
# The first category chip: titles of every category.
library-all = All
library-categories = Categories
library-edit-categories = Edit categories
library-select = Select
library-select-hint = Choose several titles to change at once
library-favourites = Favourites
library-other-titles = Other titles
library-favourite = Favourite
library-favourite-hint = Mark every selected title as a favourite
library-unfavourite = Not a favourite
library-unfavourite-hint = Take the favourite mark off every selected title
library-unread = Unread
library-not-started = Not started
library-downloaded = Downloaded
# Name of the filter menu of publishing status.
library-status = Status
# Name of the filter menu of sources.
library-source = Source
library-tags = Tags
library-sort-by = Sort by
library-sort-recent = Last read
library-sort-unread = Most unread
library-sort-added = Added
library-sort-title = Title

## The covers

library-duplicates = { $count ->
    [one] One title may be in your library twice
   *[other] { $count } titles may be in your library twice
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count } downloaded
library-tags-hint = Tap once for titles with a tag, again for titles without it.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = Selected titles
library-select-all = Select every title shown
library-all-shown = All shown
library-mark-read-hint = Mark every chapter read
library-mark-read = Read
library-mark-unread-hint = Mark every chapter unread
library-mark-unread = Unread
library-download-hint = Download unread chapters
library-download = Download
library-delete-downloads-hint = Delete downloaded chapters
library-delete-downloads = Delete downloads
library-refresh-hint = Ask the sources for new chapters
library-refresh = Refresh
library-move-hint = Move to other sources
library-move = Move
library-compare-hint = Compare two to six titles side by side
library-compare = Compare
library-remove-hint = Remove from the library
library-remove = Remove
library-done = Done
library-categories-hint = For every selected title. A half ticked box: only some have it.
library-download-text = The next unread chapters of every selected title.
library-next-5 = Next 5
library-next-10 = Next 10
library-all-unread = All unread

## An empty library, and searches that find nothing

library-empty = Your library is empty
library-empty-text = Find titles in your sources and add them, or bring back a library you had.
library-find = Find titles in Browse
library-restore = Had a library before? Restore a Suwayomi backup in Suwayomi's own page, under Settings, Backup.
library-none-filtered = No titles match these filters.
library-none = No titles match. Try fewer words or another category.

## Publishing status of a title, from its source

status-ongoing = Ongoing
status-completed = Completed
status-hiatus = On hiatus
status-cancelled = Cancelled
status-licensed = Licensed
status-unknown = Unknown status

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = Unread
library-chapters-bookmarked = Bookmarked
library-chapters-downloaded = Downloaded
library-chapters-device = On this device
library-chapters-by-source = Source order
library-chapters-by-number = Number
library-chapters-by-date = Upload date

## Texts the library's script fills in

js-library-selected = { $n } selected
js-library-undo = Undo
js-library-undo-failed = Undo did not work.
js-library-failed = That did not work. Please try again.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
    [one] { $count } title could not be changed: { $reason }
   *[other] { $count } titles could not be changed: { $reason }
}
js-library-not-refreshed = { $count ->
    [one] { $count } title could not be refreshed: { $reason }
   *[other] { $count } titles could not be refreshed: { $reason }
}
js-library-not-removed = { $count ->
    [one] { $count } title could not be removed: { $reason }
   *[other] { $count } titles could not be removed: { $reason }
}
js-library-not-queued = { $count ->
    [one] { $count } title could not be queued: { $reason }
   *[other] { $count } titles could not be queued: { $reason }
}
js-library-mark-read-question = { $count ->
    [one] Mark every chapter of { $count } title as read?
   *[other] Mark every chapter of { $count } titles as read?
}
js-library-mark-read = Mark as read
js-library-mark-unread-question = { $count ->
    [one] Mark every chapter of { $count } title as unread?
   *[other] Mark every chapter of { $count } titles as unread?
}
js-library-mark-unread = Mark as unread
js-library-delete-question = { $count ->
    [one] Delete the downloaded chapters of { $count } title from the server?
   *[other] Delete the downloaded chapters of { $count } titles from the server?
}
js-library-delete = Delete
js-library-compare-count = Choose two to six titles to compare.
js-library-refreshing = { $count ->
    [one] Refreshing one title in the background. The menu shows how far it is.
   *[other] Refreshing { $count } titles in the background. The menu shows how far it is.
}
js-library-removed = { $count ->
    [one] Removed { $count } title from the library.
   *[other] Removed { $count } titles from the library.
}
# $name is the category.
js-library-added-to = { $count ->
    [one] Added { $count } title to { $name }.
   *[other] Added { $count } titles to { $name }.
}
js-library-removed-from = { $count ->
    [one] Removed { $count } title from { $name }.
   *[other] Removed { $count } titles from { $name }.
}
js-library-downloading = { $count ->
    [one] Downloading for { $count } title. See Downloads.
   *[other] Downloading for { $count } titles. See Downloads.
}
library-continue-reading = Continue reading
library-resume-unread = { $count ->
    [one] One unread chapter
   *[other] { $count } unread chapters
}

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = Finished
finished-title = Finished titles
finished-count = { $count ->
    [one] { $count } finished title can move to { $shelf }
   *[other] { $count } finished titles can move to { $shelf }
}
finished-explain = You have read all of these, and they are complete. They leave the categories they are in now.
finished-why = You have read all of it, and it is complete.
# A hint on the button that moves one title.
finished-leaves = It leaves the categories it is in now
finished-move = Move to { $shelf }
finished-moved = Moved to { $shelf }.
finished-stay = Leave it here
finished-stay-all = Leave them where they are
