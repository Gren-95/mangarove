# Settings: the page, the settings of this device and the reader, the menu, feeds, saved data.

## The page

settings-search = Search settings
settings-search-none = No settings match. Try another word.
# Names the row of links to the parts of the page, for screen readers.
# Parts of the page. Their heads also serve as links at the top.
settings-section-device = This device
settings-section-reader = Reader
settings-section-menu = Menu
settings-section-feeds = Feeds and dashboards
settings-section-data = Saved data
settings-section-about = About Mangarove
# Links at the top to parts named in full further down.

## This device and the reader

settings-device-note = Kept on this device only, in its cookies.
settings-reader-note = Also on this device only.
settings-start = Open the app on
settings-start-library = Library, as last left
# $name is the category's name.
settings-start-category = Library: { $name }
# A category that is out of sight or gone.
settings-start-a-category = A category
# In the reader: a box that keeps how the pages look for the title being read.
settings-own-layout = Keep these for this title only
# A language that is not fully translated yet. $language is its name.
settings-language-unfinished = { $language } (unfinished)

# Each setting, then its choices.
setting-lang = Language
# Follows the languages set in the browser.
setting-lang-auto = Automatic
# Each language by its name in that language.
setting-lang-en = English
setting-lang-de = Deutsch
setting-lang-ja = 日本語
setting-lang-et = Eesti
setting-lang-es = Español
setting-lang-pt-BR = Português (Brasil)
setting-lang-fr = Français
setting-lang-ru = Русский
setting-lang-zh-Hans = 简体中文
setting-lang-ko = 한국어
setting-lang-id = Bahasa Indonesia
setting-theme = Theme
setting-theme-system = System
setting-theme-light = Light
setting-theme-dark = Dark
setting-theme-black = Black
setting-theme-rustic = Rustic
setting-theme-emerald = Emerald
setting-accent = Accent colour
setting-accent-yellow = Yellow
setting-accent-orange = Orange
setting-accent-red = Red
setting-accent-pink = Pink
setting-accent-purple = Purple
setting-accent-blue = Blue
setting-accent-teal = Teal
setting-accent-green = Green
setting-accent-own = Your own
setting-pattern = Background pattern
setting-pattern-mangrove = Mangrove
setting-pattern-manga = Manga
setting-pattern-cats = Cats
setting-pattern-night = Night
setting-pattern-waves = Waves
setting-pattern-hemp = Hemp leaf
setting-pattern-dots = Dots
setting-pattern-cushion = Cushion
setting-pattern-paper = Paper
setting-pattern-off = None
setting-strength = Pattern strength
setting-strength-25 = 25%
setting-strength-50 = 50%
setting-strength-75 = 75%
setting-strength-100 = 100%
setting-strength-125 = 125%
setting-strength-150 = 150%
setting-strength-175 = 175%
setting-strength-200 = 200%
settings-accent-own = Your colour
settings-accent-adjusted = Made a little lighter or darker in places, so text on it and next to it stays readable.
# Behind the pages, in the reader.
setting-readerbg = Background
setting-readerbg-theme = Theme
setting-readerbg-black = Black
setting-readerbg-grey = Grey
setting-readerbg-white = White
setting-quality = Image quality
setting-quality-original = Original
setting-quality-medium = Medium
setting-quality-low = Low
setting-quality-grey = Grey, screen size
setting-mode = Reading mode
setting-mode-strip = Long strip
setting-mode-single = One page
setting-mode-double = Two pages
setting-direction = Direction
setting-direction-rtl = Right to left
setting-direction-ltr = Left to right
setting-width = Page width
setting-width-narrow = Narrow
setting-width-normal = Normal
setting-width-wide = Wide
setting-width-full = Full
setting-gap = Gap between pages
setting-gap-none = None
setting-gap-small = Small
setting-gap-large = Large
setting-ahead = Load the next chapter
setting-ahead-early = Early
setting-ahead-late = Near the end
# What a tap does in the long strip of the reader.
setting-tap = A tap on the page
setting-tap-bars = Shows the bars
setting-tap-scroll = Scrolls
settings-tap-note = Down in the lower half of the screen, up near the top. In between, a tap shows the bars.
setting-bars = Bars at the top and bottom
setting-bars-hide = Hide while scrolling
setting-bars-keep = Always show
setting-covers = Cover size
setting-covers-small = Small
setting-covers-medium = Medium
setting-covers-large = Large
# The order of the chapters on a title's page.
setting-chapters = Chapter list of a title
setting-chapters-new = Newest first
setting-chapters-old = Oldest first
# Scrolling by itself in the reader. The choices are numbers of screens.
setting-speed = Auto-scroll: speed, in screens a minute
setting-speed-2 = 2
setting-speed-4 = 4
setting-speed-6 = 6
setting-speed-10 = 10
setting-speed-16 = 16
# Scrolling by itself, at the end of a chapter.
setting-autostop = Auto-scroll: at the end of a chapter
setting-autostop-never = Go on
setting-autostop-chapter = Stop
# Whether Mangarove and Suwayomi can be reached.
setting-check = Check the connection
setting-check-off = Off
setting-check-30 = Every 30 seconds
setting-check-60 = Every minute
setting-check-300 = Every 5 minutes
setting-blur = Blur covers
setting-blur-off = Off
setting-blur-on = On
setting-blur-manual = Switch in the menu
# How buttons look.
setting-labels = Buttons
setting-labels-both = Icon and text
setting-labels-icons = Icon only
setting-brightness = Brightness
setting-brightness-100 = Full
setting-brightness-80 = 80%
setting-brightness-60 = 60%
setting-brightness-40 = 40%
setting-warm = Warm filter
setting-warm-off = Off
setting-warm-low = Light
setting-warm-high = Strong
setting-trim = Cut off empty borders
setting-trim-off = Off
setting-trim-on = On
setting-awake = Keep the screen on
setting-awake-on = On
setting-awake-off = Off
setting-letters = Keys with one letter or sign, such as n and ?
setting-letters-on = On
setting-letters-off = Off
setting-select = Text selection
setting-select-on = Allowed
setting-select-touch = Mouse only
setting-select-off = Off
setting-totop = Back to top button on long pages
setting-totop-on = On
setting-totop-off = Off
settings-hidden = Hidden from browsing
settings-hidden-about = Titles you hid while browsing. They stay out of sources and searches, but still show when moving a title.
settings-hidden-none = No titles hidden.
settings-hidden-count = { $count ->
    [one] One title hidden
   *[other] { $count } titles hidden
}
settings-hidden-untitled = Untitled
settings-hidden-show = Show again
js-settings-hidden-count = { $count ->
    [one] One title hidden
   *[other] { $count } titles hidden
}

# The reader's settings in groups that fold.
group-pages = Pages
group-light = Light
group-images = Image quality and loading
group-scroll = Scrolling
group-screen = Screen and keys

## What a folded group says is chosen in it, such as "Long strip, Normal width, No gap".
## $value is the value of the setting, as in the code: the variants name every one.

settings-summary-width = { $value ->
    [narrow] Narrow width
    [wide] Wide width
    [full] Full width
   *[normal] Normal width
}
settings-summary-gap = { $value ->
    [small] Small gap
    [large] Large gap
   *[none] No gap
}
# $value is a number: 100 is full.
settings-summary-brightness = { $value ->
    [100] Full brightness
   *[other] { $value }% brightness
}
settings-summary-warm = { $value ->
    [low] Light warm filter
    [high] Strong warm filter
   *[off] No warm filter
}
settings-summary-readerbg = { $value ->
    [black] Black background
    [grey] Grey background
    [white] White background
   *[theme] Theme background
}
settings-summary-quality = { $value ->
    [medium] Medium quality
    [low] Low quality
    [grey] Grey, screen size quality
   *[original] Original quality
}
settings-summary-trim = { $value ->
    [on] Borders cut off
   *[off] Borders kept
}
settings-summary-ahead = { $value ->
    [late] Next chapter near the end
   *[early] Next chapter early
}
settings-summary-speed = { $count ->
    [one] { $count } screen a minute
   *[other] { $count } screens a minute
}
settings-summary-autostop = { $value ->
    [chapter] Stops at the end
   *[never] Goes on at the end
}
settings-summary-tap = { $value ->
    [scroll] Taps scroll
   *[bars] Taps show the bars
}
settings-summary-bars = { $value ->
    [keep] Bars always shown
   *[hide] Bars hide while scrolling
}
settings-summary-awake = { $value ->
    [off] Screen may sleep
   *[on] Screen stays on
}
settings-summary-letters = { $value ->
    [off] Letter keys off
   *[on] Letter keys on
}
settings-summary-select = { $value ->
    [on] Text selection on
    [off] Text selection off
   *[touch] Text selection off on touch screens
}

## The reader's short settings, in a dialog

settings-reader-dialog = Reader settings
# The tabs of the reader settings, beside Pages, Light and Scrolling: short, six share a phone.
settings-tab-images = Images
settings-tab-screen = Screen
settings-tab-more = More
settings-reader-at-source = Open this chapter on the source's site
settings-reader-keys = Keyboard shortcuts
settings-reader-all = All settings

## The menu

settings-menu-note = Order the places in the menu, and hide the ones you do not use. On phones the first three are in the bottom bar.
# For screen readers. $place is a place in the menu.
settings-menu-up = Move { $place } up
settings-menu-down = Move { $place } down
settings-menu-reset = Reset
settings-menu-save = Save

## Feeds and dashboards

settings-feeds-note = Feed readers and dashboards cannot sign in, so they get an address with a long secret key in it. It only opens the feed, the status and covers, only for reading.
settings-feeds-address = Address
settings-feeds-copy = Copy
settings-feeds-updates = New chapters, as an Atom feed
# $group and $category are bits of an address, as code.
settings-feeds-updates-options = Add { $group } for one entry per title, or { $category } for one category:
settings-feeds-calendar = Expected and released chapters, as a calendar
settings-feeds-calendar-note = Subscribe to it in Google Calendar, Apple Calendar or Thunderbird. { $category } works here too.
settings-feeds-status = Status for dashboards, as JSON
settings-feeds-renew = Make a new one
settings-feeds-renew-confirm = Make a new address? The old one stops working.
settings-feeds-remove = Remove
settings-feeds-remove-confirm = Remove the address? Feeds and dashboards stop working.
settings-feeds-make = Make an address

## Saved data

settings-data-note = The settings of this device and of automation, in one file: to keep, or to carry to another device or another Mangarove.
settings-data-export = Export
settings-data-import = Import
settings-data-backups = Backups
settings-data-backups-note = Mangarove keeps its own data in its data folder: automation, which downloads it made itself, titles being moved, the feed key and small covers. Copy that folder to back it up. Reading progress, categories, notes and the library itself are kept by Suwayomi, so back up Suwayomi too.
settings-data-maintenance = Back up Suwayomi, and other maintenance
settings-setup-again = Setup walkthrough
settings-setup-again-note = The questions of a first start: language, theme, favourites and details from other sites.
settings-setup-again-button = Go through it again

## About

# $link is the link to Maintenance below.
settings-about-maintenance = The Suwayomi version, newer ones, clearing caches and the last errors are on { $link }.
settings-about-maintenance-link = Maintenance

## Texts for scripts

js-settings-import-not-settings = This is not a settings file of Mangarove.
js-settings-import-newer = This file comes from a newer Mangarove. Update this one first.
js-settings-import-confirm = Replace the settings of this device and of automation with the ones in this file?
js-settings-import-replace = Replace
js-settings-import-refused = The automation settings in this file were not accepted, so nothing was changed.
js-settings-pin-failed = That did not work. Show private categories first, then try again.
js-settings-pin-remove-confirm = Show private categories without a PIN from now on?
js-settings-pin-remove = Remove PIN
js-settings-back = Back to Settings
js-settings-tracker-not-ours = This sign in was not started from this page. Start it again in Settings.
settings-look = Preview
settings-look-at = Preview { $name }
settings-look-before = Previous theme
settings-look-after = Next theme
settings-look-use = Use this
