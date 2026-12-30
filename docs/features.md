# Features

A tour of Mangarove, one part of the site at a time. Every picture here comes from the test
stand-in, with made-up titles and plain placeholder covers and pages.

**One reader.** Mangarove is made for one person. Suwayomi keeps one library and one record of what
was read, so everyone who opens the same Mangarove shares them. Mangarove does not build accounts on
top of that: it would mean keeping a second copy of everything Suwayomi already does well. For
several people, run one Suwayomi and one Mangarove for each.

**Fast.** The server sends finished HTML, with a few KB of JavaScript on top, so pages show at once
even on a slow phone. A [speed budget](development.md#the-speed-budget) in the tests keeps it so.

- [Library](#library)
- [Favourites](#favourites)
- [A title's page](#a-titles-page)
- [Reader](#reader)
- [Browse and search](#browse-and-search)
- [Sources](#sources)
- [Updates](#updates)
- [History and bookmarks](#history-and-bookmarks)
- [Calendar](#calendar)
- [Statistics](#statistics)
- [Duplicates](#duplicates)
- [Downloads](#downloads)
- [Background work](#background-work)
- [Settings](#settings)
- [Private categories](#private-categories)
- [Maintenance](#maintenance)
- [More](#more)
- [On a phone](#on-a-phone)

## Library

![The library: a grid of placeholder covers with unread counts, filters above, and categories in the sidebar](screenshots/library.webp)

- **Categories, sorting, instant search, and filters** for unread, not started, downloaded, status,
  source and tags. They open from one button, the same on every page, and what is on shows as chips to
  tap away. All of it is kept in the address, and remembered on the device.
- **Sidebar.** Categories fold under the library and can have an icon; the other places can be
  reordered and hidden. Phones get a bottom bar instead.
- **Continue reading:** the titles read last that have more to read, one tap from the reader.
- **Search everything** with Ctrl+K or from the menu: titles, pages and parts of Settings.
- **Finished titles:** one that is complete and read to the end can move to the category for finished
  titles, out of its others. It is suggested on its page, after its last chapter and, for all of them
  together, above the library. The category is the one marked for it in Settings, Categories, else one
  called Finished or Completed; without either, one is made. Titles in private categories are left out.
- **Select** several titles to change them at once: categories, mark read or unread, download,
  refresh, move to another source, compare, or remove from the library.
- A hint shows when titles are probably [in the library twice](#duplicates).

## Favourites

Off until chosen, in the setup walkthrough or in **Settings > Automation > Favourites**. A star on a
title's page (or **Select** in the library, for several) marks it as a favourite. The title stays in
its categories; the mark is kept among the title's metadata in Suwayomi, so every device shares it,
but Suwayomi and its other apps do not show it.

- **In the library**, favourites come first, under their own heading in every category, with a star
  on the cover; the **Favourites** filter shows only them.
- **Favourites** in the menu gathers them from every category: by category or all together, those
  with new chapters first, the newest first among them.
- **Automation** can keep more chapters downloaded ahead for favourites, and tell only about their
  new chapters ([Automation](automation.md)).

## A title's page

![A title's page: cover, Continue button, tags and description on the left, the chapter list with filters on the right](screenshots/title.webp)

- **Continue** where you stopped, chapters newest or oldest first, filters for unread, bookmarked,
  downloaded and kept on this device, and a box to jump to a chapter number.
- **Swipe** a chapter to the left to mark it read or unread, with Undo. In the app on the home screen,
  pulling the page down refreshes the title.
- **Select** chapters to mark them read or unread, bookmark, download, delete, or keep on the
  device at once.
- **Groups and missing chapters.** When a source has a chapter from several groups, reading stays
  with the group read last, and the reader offers the other copies. Lists show such a chapter once. Order and hide groups per title;
  a chapter counts once everywhere. Gaps such as "Chapters 41 to 43 are missing" show in the list and
  in the reader, with a way to look in other sources.
- **Notes between chapters.** Chapters such as 45.5, and chapter 0, are often only a note: a break,
  a delay, a teaser. Settings > Automation > Chapters can leave them out once a later chapter is out
  or the title is finished: "Only notes" (one to three pages, or named as a break, notice, teaser and
  the like; side stories and prologues stay) or "All of them". They then stop counting as unread,
  are skipped by Continue, the reader and downloading ahead, and wait behind "Show them" in the list.
  Nothing is marked read in Suwayomi, and a title can always list them.
- **A note of your own**, links to the source's site, sharing, and the cover in full size.
- **Categories** have a button beside "In library", which names those the title is in. Adding, removing and
  ticking show at once and are saved behind the page.
- **Move a title.** Switch to another source and keep read chapters, bookmarks and categories.
  Many titles can be moved at once, from a source in Browse.
- **More from AniList.** The score, reviews by readers and the latest forum threads, linked to
  AniList. Off until switched on under Automation, as it sends names of titles to AniList; even then
  a title is only looked up when you ask on its page. A clear match is used at once; otherwise you
  choose, and a wrong match can be corrected. Once a title is linked, the About tab also shows its
  other names (native, romanised, English and more), a line of facts (year, state, story and art)
  and, on request, AniList's description and tags and the related and similar titles, each a search
  in your own sources. What the source says stays; each part says it comes from AniList.

  Other names also help elsewhere: exact search in Browse finds a title a source lists under another
  name, moving a title looks for its other names where its own finds nothing, and Duplicates finds a
  title that another one is called on AniList. Names and details are kept for weeks and fetched
  again in the background, one title every few seconds, sending only AniList numbers. Without
  AniList everything else works as before.
- **Newest chapters from MangaUpdates.** On the About tab: the newest chapter MangaUpdates knows
  of, and how far behind your source is; which groups translate the title, the ones still at it
  first; and the latest releases. Off until switched on under Automation, as it sends names of
  titles to MangaUpdates. A title is linked the same way as on AniList: at once when one match is
  clear, otherwise you choose, look for another name or mark it as not there, and can change it
  later. Novels are never offered. What it says is kept and fetched again every few days in the
  background, sending only MangaUpdates numbers; when MangaUpdates is down, what is kept still shows.
- **Calendar.** When the next chapter is likely to come, as on the [Calendar](#calendar) page.

## Reader

![The long strip reader: chapter list on the left, a page of placeholder panels, and the reader's bars](screenshots/reader.webp)

- **Long strip.** The browser scrolls the original images itself, so very tall pages stay smooth.
  It resumes where you stopped and runs into the next chapter. Zoom with two fingers, a double tap,
  Ctrl and the wheel, or the keys, without losing the place; go to a page; save or share one; full
  screen; scroll by itself, or with a tap on the lower half or near the top if you choose so; and the screen
  stays on while you read.
- **Paged reading.** One page or two side by side, right to left or left to right, chosen in the
  reader and kept per title if you like. Tap a side, swipe or use the arrow keys to turn pages;
  progress, the next chapter and offline reading work as in the strip.

  ![Paged reading, two pages side by side](screenshots/reader-paged.webp)

- **Preloading.** The server pulls the next 5 chapters into Suwayomi's cache. Your device only loads
  the one that comes next.
- **In the reader's settings:** image quality (original, up to 1080 px wide, up to 540 px wide, or grey
  at the width of the screen),
  empty borders cut off on the server, brightness and a warm filter, the background behind the
  pages, page width and gaps (also per title), when to load the next chapter, and bars that
  hide while scrolling.
- The sidebar lists the chapters. Bookmark a chapter, or keep it on the device, from the top bar.
- The first time the reader opens, a hint shows how to use it.

### Keys

| Key | Action |
|---|---|
| `/` | Search the library (in the library) |
| `n` or right arrow | Next chapter (in paged reading the arrows turn pages, and `n` and `p` change chapters) |
| `p` or left arrow | Previous chapter |
| Space or down arrow | Scroll down |
| `+`, `-`, `0` | Zoom in, out, back (faster and slower while scrolling by itself) |
| `s` | Scroll by itself, or stop |
| `c` | Chapters |
| `g` | Go to a page |
| `f` | Full screen |
| `b` | Bookmark the chapter |
| `?` | All keys of the reader |
| `Esc` | Leave the reader, back to the title |

## Browse and search

![Browse: the popular list of one source, with titles already in the library marked](screenshots/browse.webp)

- **Popular, latest and filtered** titles of every source. Filters of a source can be saved under
  a name, and recent searches are remembered on the device.
- **Browse** starts with the latest titles of up to three sources.
- **Latest titles** shows what every source added or updated last on one page, a row for each source.
  Any source can be left out, and those only for adults with one filter.
- **One search through all sources.** Search is exact unless you ask for all results: exact means
  the words you typed, whole and in that order.
- Add a title to the library, or read it first.

![Searching all sources at once: exact matches grouped by source](screenshots/search.webp)

## Sources

![Sources: installed extensions with their language, how many titles use them and where they come from](screenshots/sources.webp)

**Browse > Manage sources** holds what is installed, what can be added and the repositories.
Add sources without Suwayomi's own page: search everything the repositories offer, by language,
and content warning (remembered on the device), and install with one tap. One
with sources in many languages asks which to switch on. Installed ones can be switched on and off
(the same switch as Suwayomi's page), set up where the source has settings, updated, and removed;
removing one that titles use names how many and offers to move them first.

Repositories are added by their address: extensions are code from other people that runs on the
server, and Mangarove does not suggest any.

Optionally, Mangarove asks each source now and then whether it still answers, and shows the result
as a dot (see [Automation](automation.md#checking-sources)).

## Updates

![Updates: new chapters grouped by day and title](screenshots/updates.webp)

The menu shows how many titles got new chapters since Updates was last opened on the device. A title
swiped to the left is marked read, with Undo; in the app on the home screen, pulling the page down
checks for new chapters.

New chapters by day, a row per title: the cover with its unread count, which chapters came. A tap
on the row opens the first unread one, and one on the cover the title; all of them open on request, and titles read already step back.
A filter for unread ones, what Suwayomi checks and how often, and a button to check for more now.

## History and bookmarks

![History: chapters read today, grouped by title](screenshots/history.webp)

Everything read recently, by day and title: the last chapter, a button to continue, and the earlier
ones on request. And the chapters you bookmarked.

## Calendar

![Calendar: a week of released and expected chapters, and titles that are late](screenshots/calendar.webp)

A week at a time: back through the four weeks before to what came out, ahead through the next eight
to when each title's next chapters are likely to come, estimated from earlier releases, as "every
Friday" when it is regular, "around 20 December" when it is rough. Titles that are late are listed
under this week. Also on each title's page, and as a
[calendar feed](automation.md#feeds-and-dashboards).

## Statistics

![Statistics: chapters read this week and month, a chart by day, and charts by time of day and day of the week](screenshots/statistics.webp)

Chapters read by day, week and month, the titles and sources read most, and how many titles were
finished. Each chart can also be shown as a table. Suwayomi keeps only the last time each chapter
was read, so rereads are not counted; the page says so.

## Duplicates

![Duplicates: two pairs of titles that are probably the same, each with Compare and Not the same](screenshots/duplicates.webp)

Titles that are probably in the library twice, usually from two sources, are found by name (telling
apart works by different authors, and by AniList's names when that is on) and compared side by
side: chapters, gaps, progress, and the same chapter opened from each. Keep one and what was read
comes along; nothing read becomes unread. Adding a title that is there already says so.

## Downloads

Save chapters to the server, follow the queue (pause, change the order, try again), and free space
again: delete the read chapters or all of them, for one title or the whole library. With
[`DOWNLOADS_DIR`](configuration.md#where-mangarove-listens-and-keeps-its-data) it also shows the
space the downloads take, in all and for each title, and what is left on the disk.

Downloading ahead and cleaning up by themselves are in [Automation](automation.md).


## Background work

Refreshing titles from their sources (with **Select** in the library or on a title's page), moving
a title to another source, and asking the repositories for new sources run on the server: close the
page and they finish anyway. A line in the menu (above the bottom bar on phones) says what runs and
how far it is, chapters downloading too, and how it went, for a short while after, longer when
something failed. A title's page loads again by itself once its work is done.

Pages never wait for a source: a title fresh from the results, the page to confirm a move and Add
sources show at once, say what they wait for, and fill in when the answer comes.
## Settings

![Settings: sections for this device, the reader, the menu, categories, private, automation, feeds, saved data and about](screenshots/settings.webp)

A list in groups; each part opens as a page of its own, and one search goes through all of them.

Settings of a device are kept in its cookies, so each phone or computer can have its own:

- The language: the browser's, or one chosen here. See [Translating](translating.md).
- The page the app opens on: the library as you left it, one category, Updates or another place.
- Pattern behind the pages: mangrove, manga, cats, night, waves, hemp leaf, dots, cushion, rough paper or none.
  A slider sets how strong it is.
  Themes and patterns are chosen from previews, which also open as large as the screen.
- Theme (system, light, dark, black, rustic or emerald), and an accent colour: yellow, seven other ready
  colours or your own. Each gets its own shades per theme, so text on it and next to it stays readable;
  your own is made a little lighter or darker where it needs to be, and the page says so. Then cover size, newest or oldest chapters first, buttons with or without text, blurred covers.
- Everything the reader offers (see [Reader](#reader)).
- **Check the connection** (optional): a small line says when Mangarove, Suwayomi or the network is
  away (or the sign in ended), and what still works; waiting progress is sent once it is back.
- The menu: order and hide the places in the sidebar. Categories: add, rename, order, delete, make
  private, and give them an icon.

Other sections hold server settings: [Automation](automation.md), [Feeds](automation.md#feeds-and-dashboards),
and **Saved data**, which exports the settings of the device and of automation as one file and
leads to [Maintenance](#maintenance).

**First start.** Hints show when Suwayomi cannot be reached (with the address asked), when there are
no sources or no titles yet, the first time the reader opens, and a warning when Mangarove can tell
that no login is in front of it.

**Setup walkthrough.** The first time Mangarove opens, a few steps cover the language and theme of
the device, favourites, and details from AniList and MangaUpdates. Each has a choice made already,
and it cannot be put away half done. **Settings > Saved data** goes through it again.

## Trackers

Reading lists on AniList, MyAnimeList, Kitsu, MangaUpdates and the other trackers Suwayomi has,
kept up to date as you read. Suwayomi does the work and keeps the sign ins; names, passwords and
tokens go to it, never into Mangarove's files or log.

- **Sign in** under Settings, Trackers: through the tracker's own site, or with a name and password
  for those that take one. An expired sign in shows there and on the titles it concerns.
- **Link a title** on its page, under Other: "Find on" a tracker searches it by the title's name and
  marks the likeliest result as the best match. Nothing is linked until you pick one. The chapters
  read so far go along.
- **Reading moves it forward:** finishing a chapter, or marking chapters read, sends the last one
  read. A tracker never moves back, so rereading an old chapter changes nothing there.
- **When a tracker is away,** reading goes on as usual. The title's page says what did not get
  there, with Send now, and Mangarove tries again by itself every ten minutes.
- **Change** status, score, last chapter, dates and private on the title's page; read a link again
  from its tracker; unlink it, and remove it from the list there too where the tracker allows.
- **Take over** a tracker's progress when it is further: the page says which chapters it marks
  read before it does.
- **Moving a title** to another source keeps its links.

## Private categories

For a shared screen: titles in a private category stay out of every page, list, feed and message
until "Show private" in the menu, for this visit or some minutes, with an optional PIN. The server
leaves them out. It keeps things out of sight and is no protection: Suwayomi itself shows
everything. "Blur covers" in the menu blurs every cover at once.

## Maintenance

![Maintenance: Suwayomi backups, clearing caches, version, covers, titles that need attention, and errors](screenshots/maintenance.webp)

Upkeep that would otherwise need Suwayomi's own page or the server, under **Settings > Saved
data**:

- Make a backup of Suwayomi (choosing what goes in) and download it, check a backup file, and
  restore it after a warning.
- Clear cached images and the cookies of Suwayomi's built-in browser.
- See Suwayomi's version and whether a newer one is out.
- For Mangarove: make covers again (one title's from its page, under Other), the space covers and
  downloads use, the titles that need attention (source not installed, no chapters, failed in the
  last check) with Move and Refresh, and the last errors without addresses or tokens.

## More

- **[Offline reading](offline.md):** install it as an app, keep chapters on the device and read them
  without a connection. Progress is sent when you are back. This needs HTTPS.
- **[Automation](automation.md):** keep the next chapters downloaded while reading, delete them
  when done, a limit for what Mangarove downloads by itself, and messages about new chapters by
  Telegram, notifications on devices and webhooks.
- **[Feeds and dashboards](automation.md#feeds-and-dashboards):** an Atom feed, a calendar feed and
  numbers for dashboards such as Homepage and [Home Assistant](automation.md#home-assistant).

## On a phone

The same site, laid out for a phone, with a bottom bar instead of the sidebar. On a long page a
handle shows at the right edge while scrolling; drag it to move through the page quickly, since the
browser's own scrollbar on a touch screen is too thin to grab.

<p>
<img src="screenshots/phone-library.webp" width="195" alt="The library on a phone: three covers in a row, category tabs above and a bottom bar">
<img src="screenshots/phone-title.webp" width="195" alt="A title's page on a phone: cover, Continue button, tags and the start of the chapter list">
<img src="screenshots/phone-reader.webp" width="195" alt="The reader on a phone: a page of placeholder panels between the top and bottom bars">
<img src="screenshots/phone-updates.webp" width="195" alt="Updates on a phone: new chapters of each title as buttons">
</p>

## Not there yet

Reading in Komga or Kavita does not change Mangarove, and what is read on a tracker is only taken
over when you ask.
