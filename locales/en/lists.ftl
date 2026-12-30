# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = Updates
lists-updates-none-unread = No unread chapters here.
lists-updates-none = No new chapters yet. Use Check now to look for some.
lists-show-older = Show older
lists-unread-only = Unread only
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (read)
# After the chapters shown of a title: how many more there are.
lists-more = { $count } more
lists-titles = { $count ->
    [one] { $count } title
   *[other] { $count } titles
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first } to { $last }
lists-all-chapters = { $count ->
    [one] All { $count } chapter
   *[other] All { $count } chapters
}
lists-read = Read
lists-read-again = Read again
# Headings of the days in Updates and History.
lists-today = Today
lists-yesterday = Yesterday

## Checking for new chapters, at the top of Updates

lists-checking = Checking { $finished } of { $total }
lists-stuck = No progress for { $time }: waiting on { $title } ({ $source }).
lists-stuck-unknown = No progress for { $time }.
lists-stuck-hint = A source that never answers holds up its other titles, and Suwayomi does not give up on it. Stop the check; if it happens again, restart Suwayomi.
# $date is like "1 Dec, 14:05".
lists-last-checked = Last checked { $date }
lists-not-checked = Not checked yet
lists-check-now = Check now
lists-check-stop = Stop
lists-failed = { $count ->
    [one] { $count } title could not be checked
   *[other] { $count } titles could not be checked
}
lists-failed-move-all = Move all of them
lists-failed-move = Move

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = What is checked, and how often
# Next to the heading above, after a dot.
lists-checked-never = never by itself
lists-checked-every = every { $hours } hours
# $date is like "1 Dec, 14:05".
lists-checked-every-next = every { $hours } hours, next about { $date }
lists-checked-in-suwayomi = These are Suwayomi's settings, so they count there too.
lists-check-by-itself = Check by itself
# Choices for how often Suwayomi checks.
lists-check-never = Never
lists-check-daily = Daily
lists-check-weekly = Weekly
lists-check-every = Every { $hours } hours
lists-leave-out = Leave out titles that are
lists-leave-out-completed = Completed
lists-leave-out-not-started = Not started
lists-leave-out-unread = Still with unread chapters
lists-categories = Categories
# A button next to each category.
lists-check-category = Check
lists-check-only = Check only { $category } now
lists-skipped = Left out of the last check
# Why a title was left out. Several reasons are joined with lists-skipped-separator, and the first
# letter of the whole is made a capital where the script has capitals.
lists-skipped-in-category = in { $category }, which is never checked
lists-skipped-completed = completed
lists-skipped-not-started = not started
lists-skipped-unread = has unread chapters
# Between two reasons, spaces kept by the quotes.
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = Not in the library
lists-skipped-by-suwayomi = Left out by Suwayomi

## History and Bookmarks

lists-history = History
lists-history-none = Chapters you read show up here.
# Button in History: reads on in this title.
lists-continue = Continue { $title }
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, page { $page }
lists-bookmarks = Bookmarks
lists-bookmarks-none = Bookmark a chapter from its menu or from the reader to find it here.

## Scripts on these pages

js-lists-failed = That did not work. Please try again.

## Statistics

stats-title = Statistics
# Under the big numbers at the top; $count is that number.
stats-this-week = chapters this week
stats-this-month = this month
# Under the numbers of this week and this month, to compare: 120 last week.
stats-last-week = { $count } last week
stats-last-month = { $count } last month
stats-total = read in all
stats-finished = { $count ->
    [one] title finished
   *[other] titles finished
}
stats-streak = You read something { $count } days in a row.
stats-chart-days = Chapters read each day, the last { $days } days
stats-chart-weeks = Chapters read each week, the last { $weeks } weeks
stats-chart-months = Chapters read each month, the last { $months } months
stats-group-by = Group by
stats-by-day = Day
stats-by-week = Week
stats-by-month = Month
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }: { $count ->
    [one] { $count } chapter
   *[other] { $count } chapters
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = Week of { $date }: { $count ->
    [one] { $count } chapter
   *[other] { $count } chapters
}
# $from and $to are like "14:00".
stats-bar-hour = { $from } to { $to }: { $count ->
    [one] { $count } chapter
   *[other] { $count } chapters
}
stats-today = Today
stats-nothing-in-time = Nothing read in this time yet.
stats-as-table = Show as a table
# Column headings of the tables under the charts.
stats-column-chapters = Chapters
stats-column-hour = Hour
stats-by-hour = By time of day
stats-by-weekday = By day of the week
stats-top-titles = Read most
stats-top-sources = Sources read most
stats-top-tags = Tags read most
stats-nothing-yet = Nothing read yet.
stats-only-last-reading = Suwayomi keeps only the last time each chapter was read. A chapter read again counts on that later day, and earlier readings are not counted.
stats-marked-together = Chapters marked read many at once are in the totals and the lists, but not in the charts, as nobody knows when they were read.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = Calendar
calendar-which-titles = Which titles
calendar-whole-library = Whole library
calendar-estimated = Sources publish no dates, so coming chapters are estimated from earlier ones.
# $time is like "14:05".
calendar-worked-out = Worked out at { $time }.
calendar-legend = How to read the covers
calendar-legend-sure = keeps to its day
calendar-legend-rough = around then
calendar-legend-out = out
calendar-this-week = This week
calendar-earlier-this-week = Earlier this week
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = Weeks
calendar-previous-week = Previous week
calendar-next-week = Next week
calendar-week-range = { $from } to { $to }
calendar-week-empty = Nothing came out or is expected in this week.
# Over today's column, in place of the weekday.
calendar-today-heading = Today
calendar-nothing-due = Nothing due
calendar-nothing = No title comes out regularly enough to estimate yet. Titles need a few releases first.
calendar-late = Expected earlier
calendar-days-late = { $count ->
    [one] { $count } day late
   *[other] { $count } days late
}
# What is expected of a title.
calendar-chapter = Chapter { $number }
calendar-next-chapter = Next chapter
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
    [one] { $count } chapter
   *[other] { $count } chapters
}
# A chapter that came out, for screen readers.
calendar-out = out

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = around then
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = every { $weekday }
calendar-every-weeks = every { $count } weeks
calendar-every-days = every { $count } days
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }, every { $count } days
calendar-around-day = around { $day }
calendar-today = today
calendar-tomorrow = tomorrow
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = Next chapter: { $when }
calendar-next-late = Next chapter: expected earlier, { $day }

## On this device

offline-title = On this device
# After the reason there is no connection, such as "This device has no network."
offline-still-works = You can read what is kept here; your progress is sent later.
offline-try-again = Try again
# Shown in place of a page when the server is away and there is no copy of it.
offline-lost-title = Not connected
offline-lost-waiting = The page opens by itself once the server answers. Pages you opened before still show from the menu, as they last were.
offline-empty = Nothing here yet. Open the menu of a chapter and choose Keep on this device.
offline-remove-read = Remove read chapters
offline-remove = Remove from this device
offline-space = Space on this device
offline-limit = Keep at most
offline-no-limit = No limit
offline-when-full = When that is reached
offline-full-stop = Stop and say so
offline-full-oldest = Remove the oldest read ones
offline-drop-read = Remove a chapter from this device once it is read

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove has moved
offline-moved-heading = Mangarove has a new address
offline-moved-text = Taking you there now. Chapters kept on this device stay at the old address; keep them again there.
offline-moved-go = Go now

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = This device has no room left to save that. Remove some chapters kept on it.
js-lists-device-full = There is no room left on this device.
# While a chapter is saved: $done of $total pages.
js-lists-saving = Saving { $name }: { $done } of { $total }
js-lists-cannot-keep = This browser cannot keep chapters.
js-lists-limit-reached = The limit for this device is reached. Change it under On this device.
js-lists-limit-reached-some = The limit for this device is reached: { $kept } of { $count } chapters were saved. Change it under On this device.
js-lists-saved = { $n ->
    [one] Saved on this device
   *[other] { $n } chapters saved on this device
}
js-lists-saving-stopped = Saving stopped. { $kept } of { $count } chapters were saved.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
    [one] { $count } chapter, { $size }
   *[other] { $count } chapters, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = { $kept } kept.
js-lists-space-limit = { $kept } kept of { $limit } at most.
js-lists-space-left = { $kept } kept, { $left } left for this site.
js-lists-space-limit-left = { $kept } kept of { $limit } at most, { $left } left for this site.
# Why the page asked for could not be loaded.
js-lists-offline-network = This device has no network.
js-lists-offline-unreachable = The server cannot be reached. Away from home, the VPN may be off.
js-lists-offline-down = The server answers, but Mangarove is not running.
js-lists-offline-slow = The server is taking too long.
# After one of the reasons above, on a copy of a page; $when is like "Tue, 14:05".
js-lists-copy = This is how the page was: { $when }.
js-lists-try-again = Try again
# A button to On this device; $count chapters are kept there.
js-lists-lost-kept = Read what is kept here ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = No network. Chapters kept on this device still open.
js-lists-connection-unreachable = Cannot reach the server. Chapters kept on this device still open.
js-lists-connection-suwayomi = Suwayomi is not answering. Pages already open still work.
js-lists-connection-signin = Your sign in has ended.
js-lists-sign-in = Sign in
js-lists-connection-ok = Mangarove and Suwayomi answer.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = Connection, checked at { $time }: { $state }

## Categories, a section of Settings

categories-title = Categories
categories-kept-in-suwayomi = Kept in Suwayomi, for every device.
categories-new = New category
categories-add = Add
categories-none = Add a category to sort your library.
categories-choose-icon = Choose an icon
categories-is-private = Private: its titles stay out of sight until shown
categories-make-private = Make private
categories-order = Order of { $category }
categories-order-hint = Drag, or use the up and down keys
categories-more = More for { $category }
categories-not-private = Stop being private
categories-use-finished = Use for finished titles
categories-not-finished = Stop using for finished titles
categories-is-finished = For finished titles
categories-rename = Rename
categories-delete = Delete
# The dialog for choosing the icon of a category.
categories-icon = Icon
categories-icon-where = Shown next to the category in the menu.
categories-no-icon = No icon
js-lists-category-new-name = New name for { $name }
js-lists-category-rename = Rename
js-lists-category-delete-sure = Delete "{ $name }"? Its titles stay in your library.
js-lists-category-delete = Delete
js-lists-category-icon-for = Icon for { $name }

## Private categories, a section of Settings

privacy-title = Private categories
privacy-about = Titles in a private category stay out of the library, Updates, History, Bookmarks, Downloads, feeds and messages until you choose Show private in the menu. Mark a category as private with the lock next to it under Categories.
privacy-no-protection = This keeps things out of sight on a shared screen. It is no protection: once shown, the titles are sent as usual, and Suwayomi itself shows everything.
privacy-change-pin = Change the PIN
privacy-ask-pin = Ask for a PIN before showing them
privacy-new-pin = New PIN
privacy-pin = PIN
privacy-save = Save
privacy-no-pin = No PIN
privacy-show-first = Show private categories first to change this.
js-lists-category-moved = { $name } is now number { $place }
