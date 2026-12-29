# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [one] Chapter { $first } is missing
   *[other] Chapters { $first } to { $last } are missing
}

## Saved searches, under Browse

other-search-needs-name = A saved search needs a name
other-searches-at-most = At most { $most } searches can be saved

## Favourites

favourites-title = Favourites
favourites-shown-as = Show favourites
favourites-by-category = By category
favourites-together = All together
favourites-none = No favourites yet. Mark a title with the star on its page, or choose several in the library with Select.
favourites-suwayomi-note = Favourites are kept by Mangarove. Suwayomi and its other apps do not show them.

## The setup walkthrough, on a first start

setup-title = Setting up Mangarove
setup-step = Step { $step } of { $steps }
setup-welcome = Welcome to Mangarove
setup-welcome-text = A few choices before you start. Each one has a choice made already, and all of them can be changed later in Settings.
setup-device-note = Language and theme are kept on this device, so each phone or computer can have its own.
setup-favourites = Favourites
setup-favourites-text = Mark the titles you like most with a star. They get a row of their own in each category, a filter, and a page that gathers them from every category, with new chapters first. A title stays in its categories.
setup-other-sites = Details from other sites
setup-other-sites-text = A title's page can show discussion, other names and details from AniList, and the newest chapter and groups from MangaUpdates. To find them, Mangarove sends the names of your titles to these sites.
setup-ready = Ready
setup-ready-text = That is all. Add sources under Browse to find titles, and look in Settings for downloads ahead, messages about new chapters and more.
setup-back = Back
setup-next = Next
setup-finish = Start reading

## Background work: a line in the menu, and pages that wait for it

work-dismiss = Hide this message
work-refreshing-one = Refreshing { $title }
work-refreshing = Refreshing titles: { $done } of { $total }
work-refreshed = { $count ->
    [one] Refreshed one title
   *[other] Refreshed { $count } titles
}
work-refresh-failed = { $count ->
    [one] One of { $total } not refreshed: { $reason }
   *[other] { $count } of { $total } not refreshed: { $reason }
}
work-refresh-failed-one = Not refreshed: { $reason }
work-refresh-failed-named = Not refreshed: { $title }. { $reason }
work-moving = Moving { $title }
work-moving-a-title = Moving a title
work-moved = Moved to the new source
work-move-failed = Not moved: { $reason }
work-looking = Asking the repositories for new sources
work-looked = The list of sources is up to date
work-look-failed = The repositories did not answer: { $reason }
work-downloading = Downloading chapters: { $done } of { $total }
work-downloaded = Downloads finished
work-wait-details = Getting details and chapters from { $source }
work-wait-chapters = Getting the chapters from { $source }
work-wait-note = This goes on if you leave the page, and the menu shows how far it is.
