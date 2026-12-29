# Development

Mangarove is a small Rust server ([axum](https://github.com/tokio-rs/axum)) that sends finished HTML
made with [maud](https://maud.lambda.xyz), with a few KB of plain JavaScript on top. Styles come
from [Tailwind](https://tailwindcss.com)'s standalone CLI, so there is no Node and no JavaScript
build step. Everything, scripts, styles, icons and the font included, is built into one binary.

## Building

The simplest way is Docker, which builds the styles, runs the unit tests and builds the server:

```sh
docker build -t mangarove .
```

Without Docker you need Rust and the [Tailwind standalone CLI](https://github.com/tailwindlabs/tailwindcss/releases)
(version 4.3.5, as in the `Dockerfile`). Build the styles first, since the server includes
`web/app.css`:

```sh
tailwindcss -i web/tailwind.css -o web/app.css --minify
cargo test
cargo run --release
```

Outside the image, `LISTEN` defaults to `127.0.0.1:8080` and `DATA_DIR` to `/data`, so set
`DATA_DIR` to a folder you can write, and `SUWAYOMI_URL` to a Suwayomi
([Configuration](configuration.md)). Or point it at the stand-in, below:

```sh
python3 tests/mock_suwayomi.py 4567 &
DATA_DIR=/tmp/mangarove cargo run --release
```

The image is built for x86-64.

## Checks

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` keep the code in one style,
with the settings in `.rustfmt.toml` and `.clippy.toml`. Clippy also refuses `unwrap` and `expect`
outside tests: a lock goes through `locked()` (`src/locked.rs`), which carries on after a panic
elsewhere, and what Mangarove cannot start without stops it with a message (`fatal` in
`src/main.rs`). The CI (`.github/workflows/ci.yml`) runs both, the unit tests and the image build
on every push and pull request, and Dependabot proposes updates of crates, images and actions
weekly.

## Releasing

Put the version in `Cargo.toml` and a part for it at the top of `CHANGELOG.md`, then push a tag
`v` and the version, such as `v0.34.0`. `.github/workflows/release.yml` makes the GitHub release
from that part of the changelog, and refuses if either is missing.

## Tests

`cargo test` runs the unit tests; the Docker build runs them too.

`bash tests/run.sh` runs the browser tests in Chromium, in about four minutes. They use
[a stand-in for the Suwayomi API](../tests/mock_suwayomi.py) with made-up titles, so they never
touch a real library, and each file starts from the same data with a freshly started app. It needs
Docker on Linux.

It builds the app with the `quick` profile (no link-time optimisation, no unit tests in the image),
and keeps what was compiled between builds, so a change is built again in about a minute. The
files run in three lanes at once, each with its own stand-in and apps, shared out by how long
each took last time (`tests/.timings`, not in git).

- `bash tests/run.sh test_reader` runs one file of `tests/browser/`: the quickest way to check a
  change while working on it.
- `BROWSERS="chromium firefox" bash tests/run.sh` runs them in Firefox too, for a bug that may be one
  browser's. `LANES=4` runs more at once.
- `SHOTS=1 bash tests/run.sh` also saves screenshots of the tests in `tests/shots/`.
- `BASE_PATH=/manga bash tests/run.sh` runs them with Mangarove under a path. Tests write the
  app's own paths with `at()` and compare what a page shows with `own()`, from
  `tests/browser/common.py`, so they pass both ways.

The stand-in can also be made to fail on purpose (Suwayomi down, slow writes, a broken source and
more); its docstring lists the hooks.

### Accessibility

`test_accessibility` checks the main pages against WCAG 2.2 AA as far as a browser can tell by
itself, without extra packages: every control has a name in the accessibility tree, form fields
have labels, ids are unique, images have alt text, text contrast holds in every theme (4.5:1, 3:1
for large text and icons), every focus stop has a visible ring and is not covered, nothing needs
sideways scrolling at 320px or with text at 200%, nothing moves when reduced motion is asked for,
dialogs give the focus back, and no script calls `alert()`, `confirm()` or `prompt()`. Ask with
`sure()`, `typed()` or `notice()` from `web/nav.js` instead; tests answer with `agree()` from
`tests/browser/common.py`.

`test_axe` runs [axe-core](https://github.com/dequelabs/axe-core) on the same pages, with its WCAG
2.2 A and AA rules, in every theme, at desktop and phone width, with folded parts and some dialogs
opened first. axe-core is only in the test image, pinned by version and checksum in
`tests/Dockerfile`. No rule is switched off; one that has to be goes into `OFF` in the test, with
the reason.

A screen reader still needs a person: what this test sees is what one would be given, not how it
sounds.

### The speed budget

`test_speed` keeps Mangarove fast: limits for the size of scripts and styles, the time to build
pages, requests per page, a library of 2,000 titles, a title with 1,200 chapters, scrolling very
tall pages, and the server's memory while it makes small images. Going over one fails the test. It
prints each figure next to the last release's from `tests/speed-baseline.json`, and writes this
run's to `tests/speed-latest-<browser>.json`, which a release copies into the baseline.

## Screenshots

The pictures in this documentation are made from the same stand-in, with its made-up titles and
plain placeholder covers and pages, never a real library:

```sh
bash tests/run.sh screenshots
```

[`tests/browser/screenshots.py`](../tests/browser/screenshots.py) opens each page at a fixed window
size (1280 by 800 on a desktop, 390 by 844 on a phone at twice the pixels) in the light theme, and
one dark library for the README. Chromium writes them as WebP into `docs/screenshots/`, replacing
what is there. Run it again after a change to the design, and add a page to its `PAGES` list when a
new part of the site needs a picture.

## How a page is served

1. The proxy has already signed the reader in. Mangarove has no accounts.
2. A handler in `src/pages/` reads the device's settings from its cookies (`src/settings.rs`), so
   the page comes out matching them and nothing moves after loading.
3. It asks Suwayomi through `src/suwayomi/`. Lists that many pages need (the library, categories,
   updates, sources) are kept in memory for a short while (`src/cached.rs`): an old value is still
   shown while a fresh one is fetched in the background.
4. maud builds the HTML inside the frame every page shares (`src/ui.rs`): the sidebar, or the
   bottom bar on a phone, the dialogs, and the scripts that page needs.
5. Scripts and styles are served from `/static/` with the version in the address, so browsers keep
   them until the next release. Answers are compressed with Brotli or gzip.
6. Every answer has a strict Content Security Policy: only scripts, styles, images and fonts from
   the site itself, no inline scripts, and no framing by other sites.
7. The service worker (`web/sw.js`) keeps the frame, the pages of kept chapters, and copies of
   the lists and titles last opened, shown only while the server is away. Everything else always
   comes from the server.

Work that runs by itself (downloading ahead, messages, webhooks, source checks, AniList details)
runs in background tasks started in `src/main.rs`.

## Code layout

| File | What it does |
|---|---|
| `src/main.rs` | Starts the server: reads the settings, builds the shared state, starts background work |
| `src/pages/` | One module per part of the site: its routes, handlers and HTML |
| `src/app.rs`, `src/ui.rs` | What the pages share: the server's state, and the frame of every page |
| `src/suwayomi/` | Every call to the Suwayomi API, by subject, including signing in to it |
| `src/settings.rs` | Settings of a device, kept in cookies |
| `src/i18n.rs`, `locales/` | Texts in each language, the language of a request, dates, texts for the scripts (see [Translating](translating.md)) |
| `src/automation.rs` | Downloading ahead, cleaning up, telling about new chapters |
| `src/telegram.rs`, `src/push.rs`, `src/webhooks.rs` | Telegram messages, notifications on devices, webhooks |
| `src/feeds.rs` | The feed, calendar and status addresses for readers and dashboards |
| `src/extensions.rs` | Updating sources; finding and installing them is in `src/suwayomi/extensions.rs` and `src/pages/sources.rs` |
| `src/status.rs` | Whether each source still answers |
| `src/migrate.rs`, `src/moves.rs` | Moving one title, or many, to another source |
| `src/duplicates.rs` | Finding titles that are probably in the library twice |
| `src/groups.rs` | Groups that translate a title, and the gaps between chapters |
| `src/calendar.rs` | When the next chapter of each title is likely to come |
| `src/stats.rs` | Reading statistics |
| `src/anilist.rs` | Score, reviews, threads, other names and details from AniList |
| `src/mangaupdates.rs` | The newest chapter out, translating groups and releases from MangaUpdates |
| `src/scanners.rs` | Asking Komga and Kavita to scan after downloads, and marking chapters read there |
| `src/tracking.rs`, `src/pages/tracking.rs` | Trackers: progress after reading, signing in, and a title's links |
| `src/privacy.rs` | Private categories |
| `src/images.rs`, `src/decode.rs`, `src/quality.rs` | Page images, preloading, smaller pages and cutting off empty borders |
| `src/space.rs`, `src/prune.rs` | The limit for downloads, the disk, and freeing space |
| `src/store.rs` | Files in the data folder, written whole or not at all |
| `src/health.rs` | `mangarove --health` for the Docker health check |
| `web/reader.js` | Loading pages, progress, joining chapters, scrolling by itself, paged reading |
| `web/offline.js`, `web/sw.js` | Chapters on the device, reading without a connection, notifications |
| `web/app.js` and the other scripts | What every page shares, and one script per page |
| `web/tailwind.css` | The theme colours and the few styles Tailwind classes cannot express |
| `src/accent.rs` | Accent colours other than yellow: shades per theme worked out for contrast, served as `/static/accent-<colour>.css` |
| `assets/` | Icons ([Bootstrap Icons](https://icons.getbootstrap.com)), app icons and the font |
| `assets/logo/` | The Mangarove icon: `mangarove.svg` is the source, and `make-icons.sh` draws every PNG from it (the app icons, `docs/logo`) in the test image |
| `tests/` | Browser tests, the Suwayomi stand-in they use, and the screenshot script |
| `examples/home-assistant/` | A Home Assistant package, card and secrets for [automation](automation.md#home-assistant) |

## Releases

`CHANGELOG.md` lists what changed in each version, and what needs doing by hand when updating.
[SECURITY.md](../.github/SECURITY.md) says how to report a security problem and what is in scope.
