# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $day } { $month }
# 1 Dec
date-day-mon = { $day } { $mon }
# 1 Dec, 14:05
date-day-mon-time = { $day } { $mon }, { $time }
# Tue 1 Dec
date-wd-day-mon = { $wd } { $day } { $mon }
# 1 December 2026
date-day-month-year = { $day } { $month } { $year }
# 1 Dec 2026
date-day-mon-year = { $day } { $mon } { $year }
# December 2026. $month_alone is the month's name standing alone (month-alone-N), for languages
# where it differs from the name after a day.
date-month-year = { $month } { $year }
# Tuesday, 1 December
date-weekday-day-month = { $weekday }, { $day } { $month }

month-1 = January
month-2 = February
month-3 = March
month-4 = April
month-5 = May
month-6 = June
month-7 = July
month-8 = August
month-9 = September
month-10 = October
month-11 = November
month-12 = December
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = January
month-alone-2 = February
month-alone-3 = March
month-alone-4 = April
month-alone-5 = May
month-alone-6 = June
month-alone-7 = July
month-alone-8 = August
month-alone-9 = September
month-alone-10 = October
month-alone-11 = November
month-alone-12 = December
month-short-1 = Jan
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Apr
month-short-5 = May
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Aug
month-short-9 = Sep
month-short-10 = Oct
month-short-11 = Nov
month-short-12 = Dec

# Monday is 1.
weekday-1 = Monday
weekday-2 = Tuesday
weekday-3 = Wednesday
weekday-4 = Thursday
weekday-5 = Friday
weekday-6 = Saturday
weekday-7 = Sunday
weekday-short-1 = Mon
weekday-short-2 = Tue
weekday-short-3 = Wed
weekday-short-4 = Thu
weekday-short-5 = Fri
weekday-short-6 = Sat
weekday-short-7 = Sun

## Words shared by many pages

common-library = Library
common-settings = Settings
common-to-top = Back to top
common-about = About
common-signed-in = Signed in as { $user }.
common-sign-out = Sign out
common-cancel = Cancel
common-ok = OK
common-show = Show
common-close = Close
common-try-again = Try again
common-go-to-library = Go to library
common-titles = { $count ->
    [one] { $count } title
   *[other] { $count } titles
}
common-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
common-hours = { $count ->
    [one] { $count } hour
   *[other] { $count } hours
}
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = { $count } unread

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = Skip to content
# Names the menu for screen readers.
common-nav-main = Main
common-show-categories = Show categories
common-show-categories-title = Show or hide the categories
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = { $waiting } waiting, { $failed } failed
common-downloads-failed = { $count } failed
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = More

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = Browse
place-updates = Updates
place-history = History
place-bookmarks = Bookmarks
place-downloads = Downloads
place-device = On this device
# The same in the bottom bar of phones: one short word.
place-device-short = Device
place-calendar = Calendar
place-stats = Statistics
place-favourites = Favourites

## Private categories and blurred covers, switched in the menu

common-hide-private = Hide private
common-hide-private-title = Put private categories out of sight again
common-show-private = Show private
common-show-private-title = Show private categories
common-blur-switch = Blur covers
common-blur-switch-title = Blur every cover, or show them again
# The dialog that shows private categories: for how long.
common-show-private-for = For
common-show-private-visit = This visit
# A title from a private category, opened while those are out of sight.
common-out-of-sight = Out of sight
common-out-of-sight-text = This is in a private category. Show private categories to open it.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = Anyone who can reach this address can use Mangarove.
common-open-warning = { $first } Set AUTH_USER and AUTH_PASSWORD_HASH for its own login, or put a proxy that asks for one in front of it. docs/reverse-proxy.md in Mangarove's repository says how.
common-open-warning-ok = I know

## Filters, the same on every page

# The button that opens the filters, and the panel it opens.
common-filters = Filters
common-filters-clear = Clear filters
# The choices of a filter, beside its name, such as Unread: any, only those, or without them.
common-filter-any = Any
common-filter-only = Only
common-filter-hide = Hide
common-filter-show = Show
# A filter that leaves out what $name says, while it is on.
common-filter-hidden = { $name }: hidden
common-filter-remove = Remove filter: { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = Default
common-filter-descending = { $name }, descending
common-filter-ascending = { $name }, ascending

## Keys, as About and the reader list them

common-key-right = Right arrow
common-key-left = Left arrow
common-key-down = Down arrow
common-key-up = Up arrow
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } or { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - and +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = Search the library
common-shortcut-next = Next chapter
common-shortcut-previous = Previous chapter
common-shortcut-scroll = Scroll by itself, or stop
common-shortcut-speed = Slower and faster while it scrolls
common-shortcut-leave = Leave the reader
common-letters-off = Keys with one letter or sign are off in the settings. The arrows, Space, Page Up, Page Down and Esc still work.

## About, in Settings

common-about-text = A fast web reader for your Suwayomi library.
common-about-keyboard = Keyboard
common-about-website = Website
# What changed in this version.
common-about-new = What is new
common-about-source = Source code
common-about-report = Report a problem
common-about-donate = Support Mangarove
common-about-license = Free software under the GPL-3.0 license.
# In place of Suwayomi's version.
common-about-not-answering = Not answering
common-about-untested = Mangarove was tested with Suwayomi builds { $oldest } to { $newest }, not { $version }. Most things should work; if something fails, please report it.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi did not understand: { $fields }. Its API changed; please report it.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = Not checked yet
common-dot-answering = Answers
common-dot-slow = Answers slowly
common-dot-unsure = Did not answer once
common-dot-failing = Does not answer
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, in { $seconds } s
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }: { $error }
common-dot-checked = { $state }. Checked { $date }

## Pages that did not load

common-failure-title = This page did not load
common-failure-unreachable = Mangarove cannot reach Suwayomi
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove reads everything through Suwayomi, and asked it at { $address } without an answer. Usually:
common-failure-down-starting = Suwayomi is not running, or still starting: that can take a minute.
common-failure-down-address = SUWAYOMI_URL points somewhere else. Inside a container, localhost is the container itself: use the name or address of Suwayomi's.
common-failure-down-login = Suwayomi asks for a login: set SUWAYOMI_AUTH, SUWAYOMI_USER and SUWAYOMI_PASSWORD.

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi did not answer
common-why-down-advice = Mangarove reads everything through Suwayomi, which may be restarting. Try again in a moment.
common-why-login = Suwayomi refused the login
common-why-login-advice = Suwayomi asks for a login, and did not accept the one Mangarove has. Check SUWAYOMI_AUTH, SUWAYOMI_USER and SUWAYOMI_PASSWORD on the server, then restart Mangarove.
common-why-unknown = This chapter no longer exists
common-why-unknown-advice = The chapter list of this title changed since this link was made. Open the title to find the chapter again.
common-why-gone = This chapter is gone at the source
common-why-gone-advice = The source removed or renumbered it. Refreshing the chapter list usually finds it again, under a new number.
common-why-source = The source has a problem
common-why-source-advice = Try again later, or move the title to another source.
# What went wrong at a source, in place of the error in code.
common-said-uninstalled = Its extension is not installed any more. Install it again under Browse, or move the title to another source.
common-said-slow = The site took too long to answer.
common-said-busy = The site asks for a pause: too many visits in a short time.
common-said-blocked = The site turned the visit away, often to check for robots.
common-said-login = The site wants you to sign in. That is done in the settings of the source.
common-said-gone = The site no longer has this.
common-said-broken = The site itself has a fault right now.
common-said-unreachable = The site cannot be found or reached. It may be down, or have moved.
common-said-empty = The source lists no chapters for this title.
common-said-changed = The site changed, and the extension cannot read it. An update of the extension usually fixes that.
common-said-unclear = Something went wrong at the source.
# Unfolds the error itself, in English.
common-said-details = Technical details

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = New chapters

## Texts for scripts

js-common-ok = OK
js-common-cancel = Cancel
js-common-failed = That did not work. Please try again.
js-common-pin-wrong = That PIN is not right.
js-common-pin-too-many = Too many wrong tries. Please wait a few minutes.
# Under a search field: the searches made before on this device.
js-common-recent = Recent searches
js-common-recent-clear = Clear
js-common-recent-remove = Remove { $search } from recent searches

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = Your manga library

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = Sign in
common-login-user = Name
common-login-password = Password
common-login-button = Sign in
common-login-wrong = That name and password do not match.
common-login-resting = { $minutes ->
    [one] Too many tries. Try again in { $minutes } minute.
   *[other] Too many tries. Try again in { $minutes } minutes.
}
# The form was sent from another site.
common-login-elsewhere = Sign in from Mangarove's own page.
common-login-failed = Signing in did not work: the server could not save the session. See its log.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = Sign in first.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = Sign in with { $provider }
common-login-oidc-down = { $provider } did not answer, so signing in through it does not work now. Try again later.
common-login-oidc-refused = { $provider } did not let you in, or signing in was stopped.
common-login-oidc-stale = That sign in was started elsewhere or too long ago. Start it again here.
common-login-oidc-token = { $provider } answered, but its answer did not check out. The server's log says why.
common-login-oidc-group = You are signed in there, but not in a group that may use Mangarove.
# On the login page after signing out.
common-login-signed-out = You are signed out.
common-updates-fresh = { $count ->
    [one] One title has new chapters
   *[other] { $count } titles have new chapters
}
common-find = Search everything
common-find-what = Titles, pages and settings
js-common-find-sources = Search all sources for “{ $text }”
