<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo/wordmark-dark.png">
    <img src="docs/logo/wordmark-light.png" alt="Mangarove" width="272">
  </picture>
</h1>

[![CI](https://github.com/Gren-95/mangarove/actions/workflows/ci.yml/badge.svg)](https://github.com/Gren-95/mangarove/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/Gren-95/mangarove)](https://github.com/Gren-95/mangarove/releases)
[![License: GPL-3.0](https://img.shields.io/github/license/Gren-95/mangarove)](LICENSE)

**A fast web reader for your [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server) library,** on a
phone as well as a desktop. [See the website](https://gren-95.github.io/mangarove-site/).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/library-dark.webp">
  <img src="docs/screenshots/library.webp" alt="The Mangarove library: a grid of covers with unread counts, filters above, and categories in the sidebar">
</picture>

Suwayomi keeps doing the hard part: sources, library, progress and downloads. Mangarove is a small
Rust server in front of its API that sends finished pages with a few KB of JavaScript on top, so
it opens at once even on a slow phone, and never makes you wait for a slow source: what it knows
shows straight away, and the rest arrives when the source answers. You can use it next to any other
Suwayomi client.

> [!CAUTION]
> **Without a login, anyone who can reach Mangarove can read and change your library.** Keep it on
> `127.0.0.1` until it has one: its own, with a password or through your identity provider
> ([Configuration](docs/configuration.md#login)), or a reverse proxy that asks for one
> ([Reverse proxy](docs/reverse-proxy.md)).

## What it does

**Reading**

- Long strip or paged, one page or two, either direction; zoom, keys, and settings per device or
  per title.
- The next chapters are preloaded on the server, so a page turn never waits for the source.
- Chapters from several groups read as one list, with gaps shown and notes between chapters kept out
  of the way.
- Offline reading as an installed app: keep chapters on the device, and progress is sent when you
  are back online.

**Your library**

- Categories, favourites, instant search, filters and sorting; select many titles to change them at
  once. Private categories behind a PIN.
- Updates, history, bookmarks, a week-by-week release calendar that estimates the next chapter, and
  statistics.
- Duplicates found across sources, and titles moved from one source to another with their read
  chapters, bookmarks and categories.

**Finding more**

- Browse every source, page after page as you scroll, with saved filters; one search through all
  sources at once.
- Leave out what you have from another source, hide titles you never want to see, and show only
  titles in or not in your library.
- Scores, reviews and forum threads from AniList, and the newest chapters from MangaUpdates.

**Running by itself**

- Checks for new chapters and refreshes in the background; close the page and the work goes on.
- Download ahead while reading, clean up after, and limits for what is downloaded by itself.
- Reading lists on AniList, MyAnimeList, Kitsu, MangaUpdates and other trackers kept up to date.
- New chapters by Telegram, notifications on your devices, webhooks, an Atom feed, a calendar feed,
  and numbers for Home Assistant or Homepage.
- Komga and Kavita can read the same downloads.
- Sources, extensions and Suwayomi backups managed from Mangarove, without Suwayomi's own page.

<p>
<img src="docs/screenshots/title.webp" width="49%" alt="A title's page: cover, Continue button, tags and the chapter list">
<img src="docs/screenshots/reader.webp" width="49%" alt="The reader: chapter list on the left and a page in the long strip">
</p>

**On a phone** it is the same site with a bottom bar, built for one thumb:

<p>
<img src="docs/screenshots/phone-library.webp" width="24%" alt="The library on a phone: three covers in a row, category tabs above and a bottom bar">
<img src="docs/screenshots/phone-title.webp" width="24%" alt="A title's page on a phone: cover, Continue button, tags and the start of the chapter list">
<img src="docs/screenshots/phone-reader.webp" width="24%" alt="The reader on a phone: a page of placeholder panels between the top and bottom bars">
<img src="docs/screenshots/phone-updates.webp" width="24%" alt="Updates on a phone: new chapters of each title as buttons">
</p>

Every picture uses made-up titles from the test stand-in. Each part of the site is shown in
[Features](docs/features.md).

**One reader.** Mangarove is made for one person and shares Suwayomi's one library and one record of
what was read. For several people, run one Suwayomi and one Mangarove for each.

## How it works

```mermaid
flowchart LR
  B[Browser or installed app] -->|HTML pages| M[Mangarove]
  M -->|GraphQL| S[Suwayomi]
  S --> X[Sources]
  M -.-> E[AniList, MangaUpdates, Telegram, push, webhooks, Komga, Kavita]
```

Mangarove keeps no library of its own: everything about titles, chapters and progress stays in
Suwayomi. Its own data folder holds only what Suwayomi has no place for, such as settings,
automation and the titles you hid from browsing.

## Quick start

[`compose.example.yaml`](compose.example.yaml) starts Suwayomi and Mangarove together:

```sh
curl -o compose.yaml https://raw.githubusercontent.com/Gren-95/mangarove/main/compose.example.yaml
docker compose up -d
```

This fetches the ready image, for amd64 and arm64. Open `http://127.0.0.1:8080` on the same
machine, and a short walkthrough sets things up. If Suwayomi already runs, remove its service from
the file and point `SUWAYOMI_URL` at it. [Install](docs/install.md) has `docker run`, a unix socket,
updating and backups.

Formerly called Yomu. Updating from it? See [CHANGELOG.md](CHANGELOG.md).

## Documentation

| | |
|---|---|
| [Install](docs/install.md) | Compose and Docker, a port or a unix socket, health checks, updating, backups, moving to a new address |
| [Reverse proxy](docs/reverse-proxy.md) | Why a login in front is needed, and how: Caddy, nginx, Traefik, Authelia, Authentik |
| [Configuration](docs/configuration.md) | Every environment variable, its default and an example |
| [Features](docs/features.md) | Each part of the site, with screenshots, and the reader's keys |
| [Komga and Kavita](docs/komga-kavita.md) | Reading the same downloads in Komga or Kavita |
| [Offline reading](docs/offline.md) | Installing the app, keeping chapters, notifications, and what browsers limit |
| [Automation](docs/automation.md) | Downloading ahead, cleaning up, Telegram, notifications, webhooks, feeds, Home Assistant |
| [Troubleshooting](docs/troubleshooting.md) | Suwayomi not answering, failing sources, missing covers, an app that does not update |
| [Development](docs/development.md) | Building, tests and the speed budget, screenshots, how the code is laid out |
| [Translating](docs/translating.md) | Adding a language, plurals and dates, and how texts are named in the code |

Security problems: see [SECURITY.md](.github/SECURITY.md). To help, see [CONTRIBUTING.md](.github/CONTRIBUTING.md).

## Languages

English, German, Japanese, Estonian, Spanish, Brazilian Portuguese, French, Russian, Simplified
Chinese, Korean and Indonesian, following the browser or the one chosen under Settings. All but
English are machine translations no fluent speaker has read yet, so corrections are very welcome:
[Translating](docs/translating.md) says how, without knowing Rust.

## Support

If Mangarove is useful to you, you can [buy me a coffee](https://paypal.me/gren9559).

## License

[GPL-3.0](LICENSE). The Mangarove icon in `assets/logo` is drawn for this project and shares its
license. The other icons are from [Bootstrap Icons](https://icons.getbootstrap.com) (MIT).
The typeface is [M PLUS 2](https://github.com/coz-m/MPLUS_FONTS) ([OFL](assets/fonts/LICENSE)).
