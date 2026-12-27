# Install

> [!WARNING]
> **Without a login, anyone who can reach Mangarove can read and change your library.** Before
> you open it to anyone, give it one: its own ([Configuration](configuration.md#login)) or a
> reverse proxy that asks for one, as [Reverse proxy](reverse-proxy.md) shows. Until then,
> publish it on `127.0.0.1` only, as below.

Mangarove needs a running [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server). It only talks
to Suwayomi's API, so you can keep using any other Suwayomi client next to it.

The image is `ghcr.io/gren-95/mangarove`, for amd64 and arm64 (a Raspberry Pi 4 or 5 with a 64-bit
system works). Each release is tagged by its version: `latest`, `0.41.0`, and `0.41` for a release
and its fixes. To build it yourself instead, see [Building it yourself](#building-it-yourself).

## With Compose

[`compose.example.yaml`](../compose.example.yaml) starts Suwayomi and Mangarove together.

1. Copy it to `compose.yaml` in an empty folder.
2. If Suwayomi already runs elsewhere, remove the `suwayomi` service and point `SUWAYOMI_URL`
   at it.
3. Start both:

   ```sh
   docker compose up -d
   ```

4. Open `http://127.0.0.1:8080` on the same machine. Add sources under **Browse > Manage sources** in
   Mangarove, or in Suwayomi's own page on `http://127.0.0.1:4567`. Suwayomi's page has no login
   either, so keep it on `127.0.0.1` too.
5. Put a [reverse proxy with a login](reverse-proxy.md) in front before you reach it from
   anywhere else.

All settings are in [Configuration](configuration.md).

## With `docker run`

If Suwayomi already runs:

```sh
docker run -d --name mangarove \
  -e SUWAYOMI_URL=http://your-suwayomi:4567 \
  -e LISTEN=0.0.0.0:8080 \
  -p 127.0.0.1:8080:8080 \
  -v mangarove-data:/data \
  ghcr.io/gren-95/mangarove:latest
```

`-p 127.0.0.1:8080:8080` publishes the port on this machine only. The proxy then reaches
Mangarove on `127.0.0.1:8080`, or by its container name on a shared Docker network.

## A port or a unix socket

Mangarove listens where `LISTEN` says:

- **A port**, such as `LISTEN=0.0.0.0:8080` inside the container. Publish it on `127.0.0.1` only,
  or not at all and let the proxy reach it over a Docker network.
- **A unix socket**, the image's default: `unix:/run/mangarove/mangarove.sock`. Nothing listens on
  the network at all, and only a proxy that can open the file reaches Mangarove. Share the folder
  with the proxy as a volume. [Reverse proxy](reverse-proxy.md#a-unix-socket-instead-of-a-port)
  shows how.

When Mangarove listens on an open address and a page comes without a proxy in between, every page
shows a warning until you press **I know**.

## Under a path

For `https://example.com/manga` instead of an address of its own, set `BASE_PATH=/manga` and
`PUBLIC_URL=https://example.com/manga`, and send that path to Mangarove. With Caddy, either keep
the path:

```caddy
example.com {
	handle /manga* {
		reverse_proxy mangarove:8080
	}
}
```

or take it off with `handle_path /manga*` instead of `handle`. Both work.

## Hardening

The example Compose file already does this, and it works with `docker run` too:

- `read_only: true`: the container writes only to `/data` and the socket folder.
- `cap_drop: [ALL]` and `no-new-privileges`: the server runs as user 3000 and needs no extra
  rights.
- `mem_limit: 512m`: plenty. The speed tests keep the server's memory under 200 MB while it makes
  small images of tall pages.

## Health checks

The image has a Docker `HEALTHCHECK`: `mangarove --health` asks the running server over the socket
or port in `LISTEN`, and exits with 1 when it does not answer. It does not need curl. Suwayomi
being down does not make Mangarove unhealthy.

- `/healthz` answers `ok` while Mangarove works.
- `/healthz?deep=1` also asks Suwayomi, and answers 503 with the reason when Suwayomi is down.
  Restarting Mangarove does not help then, so keep the two apart in monitoring.

With Uptime Kuma, for example: an HTTP monitor on `https://manga.example.com/healthz?deep=1` that
expects the keyword `ok`. Behind a login, use the address the proxy reaches Mangarove on instead.

## Updating

With Compose:

```sh
docker compose pull mangarove
docker compose up -d mangarove
```

With `docker run`, `docker pull ghcr.io/gren-95/mangarove:latest`, then start a new container with
the same volume.

Read [CHANGELOG.md](../CHANGELOG.md) before you update. It says when something needs doing by
hand. Mangarove was called Yomu before; the changelog also says how to update from it.

Your data stays in the `/data` volume. A file written by a newer Mangarove is kept as
`<name>.v<format>` before an older one writes over it, so going back loses nothing.

Installed apps update by themselves: every release makes the offline app install anew the next
time it reaches the server.


## Building it yourself

For another platform, or to run changes of your own, Docker builds the image from the source. It
takes a few minutes the first time, and runs the tests:

```sh
docker build -t mangarove https://github.com/Gren-95/mangarove.git
```

Then use `mangarove` where the commands above say `ghcr.io/gren-95/mangarove:latest`. In the
Compose file, put `build: https://github.com/Gren-95/mangarove.git` above its `image:` line and
update with `docker compose build --pull mangarove`. Every published image carries a signed
record of how it was built: `gh attestation verify oci://ghcr.io/gren-95/mangarove:latest --owner Gren-95`.

## Backups

Mangarove keeps little of its own. In `DATA_DIR` (`/data` in the image):

| File | Holds | If it is lost |
|---|---|---|
| `automation.json` | Automation settings, and which downloads Mangarove made itself | Settings start over; downloads it made before are no longer cleaned up |
| `telegram.json` | The Telegram bot connected in Settings | Connect the bot again |
| `webhooks.json` | Webhooks, with their secrets | Add them again; receivers that check the signature need the new secret |
| `moves.json` | Titles being moved to other sources | The list has to be made again |
| `feed-key` | The key in the feed and status addresses | Make a new address in Settings |
| `privacy-key` | The key that signs "Show private" for a while | Private titles hide again on every device. The PIN is kept by Suwayomi |
| `anilist.json` | What AniList said about linked titles: score, names, details | Fetched again when needed. Which titles are linked is kept by Suwayomi |
| `mangaupdates.json` | What MangaUpdates said about linked titles: newest chapter, groups, releases | Fetched again when needed. Which titles are linked is kept by Suwayomi |
| `chapters.json` | Titles and numbers of chapters shown, to find renumbered ones | Old links to renumbered chapters open the title instead |
| `covers/` | Small copies of covers, kept for good | Made again on the next visit. Maintenance makes them again on purpose, and New cover on a title's page fetches its current cover |
| `push-key`, `push.json` | The key that signs notifications, and the devices switched on | Switch notifications on again on each device |

Copy the folder to back it up.

Reading progress, categories, notes, chapter views and the library itself are kept by Suwayomi,
so back up Suwayomi too. **Settings > Saved data > Maintenance** makes a Suwayomi backup and
downloads it. Such a backup can hold sign-ins to trackers: it is sent only as a download to the
one who asked, with `Cache-Control: no-store`, and Mangarove keeps no copy. A file to restore may
be up to 64 MB.

**Settings > Saved data** also exports the settings of a device and of automation as one file, to
carry to another device or another Mangarove.

### When a file is damaged

Files are written whole or not at all, so a full disk or a crash leaves the old file. A damaged
file never stops the server: it is kept beside the original as `<name>.damaged-<time>`, Mangarove
starts without it, and Settings says so. A file from a newer Mangarove is used as far as it is
understood, and copied as `<name>.v<format>` before it is written over.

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
