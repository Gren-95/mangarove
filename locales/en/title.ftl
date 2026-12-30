# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = Back
# The cover; it opens a larger view.
title-larger-cover = Larger cover
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = Start { $chapter }
title-continue = Continue { $chapter }
# Every chapter is read: from the last one again.
title-reread = Reread { $chapter }
title-in-library = In library
title-remove = Remove
title-remove-question = Remove this title from your library?
title-add = Add to library
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = This seems to be in your library already:
# After a title in that list: the source it is read from.
title-already-from = from { $source }
title-source-not-installed = source not installed
title-compare = Compare
title-refresh = Refresh
title-refresh-hint = Ask the source for new chapters
title-share = Share
title-share-hint = Share or copy the link
title-source-gone = The source of this title is no longer installed, so it gets no new chapters. Use Move to pick another one.

## Tabs: About, Comments, Other

title-tabs = More on this title
title-tab-about = About
title-tab-comments = Comments
title-tab-other = Other
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status } on { $source }
title-no-tags = No tags yet.
title-tag-in-library = Titles in your library tagged { $tag }
# A small search button after a tag.
title-tag-in-source = { $tag } in this source
title-tag-in-source-hint = Look for it in this source
# Unfolds the tags; $count is how many there are.
title-show-all = Show all { $count }
title-show-fewer = Show fewer
# Unfold and fold a long text.
title-more = More
title-less = Less
title-no-description = The source gives no description.
title-loading = Loading…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = Scores, reviews and forum threads can come from AniList. Switch that on in { $link }.
title-comments-off-link = Settings, under Automation
title-move = Move to another source
title-open-at-source = Open on the source's site
title-new-cover = New cover
title-new-cover-hint = Get the cover the source has now
title-categories = Categories
title-note = Note
title-note-hint = A note of your own on this title
title-edit-note = Edit
title-add-note = Add a note
title-note-example = Such as: stopped at the tournament
title-note-kept = Kept in Suwayomi, so every device shows it. The library search looks in notes too.
title-cancel = Cancel
title-save = Save
title-done = Done
# The larger cover.
title-cover-of = Cover of { $title }
# The name of the file when the cover is saved.
title-cover-file = { $title } cover

## Where the text comes from, such as "From AniList"

title-from = From { $source }

## AniList: names and facts in the About tab

title-also-called = Also called
title-all-names = All names
title-fewer-names = Fewer names
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $kind } from { $year }, { $status }
    [ky] { $kind } from { $year }
    [ks] { $kind }, { $status }
    [ys] From { $year }, { $status }
    [y] From { $year }
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = Story and art by { $names }
title-facts-story-and-art = Story by { $story }, art by { $art }
title-facts-story = Story by { $names }
title-facts-art = Art by { $names }
title-more-from-anilist = More from AniList
title-description = Description
title-tags = Tags
title-related = Related titles
title-similar = Similar titles
title-search-sources = Search your sources
title-name-opens-search = A name opens a search in your sources.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = Scores, reviews and forum threads about this title. Looking it up sends its name to AniList.
title-find-on-anilist = Find on AniList
title-mu-ask = The newest chapter out anywhere, and which groups translate this title. Looking it up sends its name to MangaUpdates.
title-find-on-mu = Find on MangaUpdates
# $name is the name that was looked for.
title-anilist-none = AniList knows no title called { $name }.
title-mu-none = MangaUpdates knows no title called { $name }.
title-which = Which of these is it?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
    [one] { $count } chapter
   *[other] { $count } chapters
}
# After a title found: other names it has.
title-candidate-also = also { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $kind } from { $year }
title-this-one = This one
title-another-name = Another name to look for
title-another-name-mu = Another name to look for on MangaUpdates
title-look-for-name = Look for this name
title-not-on-anilist = It is not on AniList
title-not-on-mu = It is not on MangaUpdates
title-open-on-anilist = Open on AniList
title-open-on-mu = Open on MangaUpdates
title-not-this = Not this title?
title-marked-not-on-anilist = Marked as not on AniList.
title-marked-not-on-mu = Marked as not on MangaUpdates.
title-look-again = Look again
title-anilist-down = AniList did not answer. The rest of Mangarove works as usual; try again later.
title-mu-down = MangaUpdates did not answer. The rest of Mangarove works as usual; try again later.
title-try-again = Try again

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = { $score } average score
title-readers = { $count } readers
title-reviews = Reviews
title-review = { $score }/100 by { $user }
title-review-helpful = { $score }/100 by { $user }, { $helpful } of { $rated } found it helpful
title-forum = Forum
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
    [one] { $replies } reply, last { $when }
   *[other] { $replies } replies, last { $when }
}
title-ago-today = today
title-ago-yesterday = yesterday
title-ago-days = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}
title-ago-months = { $count ->
    [one] { $count } month ago
   *[other] { $count } months ago
}
title-no-discussion = No reviews or threads yet.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = Newest chapter out: { $number }.
title-mu-newest-complete = Newest chapter out: { $number }, complete.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, at { $newest }.
title-mu-behind-by = Your source is { $count } behind
title-mu-has-it = Your source has it.
title-mu-no-number = MangaUpdates knows no chapter number yet.
# $groups is the list of groups.
title-mu-translated-by = Translated by { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (no longer)
title-mu-releases = Latest releases
title-mu-release = Chapter { $chapter }
title-mu-release-by = Chapter { $chapter } by { $groups }

## A chapter with no web page

title-not-on-web = Not on the web
title-no-web-page = No web page for this chapter
title-no-web-address = Its source does not give an address on the web.
title-back-to-chapter = Back to the chapter

## The chapter list

title-chapter-count = { $count ->
    [one] { $count } chapter
   *[other] { $count } chapters
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count } shown
title-newest-first = Newest first
title-oldest-first = Oldest first
title-groups = Groups
title-groups-hint = Choose and order the groups that translate this title
title-next-5 = Next 5
title-next-5-hint = Download the next 5 unread chapters
title-all-unread = All unread
title-all-unread-hint = Download all unread chapters
title-no-chapters = The source returned no chapters. Use Refresh to ask again.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
    [one] { $count } chapter of hidden groups not listed.
   *[other] { $count } chapters of hidden groups not listed.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
    [one] { $count } copy from another group not listed.
   *[other] { $count } copies from other groups not listed.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
    [one] { $count } note between chapters left out.
   *[other] { $count } notes between chapters left out.
}
title-show-notes = Show them
title-keep-notes = Always list them here
title-notes-kept = Notes between chapters are always listed for this title.
title-leave-notes-out = Leave them out as set
title-all-read = You have read every chapter.
title-none-match = No chapters match these filters.
# Where a chapter is missing.
title-look-elsewhere = Look in other sources

## Order and filters of the chapter list

title-order = Order
title-order-by = Order by
title-by-source = By source order
title-by-number = By number
title-by-date = By upload date
# The filters of the chapter list.
title-filter-unread = Unread
title-filter-bookmarked = Bookmarked
title-filter-downloaded = Downloaded
title-filter-device = On this device
title-select = Select
title-select-hint = Choose several chapters to change at once
title-where-stopped = Where I stopped
title-where-stopped-hint = Scroll to the chapter to read next
# Short for chapter, in the field for a chapter number.
title-chapter-short = Ch.
title-go-to-number = Go to chapter number
title-go-to = Go to chapter

## A chapter in the list

title-stopped-at-page = Stopped at page { $page }
title-bookmarked = Bookmarked
title-on-device = On this device
title-on-server = On the server
# A button that marks the chapter read or unread.
title-read-chapter = Read: { $chapter }
title-read-or-unread = Read or unread
title-more-for = More for { $chapter }

## Choosing several chapters

title-selected = Selected chapters
title-all-shown = All shown
title-all-shown-hint = Select every chapter shown
title-read = Read
title-mark-read = Mark read
title-unread = Unread
title-mark-unread = Mark unread
title-bookmark = Bookmark
title-unbookmark = Unbookmark
title-remove-bookmarks = Remove bookmarks
title-download = Download
title-download-to-server = Download to the server
title-keep-here = Keep here
title-keep-on-device = Keep on this device
title-delete = Delete
title-delete-from-server = Delete from the server

## The groups of a title

title-groups-about = When a chapter comes from several groups, reading goes on with the group read last. If it has no copy, the first group in this list is chosen. Hidden groups are left out of the list, reading and counts.
# Chapters with no group named by the source.
title-no-group = No group named
title-group-up = Move { $group } up
title-group-down = Move { $group } down
title-reset = Reset

## The menu of a chapter

title-chapter = Chapter
title-remove-bookmark = Remove bookmark
title-keep-next-5 = Keep this and the next 4 on this device
title-drop-from-device = Remove from this device
title-read-before = Mark all earlier chapters as read

## In scripts

js-title-show-notes = Show them
js-title-hide-notes = Hide them
js-title-failed = That did not work. Please try again.
js-title-added = Added to your library.
js-title-removed = Removed from your library.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }: marked as read
js-title-done-unread = { $name }: marked as unread
js-title-done-bookmark = { $name }: bookmarked
js-title-done-unbookmark = { $name }: bookmark removed
js-title-done-delete = { $name }: deleted from the server
js-title-done-download = { $name }: queued for download
js-title-marked-read = { $n ->
    [one] { $n } chapter marked as read
   *[other] { $n } chapters marked as read
}
js-title-no-such-chapter = There is no such chapter here.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
    [one] { $n } chapter
   *[other] { $n } chapters
}
js-title-delete-question = { $n ->
    [one] Delete { $n } chapter from the server?
   *[other] Delete { $n } chapters from the server?
}
js-title-delete = Delete
js-title-download-question = { $n ->
    [one] Download { $n } chapter to the server?
   *[other] Download { $n } chapters to the server?
}
js-title-download = Download
js-title-edit-note = Edit
js-title-add-note = Add a note
js-title-note-saved = Note saved
js-title-note-removed = Note removed
js-title-link-copied = Link copied
js-title-copy-link = Copy the link:
js-title-done = Done
js-title-new-cover = The cover is new
js-title-discussion-failed = The discussion did not load.
js-title-mu-failed = What MangaUpdates knows did not load.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = Mark them read
js-title-unlink-question = Unlink this title from { $name }? Progress is no longer sent there.
js-title-unlink = Unlink
js-title-remove-there-question = Also remove it from your list on { $name }?
js-title-remove-there = Remove it there too
js-title-keep-there = Keep it there

## Favourites

title-favourite = Favourite
title-favourite-hint = Mark or unmark this title as a favourite. It stays in its categories.
