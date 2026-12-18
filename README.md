# Mangarove

A fast web reader for your [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server) library.

Formerly called Yomu. Updating from it? See [CHANGELOG.md](CHANGELOG.md).

Mangarove is a small Rust server that sends finished HTML, with a few KB of JavaScript on top. Suwayomi
keeps doing the hard part: sources, library, progress and downloads. Mangarove only talks to its API, so
you can use it next to any other Suwayomi client.

**One reader.** Mangarove is made for one person. Suwayomi keeps one library and one record of what
was read, so everyone who opens the same Mangarove shares them. Mangarove does not build accounts on
top of that: it would mean keeping a second copy of everything Suwayomi already does well. For several
people, run one Suwayomi and one Mangarove for each.

## Features

- **Duplicates.** Titles that are probably in the library twice, usually from two sources, are
  found by name (telling apart works by different authors, and by AniList's names when that is on) and compared side by side: chapters,
  gaps, progress, and the same chapter opened from each. Keep one and what was read comes along;
  nothing read becomes unread. Adding a title that is there already says so.
- **Paged reading.** One page or two side by side, right to left or left to right, chosen in the
  reader and kept per title if you like. Tap a side, swipe or use the arrow keys to turn pages;
  progress, the next chapter and offline reading work as in the strip.
- **E-readers.** Suwayomi's own catalogue for e-readers (OPDS) and its KOReader sync, set up from
  Settings > E-readers: the address to give KOReader, what Suwayomi's settings decide, signing in to
  a KOReader sync server and what happens when the two differ. The reader goes on where KOReader is,
  or asks. See [E-readers](#e-readers). For reading Mangarove itself on e-ink, "E-ink screen" under
  This device: black on white (the Paper theme), nothing moves, larger buttons, one page at a time,
  and grey pages as wide as the screen, made on the server. Settings chosen on purpose stay.
- **Long strip reader.** The browser scrolls the original images itself, so very tall pages stay
  smooth. It resumes where you stopped and runs into the next chapter. Zoom with two fingers, a
  double tap, Ctrl and the wheel, or the keys, without losing the place; go to a page; save or share
  one; full screen; and the screen stays on while you read.
- **Preloading.** The server pulls the next 5 chapters into Suwayomi's cache. Your device only loads
  the one that comes next.
- **Settings per device.** Image quality (original, up to 1080 px wide, or up to 540 px wide), empty
  borders cut off on the server, brightness and a warm filter, page width and gaps (also per title),
  cover size, buttons with or without text, a progress bar in the reader, and the page
  the app opens on: the library, one category, Updates or another place.
- **Sidebar.** Categories fold under the library and can have an icon; the other places can be
  reordered and hidden. In the reader it lists the chapters. Phones get a bottom bar instead.
- **Library.** Categories, sorting, instant search, and filters for unread, not started, downloaded,
  status and source. All of it is kept in the address, and remembered on the device.
- **Browse.** Popular, latest and filtered titles of every source, or one search through all of them.
  Search is exact unless you ask for all results. Add a title to the library, or read it first.
- **Sources.** Add sources without Suwayomi's own page: search everything the repositories offer,
  by language, installed or not, and content warning (remembered on the device), and install with
  one tap. One with sources in many languages asks which to switch on. Installed ones can be
  switched on and off (the same switch as Suwayomi's page), set up where the source has settings,
  and removed; removing one that titles use names how many and offers to move them first.
  Repositories are added by their address: extensions are code from other people that runs on the
  server, and Mangarove does not suggest any.
- **Groups and missing chapters.** When a source has a chapter from several groups, reading stays
  with the group read last, and the reader offers the other copies. Order and hide groups per title;
  a chapter counts once everywhere. Gaps such as "Chapters 41 to 43 are missing" show in the list and
  in the reader, with a way to look in other sources.
- **More from AniList.** The score, reviews by readers and the latest forum threads on the page
  of a title, linked to AniList. Off until switched on under Automation, as it sends names of
  titles to AniList; even then a title is only looked up when you ask on its page. A clear match
  is used at once; otherwise you choose, and a wrong match can be corrected. Once a title is
  linked, the About tab also shows its other names (native, romanised, English and more), a line
  of facts (year, state, story and art) and, on request, AniList's description and tags and the
  related and similar titles, each a search in your own sources. What the source says stays; each
  part says it comes from AniList. Other names also help elsewhere: exact search in Browse finds a
  title a source lists under another name, moving a title looks for its other names where its own
  finds nothing, and Duplicates finds a title that another one is called on AniList. Names and
  details are kept for weeks and fetched again in the background, one title every few seconds,
  sending only AniList numbers. Without AniList everything else works as before.
- **Statistics.** Chapters read by day, week and month, the titles and sources read most, and how
  many titles were finished. Suwayomi keeps only the last time each chapter was read, so rereads
  are not counted; the page says so.
- **Connection check.** Optional, per device: a small line says when Mangarove, Suwayomi or the
  network is away (or the sign in ended), and what still works; waiting progress is sent once it
  is back.
- **First start.** Hints when Suwayomi cannot be reached (with the address asked), when there are no
  sources or no titles yet, the first time the reader opens, and a warning when Mangarove can tell
  that no login is in front of it.
- **Updates.** New chapters by day, and a button to check for more.
- **Calendar.** What came out lately, and when the next chapter of each title is likely to come:
  estimated from earlier releases, as "every Friday" when it is regular, "around 20 December"
  when it is rough. Titles that are late are listed apart. Also on each title's page, and as a
  calendar feed.
- **Private categories.** For a shared screen: titles in a private category stay out of every page,
  list, feed and message until "Show private" in the menu, for this visit or some minutes, with an
  optional PIN. The server leaves them out. It keeps things out of sight and is no protection:
  Suwayomi itself shows everything. "Blur covers" in the menu blurs every cover at once.
- **History and bookmarks.** Everything read recently, and chapters you marked.
- **Move a title.** Switch to another source and keep read chapters, bookmarks and categories.
- **Downloads.** Save chapters to the server, follow the queue, and free space again: delete the read
  chapters or all of them, for one title or the whole library.
- **Notifications.** New chapters as a notification on your phone or computer, also when Mangarove
  is closed: switch it on per device in Settings (on an iPhone, from the home screen). One per check,
  opening the title or Updates, with the number on the app's icon. Pushes go through the push
  service of the browser's maker but carry no titles: the app asks Mangarove what is new.
- **Automation.** Keep the next chapters downloaded while reading, delete them when done, and get a
  Telegram message about new chapters, with links, once they can really be opened. Do not disturb
  holds messages during the hours you choose. New chapters can be downloaded first, so the message
  waits for them and says which are not saved. A limit for what Mangarove downloads by itself stops
  or removes its oldest read chapters; it also stops when the disk is nearly full. Chapters you
  downloaded yourself or bookmarked are never removed. [Webhooks](#webhooks) tell Home Assistant,
  Discord, ntfy and others about new chapters, downloads, checks and failures.
- **Maintenance.** Upkeep that would otherwise need Suwayomi's own page or the server, under
  Settings > Saved data: make a backup of Suwayomi (choosing what goes in) and download it, check a
  backup file and restore it after a warning, clear cached images and the cookies of Suwayomi's
  built-in browser, and see Suwayomi's version and whether a newer one is out. For Mangarove: make
  covers again (one title's from its page, under Other), the space covers and downloads use, the
  titles that need attention (source not installed, no chapters, failed in the last check) with
  Move and Refresh, and the last errors without addresses or tokens.
- **Works offline.** Install it as an app, keep chapters on the device and read them without a
  connection. Progress is sent when you are back. This needs HTTPS.

Not there yet: paged reading and trackers.

## Run it

**Mangarove has no login.** Anyone who can reach it can read and change your library, so put it behind a
reverse proxy that asks for one.

[compose.example.yaml](compose.example.yaml) starts Suwayomi and Mangarove together. If Suwayomi already runs:

```sh
docker build -t mangarove .
docker run -d --name mangarove \
  -e SUWAYOMI_URL=http://your-suwayomi:4567 \
  -e LISTEN=0.0.0.0:8080 \
  -p 127.0.0.1:8080:8080 \
  -v mangarove-data:/data \
  mangarove
```

| Setting | Default in the image | Meaning |
|---|---|---|
| `SUWAYOMI_URL` | `http://127.0.0.1:4567` | Where Suwayomi is. Tested with Suwayomi v2.4 builds 2373 to 2373; About says when yours differs |
| `SUWAYOMI_AUTH` | empty | When Suwayomi asks for a login: its mode, `basic`, `simple` or `ui` (Suwayomi calls them `BASIC_AUTH`, `SIMPLE_LOGIN` and `UI_LOGIN`). A user name alone means `basic` |
| `SUWAYOMI_USER`, `SUWAYOMI_PASSWORD` | empty | The login for it. `SUWAYOMI_PASSWORD_FILE` reads the password from a file instead, such as a Docker secret. Never shown or logged; an expired session is renewed by itself |
| `LISTEN` | `unix:/run/mangarove/mangarove.sock` | `ip:port`, or `unix:/path` for a socket shared with the proxy |
| `DATA_DIR` | `/data` | Mangarove's own data (see [Backups](#backups)). The container user has id 3000 |
| `DOWNLOADS_DIR` | empty | Suwayomi's downloads folder, mounted read-only. Then Downloads shows the space each title uses and what is left, and Mangarove stops downloading by itself when the disk is nearly full (less than 2 GB or 5% free) |
| `PUBLIC_URL` | empty | Address of this site, for the link in messages and for moving from an old address |
| `SUWAYOMI_PUBLIC_URL` | empty | Where e-readers reach Suwayomi, when it has an address of its own. Empty: on this site's address, see [E-readers](#e-readers) |
| `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID` | empty | Not needed: Settings > Automation > Telegram connects a bot step by step. When both are set, they win, and the page cannot change them |
| `TZ` | UTC | Time zone for the updates page and the do not disturb hours |

The image is built for x86-64. Building runs the tests.

## Keys

| Key | Action |
|---|---|
| `/` | Search the library |
| `n` or right arrow | Next chapter (in paged reading the arrows turn pages, and `n` and `p` change chapters) |
| `p` or left arrow | Previous chapter |
| `+`, `-`, `0` | Zoom in, out, back (faster and slower while scrolling by itself) |
| `s` | Scroll by itself, or stop |
| `g` | Go to a page |
| `f` | Full screen |
| `b` | Bookmark the chapter |
| `?` | All keys of the reader |
| `Esc` | Leave the reader |

## Code

| File | What it does |
|---|---|
| `src/main.rs` | Starts the server |
| `src/pages/` | One module per part of the site: its routes, handlers and HTML |
| `src/app.rs`, `src/ui.rs` | What the pages share: the server's state, and the frame of every page |
| `src/suwayomi/` | Every call to the Suwayomi API, by subject |
| `src/settings.rs` | Settings of a device, kept in cookies |
| `src/automation.rs` | Downloading ahead, cleaning up, messages |
| `src/extensions.rs` | Finding, adding and updating sources |
| `src/migrate.rs` | Moving a title to another source |
| `src/duplicates.rs` | Finding titles that are probably in the library twice |
| `src/images.rs` | Page images and preloading |
| `web/reader.js` | Loading pages, progress, joining chapters, scrolling by itself |
| `web/offline.js`, `web/sw.js` | Chapters on the device, reading without a connection |
| `web/app.js` and the other scripts | What every page shares, and one script per page |
| `tests/` | Browser tests and the Suwayomi stand-in they use |

## Support

If Mangarove is useful to you, you can [buy me a coffee](https://paypal.me/gren9559).

## License

[GPL-3.0](LICENSE). Icons are from [Bootstrap Icons](https://icons.getbootstrap.com) (MIT).
The typeface is [M PLUS 2](https://github.com/coz-m/MPLUS_FONTS) ([OFL](assets/fonts/LICENSE)).

## Tests

`cargo test` runs the unit tests; the Docker build runs them too.

`bash tests/run.sh` runs the browser tests in Chromium and Firefox, in about a minute. They use
[a stand-in for the Suwayomi API](tests/mock_suwayomi.py) with made-up titles, so they never touch a
real library, and each file starts from the same data with a freshly started app. It needs Docker
on Linux. `bash tests/run.sh test_reader` runs one file; `SHOTS=1` also saves screenshots in
`tests/shots`.

`test_speed` keeps Mangarove fast: limits for the size of scripts and styles, the time to build
pages, requests per page, a library of 2,000 titles, a title with 1,200 chapters, scrolling very
tall pages, and the server's memory while it makes small images. Going over one fails the test. It
prints each figure next to the last release's from `tests/speed-baseline.json`, and writes this
run's to `tests/speed-latest-<browser>.json`, which a release copies into the baseline.

## Feeds and dashboards

Feed readers and dashboards cannot sign in, so Settings → Feeds makes an address with a long secret
key, such as `https://manga.example.com/feed/<key>/updates.xml`. The key only opens these, only for
reading; Make a new one ends the old address.

- `updates.xml`: new chapters as an Atom feed. `?group=1` makes one entry of the chapters of a title
  that came together; `?category=<id>` keeps one category. It sends `ETag` and `Last-Modified`.
- `calendar.ics`: released and expected chapters for calendar apps, from four weeks back to eight
  ahead, as whole day events without reminders. An expected chapter keeps its event ID, so it moves
  when the estimate changes and becomes the real chapter once it is out. `?category=<id>` works too.
- `status.json`: numbers for dashboards. Fields (they only change with a new `version`):
  `version`, `suwayomi` (answers), `titles`, `unread_chapters`, `titles_with_unread`, `new_today`,
  `downloads_waiting`, `downloads_failed`, `failing_titles`, `last_check` (time or null),
  `categories` (each with `id`, `name`, `titles`, `unread_chapters`, `titles_with_unread`) and
  `latest` (the five newest chapters: `title`, `chapter`, `url`, `at`).

Behind a proxy that asks for a login, let `/feed/` through without it. With Caddy:

```caddy
handle @mangarove {
	@feed path /feed/*
	handle @feed {
		reverse_proxy mangarove:8080
	}
	handle {
		# your login, then
		reverse_proxy mangarove:8080
	}
}
```

For [Homepage](https://gethomepage.dev), a custom API widget:

```yaml
- Mangarove:
    href: https://manga.example.com
    widget:
      type: customapi
      url: https://manga.example.com/feed/<key>/status.json
      mappings:
        - field: titles_with_unread
          label: To read
        - field: new_today
          label: New today
        - field: downloads_waiting
          label: Downloading
```

## E-readers

Read on a Kobo, a Kindle or another e-reader with [KOReader](https://koreader.rocks), and go on in
Mangarove at the same page. Mangarove builds no second catalogue and no second sync: Suwayomi has
both. Settings > E-readers shows the address to use, what Suwayomi's settings decide, and signs
Suwayomi in to KOReader sync.

There are two ways to read:

- **Page by page, with Wi-Fi.** KOReader opens a chapter from Suwayomi's catalogue and fetches each
  page as you turn to it. Suwayomi counts each page as progress (its setting "pages read page by
  page count as progress", on unless changed), so Mangarove goes on there. Nothing else to set up.
- **Downloaded, without Wi-Fi, with KOReader sync.** KOReader downloads the chapter as a CBZ file.
  KOReader and Suwayomi both use a KOReader sync server (the public `https://sync.koreader.rocks/`
  or your own): KOReader sends its page there, Suwayomi asks for it when the chapter opens in
  Mangarove, and pages read in Mangarove are sent there for KOReader.

### The catalogue

1. **Give Suwayomi a login KOReader can use.** KOReader cannot use a login page, only a user name
   and password (HTTP Basic). Set Suwayomi's login to Basic (`server.authMode = BASIC_AUTH` with
   `server.authUsername` and `server.authPassword`, or Suwayomi's own settings), and Mangarove's
   `SUWAYOMI_AUTH=basic` with the same login. With Simple or UI login, Suwayomi still accepts the
   user name and password for the catalogue and for reading page by page, but not for downloading
   whole chapters or for covers.
2. **Let the catalogue past your proxy's login.** E-readers cannot get through a login page such as
   Authelia's either. Send `/api/opds/` and `/api/v1/` to Suwayomi without it, and let Suwayomi's
   own login keep others out. Never do this while Suwayomi has no login: anyone could read and
   change the library through `/api/v1/`. Settings warns when Suwayomi has none.
   - On Mangarove's address (the default): Settings shows `https://manga.example.com/api/opds/v1.2`.
     Mangarove uses no paths under `/api/opds/` or `/api/v1/`, so they can go to Suwayomi. With Caddy:

     ```caddy
     handle @mangarove {
     	@suwayomi path /api/opds/* /api/v1/*
     	handle @suwayomi {
     		reverse_proxy suwayomi:4567
     	}
     	@feed path /feed/*
     	handle @feed {
     		reverse_proxy mangarove:8080
     	}
     	handle {
     		# your login, then
     		reverse_proxy mangarove:8080
     	}
     }
     ```
   - On an address of Suwayomi's own: set `SUWAYOMI_PUBLIC_URL` to it, so Settings shows that one,
     and let the same paths through there.

   A proxy that asks for a user name and password itself (HTTP Basic, such as Caddy's
   `basic_auth`) also works with KOReader, but then only one of the two can ask: KOReader sends one
   user name and password.
3. **In KOReader:** in the file browser, open the search menu, OPDS catalog, and add one with the
   address from Settings and Suwayomi's user name and password. Download chapters in Mangarove
   first to get them as files; any chapter can be read page by page.

### KOReader sync

1. **In Mangarove,** Settings > E-readers > KOReader sync: the server, a user name and a password,
   then Sign in. Suwayomi signs in to that server, and makes the user there if it does not exist.
2. **In KOReader,** Tools, Progress sync: choose the same server under Custom sync server, then
   Login with the same user name and password. Set Document matching method to Binary, the same as
   "Find the same chapter by: What is in the file" in Mangarove. Turn on Auto sync, so KOReader
   sends its page when you close a chapter and asks for the latest when you open one.
3. **In Suwayomi,** keep downloads as CBZ files ("Chapters are saved as CBZ files: Yes" in
   Settings), so the file KOReader gets is the one Suwayomi recognises.
4. **Choose what happens when the two differ.** "When KOReader read it more recently" (Ask, unless
   changed) and "When this side read it more recently" (Do not sync, unless changed). Ask shows
   "Kobo is at page 12. Go there?" when the chapter opens in Mangarove; Go to KOReader's page moves
   there at once and says so. These are Suwayomi's settings `koreaderSyncStrategyForward` and
   `koreaderSyncStrategyBackward`; Mangarove only shows and changes them.

How progress travels:

| From | To | When |
|---|---|---|
| KOReader | Mangarove | KOReader sends its page when it syncs (closing a chapter, with Auto sync). Suwayomi asks the server when the chapter next opens in Mangarove |
| Mangarove | KOReader | Each page saved in Mangarove goes to Suwayomi, which sends it on. KOReader asks when it opens the chapter (Auto sync), or with Pull progress |
| KOReader, page by page | Mangarove | At once: Suwayomi counts every page it sends |

### Limits

- Only KOReader. The own readers of Kobo and Kindle have no catalogue and no KOReader sync.
- Progress is kept per chapter. KOReader knows nothing of the next chapter, the title's other
  chapters or what is unread; Mangarove's lists only change after Suwayomi learnt the page.
- Suwayomi asks the sync server when a chapter opens, not while it is open: start the chapter again
  to see a page read meanwhile on the e-reader.
- Matching by file name depends on the name KOReader gives the downloaded file, so keep Binary.
- Suwayomi's setting "skip the chapter metadata feed" (for KOReader's automatic downloads) ignores
  Ask and keeps Suwayomi's page.
- One sync account per Suwayomi, like one reader per Mangarove.

## Webhooks

Settings > Automation > Webhooks calls addresses when something happens: new chapters (once they
really open, as for Telegram), a download that failed, downloads that finished, a check for new
chapters that finished, a title or source that keeps failing, and a title read to its end. Each
webhook has its own events, categories and form: JSON, Discord or ntfy. Titles of private
categories are only counted.

The JSON form looks like this:

```json
{"version": 1, "event": "new_chapters", "at": "2026-12-18T10:00:00Z", "site": "https://manga.example.com",
 "text": "2 new chapters\n...", "titles": [{"id": 12, "title": "...", "url": "https://manga.example.com/m/12",
 "chapters": [{"id": 345, "name": "Chapter 41", "url": "https://manga.example.com/r/345"}]}]}
```

Every call has the headers `X-Mangarove-Event`, `X-Mangarove-Timestamp` and `X-Mangarove-Signature`:
`sha256=` and the HMAC-SHA256 of `timestamp.body` with the webhook's secret (Copy secret). Check it
like this:

```python
expected = "sha256=" + hmac.new(secret.encode(), f"{timestamp}.{body}".encode(), hashlib.sha256).hexdigest()
```

A receiver has 10 seconds to answer. A failed call is tried again after 1, 5 and 30 minutes, and a
webhook that fails for three days is switched off, which the page says. Redirects are only followed
on the same host. Addresses are shown shortened and never written to the log.

- **Home Assistant:** see [Home Assistant](#home-assistant) for a package to copy.
- **Discord:** in a channel's settings, Integrations > Webhooks, copy the address and choose the
  Discord form.
- **ntfy:** use `https://ntfy.sh/<your topic>` (or your own server) with the ntfy form. The title
  of the push names the event; a tap opens the title.

## Home Assistant

Mangarove on a Home Assistant dashboard and in automations, without an integration to install.
[`examples/home-assistant/`](examples/home-assistant) holds a package, a dashboard card and the
lines for `secrets.yaml`:

- **Sensors**, from `status.json` every five minutes: unread chapters (with the newest chapters, the
  categories and the last check as attributes), titles to read, new today, downloads waiting and
  failed, failing titles, and whether Mangarove and Suwayomi answer.
- **A phone notification** for new chapters, with a button that opens the first one, from a webhook.
- **A lamp that flashes** when a title of one category gets a chapter, from a second webhook that
  only has that category.

To set it up:

1. In Mangarove, Settings > Feeds: make the address, and copy the `status.json` one.
2. In Home Assistant's `secrets.yaml`, add the lines from `secrets.example.yaml`: the status address,
   and two long random texts as webhook IDs. The address and the IDs work like passwords, so they
   stay out of the package.
3. Turn on packages in `configuration.yaml` if they are not on yet
   (`homeassistant: packages: !include_dir_named packages`), copy `mangarove.yaml` into
   `packages/`, and change `notify.mobile_app_my_phone` and `light.reading_lamp` to your own.
4. In Mangarove, Settings > Automation > Webhooks: add
   `http://homeassistant.local:8123/api/webhook/<first ID>` in the JSON form for "New chapters", and
   the second ID for the lamp, choosing its category.
5. Restart Home Assistant, then add the card from `dashboard-card.yaml` (Edit dashboard, Add card,
   Manual).

The webhooks only accept calls from the home network (`local_only`). Home Assistant cannot check the
signature header, so the long webhook IDs are what keeps others out. Behind a proxy that asks for a
login, `/feed/` has to be let through for the sensors (see [Feeds and dashboards](#feeds-and-dashboards)).

The package was checked with Home Assistant 2026.12's configuration check.

## Health checks

The image has a Docker `HEALTHCHECK`: `mangarove --health` asks the running server over the socket
or port in `LISTEN`, and exits with 1 when it does not answer. It does not need curl.

- `/healthz` answers `ok` while Mangarove works.
- `/healthz?deep=1` also asks Suwayomi, and answers 503 with the reason when Suwayomi is down.
  Restarting Mangarove does not help then, so keep the two apart in monitoring.

With Uptime Kuma, for example: an HTTP monitor on `https://manga.example.com/healthz?deep=1` that
expects the keyword `ok`. Behind a login, use the address the proxy reaches Mangarove on instead.

## Backups

Mangarove keeps little of its own. In `DATA_DIR`:

| File | Holds | If it is lost |
|---|---|---|
| `automation.json` | Automation settings, and which downloads Mangarove made itself | Settings start over; downloads it made before are no longer cleaned up |
| `moves.json` | Titles being moved to other sources | The list has to be made again |
| `feed-key` | The key in the feed and status addresses | Make a new address in Settings |
| `chapters.json` | Titles and numbers of chapters shown, to find renumbered ones | Old links to renumbered chapters open the title instead |
| `covers/` | Small copies of covers, kept for good | Made again on the next visit. Maintenance makes them again on purpose, and New cover on a title's page fetches its current cover |
| `push-key`, `push.json` | The key that signs notifications, and the devices switched on | Switch notifications on again on each device |

Copy the folder to back it up. Reading progress, categories, notes, chapter views and the library
itself are kept by Suwayomi, so back up Suwayomi too: Settings > Saved data > Maintenance makes
a Suwayomi backup and downloads it. Such a backup can hold sign-ins to trackers: it is sent only as
a download to the one who asked, with `Cache-Control: no-store`, and Mangarove keeps no copy. A
file to restore may be up to 64 MB. Settings > Saved data also exports the settings
of a device and of automation as one file, to carry to another device or another Mangarove.

Files are written whole or not at all, so a full disk or a crash leaves the old file. A damaged
file never stops the server: it is kept beside the original as `<name>.damaged-<time>`, Mangarove
starts without it, and Settings says so. A file from a newer Mangarove is used as far as it is
understood, and copied as `<name>.v<format>` before it is written over, so going back loses nothing.

## Moving to a new address

Set `PUBLIC_URL` to the new address, and let the proxy send page loads on the old one to
`/moved` followed by the path. Devices then send the progress they still hold for the old address
before they go on, and other requests keep working meanwhile. With Caddy:

```caddy
@old host old.example.com
handle @old {
	@page expression `method('GET') && !path('/moved*') && (header({'Sec-Fetch-Mode': 'navigate'}) || header({'Accept': '*text/html*'}))`
	rewrite @page /moved{uri}
	reverse_proxy mangarove:8080
}
```

Chapters kept on a device stay at the old address and have to be kept again at the new one.
