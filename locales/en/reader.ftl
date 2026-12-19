# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = Back
reader-chapters = Chapters
reader-auto = Scroll by itself
# Tooltip; (s) is the key for it.
reader-auto-key = Scroll by itself (s)
reader-bookmark = Bookmark this chapter
# Tooltip of the bookmark button.
reader-bookmark-short = Bookmark chapter
reader-keep = Keep on this device
reader-full = Full screen
# Tooltip; (f) is the key for it.
reader-full-key = Full screen (f)
reader-settings = Settings
reader-previous = Previous chapter
reader-next = Next chapter
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = Chapters and pages
# Tooltip of the page count; (c) is the key for it.
reader-count-key = Chapters (c)

## At the end of the last chapter

reader-end-finished = You finished this title.
reader-end-latest = That was the latest chapter.

## Pages and chapters that did not load

reader-failed-page = Page that did not load
reader-try-again = Try again
reader-try-all-again = Try all again
reader-stuck = The next chapter did not load.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = Scrolling by itself
reader-auto-stop = Stop scrolling
# Tooltips; the key is in brackets.
reader-auto-stop-key = Stop (s)
reader-slower = Slower
reader-slower-key = Slower (-)
reader-faster = Faster
reader-faster-key = Faster (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = Reading here
reader-hint-bars = Tap the page to show or hide the bars.
reader-hint-count = Tap the page count for the chapters.
reader-hint-gear = The gear has the settings, and keeping chapters on this device.
reader-hints-done = Got it

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = Go to a page, save or share it (g)
reader-page = Page
reader-close = Close
reader-go-to-page = Go to page
reader-go = Go
reader-save-page = Save this page
reader-share-page = Share this page
reader-page-error = The page could not be fetched. Please try again.

## Keyboard shortcuts, the list opened with ?

reader-keys = Keyboard shortcuts
reader-key-next = Next chapter
reader-key-previous = Previous chapter
reader-key-turn = In pages mode: turn the page
reader-key-down = Scroll down
reader-key-zoom = Zoom in, out, back
reader-key-auto = Scroll by itself, or stop
reader-key-speed = While scrolling by itself: faster, slower
reader-key-chapters = Chapters
reader-key-page = Go to a page
reader-key-full = Full screen
reader-key-bookmark = Bookmark the chapter
reader-key-back = Back to the title
reader-key-list = This list
reader-zoom-note = Zoom also with two fingers, a double tap, or Ctrl and the mouse wheel.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = No group named
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = Also from
# Description of a page picture for screen readers.
reader-page-alt = Page { $page } of { $total }
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = Chapter { $first } is missing at this source.
reader-gap-many = Chapters { $first } to { $last } are missing at this source.
reader-other-sources = Look in other sources

## A chapter that did not open

reader-source-said = The source said: { $cause }
reader-update-offer = An update for this source is available. It often fixes this.
reader-update = Update
reader-refresh = Refresh the chapter list
reader-open-title = Open the title
reader-move = Move to another source
# Back to the title's page.
reader-title = Title
reader-library = Go to library
reader-skip = Skip to the chapter after it
reader-refresh-on-title = Refresh the chapter list on the title page

## Texts the reader's script fills in

js-reader-page-retrying = Page { $n } did not load. Trying again…
js-reader-page-failed = Page { $n } did not load
js-reader-page-loading = Loading page { $n }…
js-reader-not-on-device = The next chapter is not on this device.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }: page { $page } of { $total }, chapters
js-reader-count-pair = { $shown }: pages { $first } and { $second } of { $total }, chapters
js-reader-bookmarked = Bookmarked
js-reader-bookmark-removed = Bookmark removed
js-reader-failed = That did not work. Please try again.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/min
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, page { $page } of { $total }
js-reader-go-to-page = Go to page (1 to { $total })
