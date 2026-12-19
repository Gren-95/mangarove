# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = Maintenance
# Link back to the Settings page.
maintenance-back = Settings
maintenance-intro = Upkeep of Suwayomi and of Mangarove. Most of it is rarely needed.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = Sections
# The row of links to the parts of the page.
maintenance-nav-backups = Backups
maintenance-nav-clearing = Clearing
maintenance-nav-version = Version
maintenance-nav-covers = Covers
maintenance-nav-attention = Needs attention
maintenance-nav-errors = Errors

## Maintenance: backups

maintenance-backup-heading = Backups of Suwayomi
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = A backup holds your library, categories, what was read and settings. { $warning } It goes straight to this device as a download and is not kept anywhere else.
maintenance-backup-intro-warning = It can also hold sign-ins to trackers, so keep it somewhere safe and do not share it.
# Opens the list of what goes into a backup.
maintenance-backup-choose = Choose what goes in
maintenance-backup-manga = Titles in the library
maintenance-backup-categories = Categories
maintenance-backup-chapters = Chapters and what was read
maintenance-backup-history = Reading history
maintenance-backup-tracking = Trackers
maintenance-backup-tracking-hint = May hold sign-ins to tracker sites.
maintenance-backup-client-data = Data of apps such as Mangarove
maintenance-backup-client-data-hint = Notes, hidden groups and other settings kept in Suwayomi.
maintenance-backup-server-settings = Suwayomi's settings
maintenance-backup-make = Make a backup
maintenance-backup-unreadable = This file is not a backup Suwayomi can read. It may be damaged, cut off, or from another app.
maintenance-restore-heading = Check or restore a backup
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = Choose a backup file. It is checked first; nothing changes until you restore it. Up to { $most } MB.
maintenance-restore-choose = Choose a backup file
maintenance-restore-start = Restore this backup
maintenance-restore-dialog-title = Restore this backup?
maintenance-restore-dialog-adds = Titles, categories and what was read in the backup are added to what Suwayomi has now.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }, and so do the data of apps such as Mangarove: notes, hidden groups and the like.
maintenance-restore-dialog-replace = Settings in the backup replace the ones Suwayomi has now
maintenance-restore-dialog-undo = This cannot be undone. Make a backup first if you may want things back as they are now.
maintenance-restore-cancel = Cancel
maintenance-restore-confirm = Restore

## Maintenance: clearing

maintenance-clearing-heading = Clearing
maintenance-clear-images-heading = Cached images
maintenance-clear-images-hint = Helps when pages or covers look broken or out of date, or to free space on the server.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = Clear
maintenance-clear-images-confirm = Clear cached images? Pages and covers kept from browsing are removed and fetched again from the sources when needed. Downloaded chapters and the covers of your library stay.
maintenance-clear-images = Clear cached images
maintenance-clear-browser-heading = Cookies and cache of the built-in browser
maintenance-clear-browser-hint = Suwayomi opens some sites in a browser of its own. Clearing it helps when a source keeps failing its site check, or asks to sign in again and again.
maintenance-clear-browser-confirm = Clear the cookies and cache of the built-in browser? Sign-ins at sources and passed site checks are forgotten.
maintenance-clear-browser = Clear cookies and cache

## Maintenance: the version of Suwayomi

maintenance-version-heading = Suwayomi version
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = Look for a newer version
maintenance-version-install = Installing a new version is up to whoever runs the server.
maintenance-version-unknown = Suwayomi does not answer, so its version is not known.

## Maintenance: covers

maintenance-covers-heading = Covers
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
    [one] { $count } cover kept, { $size }.
   *[other] { $count } covers kept, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = Downloaded chapters: { $size }. { $link }
maintenance-downloads-see = See Downloads
maintenance-covers-explain = Mangarove keeps a small copy of every cover for good, so a new cover at the source does not show up by itself. To get the new cover of one title, use New cover on its page, under Other.
# The button that confirms, in the question before it.
maintenance-covers-again-yes = Make again
maintenance-covers-again-confirm = Make all covers again? They are made again from Suwayomi as you browse, which is slower for a while.
maintenance-covers-again = Make all covers again

## Maintenance: titles that need attention

maintenance-attention-heading = Titles that need attention
# $cause is an error, often in English.
maintenance-attention-unread = The last check could not be read: { $cause }
maintenance-attention-none = Nothing needs attention.
maintenance-attention-hint = Move a title to another source, or refresh it to ask its source again.
maintenance-attention-move = Move
maintenance-attention-refresh = Refresh
# Under a title, why it needs attention.
maintenance-trouble-no-source = Its source is not installed
maintenance-trouble-no-chapters = It has no chapters
maintenance-trouble-failed-check = It failed in the last check for new chapters

## Maintenance: the last errors

maintenance-errors-heading = Last errors
maintenance-errors-none = No errors since Mangarove started.
maintenance-errors-count = { $count ->
    [one] { $count } error since Mangarove started
   *[other] { $count } errors since Mangarove started
}
maintenance-errors-hint = Addresses, keys and tokens are left out, so they can be shared in a report.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }, { $place }, { $times } times
# When the time of an error is not known.
maintenance-some-time = some time
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = a private title

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file } was written by a newer Mangarove (format { $found }, this one knows { $known }). What this version understands is used; the file as it was is kept as { $copy }.
# $cause is an error in English.
maintenance-file-damaged = { $file } could not be read ({ $cause }), so Mangarove started without it.
maintenance-file-damaged-kept = { $file } could not be read ({ $cause }), so Mangarove started without it. The file is kept as { $copy }.

## Maintenance: texts for the page's script

js-maintenance-backup-making = Making the backup. With a large library this can take a minute.
js-maintenance-backup-failed = The backup could not be made. Suwayomi may be busy or down. Please try again.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = Backup made: { $name }, { $size }. Keep it somewhere safe.
js-maintenance-file-too-big = { $name } is { $size }, more than a backup may be.
js-maintenance-checking = Checking { $name }…
js-maintenance-not-sent = The file could not be sent. Please try again.
js-maintenance-too-large = This file is too large to be a backup.
js-maintenance-no-answer = Suwayomi did not answer. Please try again.
js-maintenance-readable = { $name } is a backup Suwayomi can read.
# $list is a list of names.
js-maintenance-missing-sources = Sources it uses that are not installed: { $list }. Their titles come back, but get no new chapters until the source is installed.
js-maintenance-missing-trackers = Trackers it uses that are not signed in: { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = Waiting to start
js-maintenance-step-categories = Restoring categories
js-maintenance-step-manga = Restoring titles
js-maintenance-step-meta = Restoring the data of apps
js-maintenance-step-settings = Restoring settings
js-maintenance-step-other = Restoring
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }: { $done } of { $total }…
js-maintenance-restored = The backup is restored.
js-maintenance-restore-failed = Restoring failed partway. What was restored so far stays.
js-maintenance-sending = Sending the backup…
js-maintenance-restore-not-started = Restoring could not start. Please try again.
js-maintenance-cleared-images = Cached images are cleared.
js-maintenance-cleared-browser = Cookies and cache of the built-in browser are cleared.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = Looking…
js-maintenance-version-failed = Could not look for a newer version. Suwayomi may have no connection to the internet.
js-maintenance-newest = This is the newest version.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = A newer version is out: { $tag }.{ " " }
js-maintenance-what-is-new = What is new
js-maintenance-covers-again = Covers are made again as you browse.

## Downloads: the page

downloads-title = Downloads
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = Automation
downloads-stored-heading = On the server
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove stopped downloading by itself. { $why } Change the limit under { $link }.
downloads-own = { $count ->
    [one] Mangarove downloaded { $count } chapter of these by itself.
   *[other] Mangarove downloaded { $count } chapters of these by itself.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
    [one] Mangarove downloaded { $count } chapter of these by itself, of { $limit } at most.
   *[other] Mangarove downloaded { $count } chapters of these by itself, of { $limit } at most.
}
# $free and $total are sizes such as 120 GB.
downloads-disk = The disk has { $free } free of { $total }.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = The disk has { $free } free of { $total }, { $warning }.
downloads-disk-nearly-full = nearly full
downloads-stored-none = No chapters are downloaded.
downloads-stored-summary = { $count ->
    [one] { $count } chapter
   *[other] { $count } chapters
} of { $titles ->
    [one] { $titles } title
   *[other] { $titles } titles
}, { $read } of them read.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = Delete
downloads-delete-read-confirm = { $count ->
    [one] Delete { $count } chapter that you have read? Bookmarked ones stay.
   *[other] Delete { $count } chapters that you have read? Bookmarked ones stay.
}
downloads-delete-read-title = Delete read chapters
downloads-delete-read = Delete read
downloads-delete-all-confirm = { $count ->
    [one] Delete all { $count } chapter from the server?
   *[other] Delete all { $count } chapters from the server?
}
downloads-delete-all-title = Delete all downloads
downloads-delete-all = Delete all
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count ->
        [one] { $count } chapter
       *[other] { $count } chapters
    }
   *[other] { $count ->
        [one] { $count } chapter, { $read } read
       *[other] { $count } chapters, { $read } read
    }
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = Delete the read chapters of { $title }?
downloads-title-delete-read-label = Delete read chapters of { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-read = Read
downloads-title-delete-all-confirm = Delete every downloaded chapter of { $title }?
downloads-title-delete-all-label = Delete all downloads of { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-all = All

## Downloads: new chapters

downloads-new-heading = New chapters
downloads-new-who = Who downloads new chapters by themselves
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] Two things download chapters by themselves. { $suwayomi } can download new chapters as a check finds them, for the categories chosen here. These are Suwayomi's settings, so they count there too. { $mangarove } can keep the next chapters downloaded while you read, under { $link } (now off).
   *[other] Two things download chapters by themselves. { $suwayomi } can download new chapters as a check finds them, for the categories chosen here. These are Suwayomi's settings, so they count there too. { $mangarove } keeps the next { $ahead } chapters downloaded while you read, under { $link }.
}
downloads-new-suwayomi = Suwayomi downloads new chapters
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = As usual
downloads-include-always = Always
downloads-include-never = Never

## Downloads: the queue

downloads-queue-empty = Nothing is waiting.
downloads-queue-waiting = { $count } waiting
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count } waiting, { $failed }
downloads-queue-failed = { $count } failed
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. Paused.
downloads-queue-pause = Pause
# Starts the paused queue again.
downloads-queue-resume = Go on
downloads-queue-retry-all = Try all again
# The button that confirms, in the question before it.
downloads-queue-clear-yes = Clear
downloads-queue-clear-confirm = { $count ->
    [one] Take the { $count } chapter out of the queue?
   *[other] Take all { $count } chapters out of the queue?
}
downloads-queue-clear = Clear
downloads-queue-hint = Open a title to save chapters to the server.
downloads-queue-first-title = Download these first
downloads-queue-first = First
downloads-queue-cancel-title = Cancel all of this title
downloads-queue-cancel-label = Cancel all of { $title }
# After the name of a chapter that failed to download.
downloads-item-failed = · failed
downloads-item-failed-after = { $tries ->
    [one] · failed after { $tries } try
   *[other] · failed after { $tries } tries
}
downloads-item-retry = Try again
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = Earlier: { $chapter }
downloads-item-later = Later: { $chapter }
downloads-item-cancel = Cancel { $chapter }

## Downloads: texts for the page's script

js-downloads-not-done = That did not work. Please try again.

## Duplicates: the list

duplicates-title = Duplicates
duplicates-intro = Titles that are probably in your library twice, usually from two sources. Progress is then split, and both are checked for new chapters. Compare them and keep one: what was read comes along.
duplicates-none = No title seems to be in your library twice.
# Why titles are thought to be the same.
duplicates-same-name = Same name
duplicates-by-anilist = Other names match, says AniList
duplicates-similar = Similar names, less certain
duplicates-no-source = Source not installed
duplicates-unread = { $count } unread
duplicates-compare = Compare
# Marks a group as not being the same title.
duplicates-dismiss = Not the same

## Duplicates: comparing

duplicates-compare-title = Compare
duplicates-nothing-to-compare = Nothing to compare
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = Choose two to six titles of your library on { $link }.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = Open chapter
duplicates-open-from-each = from each
# Labels of the facts about each title.
duplicates-fact-source = Source
duplicates-fact-status = Status
duplicates-fact-author = Author
duplicates-fact-chapters = Chapters
duplicates-fact-newest = Newest
duplicates-fact-missing = Missing
duplicates-fact-read = Read
duplicates-fact-bookmarked = Bookmarked
duplicates-fact-downloaded = Downloaded
# The source of a title is not installed.
duplicates-not-installed = Not installed
duplicates-author-unknown = Unknown
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = None
duplicates-more-gaps = and { $count } more gaps
duplicates-date-unknown = date unknown
duplicates-today = today
duplicates-yesterday = yesterday
duplicates-days-ago = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}
duplicates-months-ago = { $count ->
    [one] { $count } month ago
   *[other] { $count } months ago
}
duplicates-years-ago = { $count ->
    [one] { $count } year ago
   *[other] { $count } years ago
}
duplicates-open = Open { $chapter }
duplicates-no-chapter = No chapter { $number } here
duplicates-keep-this = Keep this one

## Duplicates: keeping one

duplicates-keep-title = Keep one
duplicates-keep-heading = Keep this one?
duplicates-keep-counts = { $count ->
    [one] { $count } chapter, { $read } read
   *[other] { $count } chapters, { $read } read
}
# A title merged into the one kept, and its source.
duplicates-from = From { $title } ({ $source })
duplicates-from-no-source = From { $title } (source not installed)
duplicates-plan-read = Chapters to mark as read: { $count }.
duplicates-plan-started = Started chapters that keep their page: { $count }.
duplicates-plan-bookmarked = Bookmarks that come along: { $count }.
duplicates-plan-leaves = Its categories come along, and it leaves your library.
duplicates-plan-nothing-unread = Nothing read becomes unread.
duplicates-keep-no-chapters = This title has no chapters, so nothing can be merged into it. Keep another one.
duplicates-delete-downloads = { $count ->
    [one] Also delete the { $count } chapter downloaded from the others. Otherwise it stays on the server.
   *[other] Also delete the { $count } chapters downloaded from the others. Otherwise they stay on the server.
}

## Duplicates: texts for the page's script

js-duplicates-none = No title seems to be in your library twice.
