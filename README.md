<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo/wordmark-dark.png">
    <img src="docs/logo/wordmark-light.png" alt="Mangarove" width="272">
  </picture>
</h1>

[![CI](https://github.com/Gren-95/mangarove/actions/workflows/ci.yml/badge.svg)](https://github.com/Gren-95/mangarove/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/Gren-95/mangarove)](https://github.com/Gren-95/mangarove/releases)
[![License: GPL-3.0](https://img.shields.io/github/license/Gren-95/mangarove)](LICENSE)

A fast web reader for your [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server) library. [See the website](https://gren-95.github.io/mangarove-site/).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/library-dark.webp">
  <img src="docs/screenshots/library.webp" alt="The Mangarove library: a grid of covers with unread counts, filters above, and categories in the sidebar">
</picture>

Mangarove is a small Rust server that sends finished HTML, with a few KB of JavaScript on top.
Suwayomi keeps doing the hard part: sources, library, progress and downloads. Mangarove only talks
to its API, so you can use it next to any other Suwayomi client.

- Long strip and paged reading, preloading, zoom, keys, and settings per device and per title.
- Library, browse and search across sources, updates, history, a release calendar and statistics.
- Offline reading as an installed app, notifications, Telegram, webhooks and feeds.
- Adding sources, finding duplicates, moving titles between sources, and Suwayomi backups, all
  without Suwayomi's own page.

<p>
<img src="docs/screenshots/title.webp" width="49%" alt="A title's page: cover, Continue button, tags and the chapter list">
<img src="docs/screenshots/reader.webp" width="49%" alt="The reader: chapter list on the left and a page in the long strip">
</p>

Every picture uses made-up titles from the test stand-in. More in [Features](docs/features.md).

**One reader.** Mangarove is made for one person and shares Suwayomi's one library and one record
of what was read. For several people, run one Suwayomi and one Mangarove for each.

Formerly called Yomu. Updating from it? See [CHANGELOG.md](CHANGELOG.md).

## Quick start

> [!CAUTION]
> **Without a login, anyone who can reach Mangarove can read and change your library.** Keep it on
> `127.0.0.1` until it has one: either its own, with a password or through your identity provider
> such as Authelia, Authentik or Keycloak ([Configuration](docs/configuration.md#login)), or a
> reverse proxy that asks for one, as
> [Reverse proxy](docs/reverse-proxy.md) shows with Caddy, nginx or Traefik, and Authelia or
> Authentik.

[`compose.example.yaml`](compose.example.yaml) starts Suwayomi and Mangarove together:

```sh
curl -o compose.yaml https://raw.githubusercontent.com/Gren-95/mangarove/main/compose.example.yaml
docker compose up -d
```

The first start builds the image, which takes a few minutes. Then open `http://127.0.0.1:8080` on
the same machine. If Suwayomi already runs, remove its service from the file and point
`SUWAYOMI_URL` at it. [Install](docs/install.md) has the details, `docker run`, updating and
backups.

## Documentation

| | |
|---|---|
| [Install](docs/install.md) | Compose and Docker, a port or a unix socket, health checks, updating, backups, moving to a new address |
| [Reverse proxy](docs/reverse-proxy.md) | Why a login in front is needed, and how: Caddy, nginx, Traefik, Authelia, Authentik |
| [Configuration](docs/configuration.md) | Every environment variable, its default and an example |
| [Features](docs/features.md) | Each part of the site, with screenshots, and the reader's keys |
| [Komga and Kavita](docs/komga-kavita.md) | Reading the same downloads in Komga or Kavita: what to set, scans and chapters marked read there |
| [Offline reading](docs/offline.md) | Installing the app, keeping chapters, notifications, and what browsers limit |
| [Automation](docs/automation.md) | Downloading ahead, cleaning up, Telegram, notifications, webhooks, feeds, Home Assistant |
| [Troubleshooting](docs/troubleshooting.md) | Suwayomi not answering, failing sources, missing covers, an app that does not update |
| [Development](docs/development.md) | Building, tests and the speed budget, screenshots, how the code is laid out |
| [Translating](docs/translating.md) | Adding a language, plurals and dates, and how texts are named in the code |

Security problems: see [SECURITY.md](SECURITY.md). To help, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Languages

Mangarove follows the browser's language, or the one chosen under Settings, This device: English,
German, Japanese, Estonian, Spanish, Brazilian Portuguese, French, Russian, Simplified Chinese,
Korean and Indonesian. All but English are machine translations that no fluent speaker has read
yet, so corrections are very welcome: [Translating](docs/translating.md) says how, even without
knowing Rust. Every text is in Fluent files in [`locales/`](locales/en).

## Support

If Mangarove is useful to you, you can [buy me a coffee](https://paypal.me/gren9559).

## License

[GPL-3.0](LICENSE). The Mangarove icon in `assets/logo` is drawn for this project and shares its
license. The other icons are from [Bootstrap Icons](https://icons.getbootstrap.com) (MIT).
The typeface is [M PLUS 2](https://github.com/coz-m/MPLUS_FONTS) ([OFL](assets/fonts/LICENSE)).
