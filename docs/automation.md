# Automation

What Mangarove does by itself is set under **Settings > Automation**. These settings are kept on
the server (in `automation.json`), so they are the same on every device.

![Settings, Automation: downloads while reading, cleaning up, limits and source checks](screenshots/automation.webp)

- [Downloading ahead and cleaning up](#downloading-ahead-and-cleaning-up)
- [Checking sources](#checking-sources)
- [Messages about new chapters](#messages-about-new-chapters)
- [Telegram](#telegram)
- [Notifications on devices](#notifications-on-devices)
- [Webhooks](#webhooks)
- [Feeds and dashboards](#feeds-and-dashboards)
- [Home Assistant](#home-assistant)

## Downloading ahead and cleaning up

Downloads are saved by Suwayomi on the server. Mangarove decides what to ask for:

- **While reading, keep the next chapters downloaded:** off, 2, 3, 5 or 10. Works for titles in
  your library.
- **For favourites** (with [favourites](features.md#favourites) on): as many as above, or 2, 3, 5
  or 10 in their place, so the titles you follow most are always ready.
- **Delete those chapters after reading.** Chapters you downloaded yourself or bookmarked are
  never deleted.
- **Download new chapters before telling about them.** New chapters in the categories chosen under
  New chapters, or in the whole library. A message waits up to half an hour for them, then says
  which are not saved. Cleaning up after reading includes them.
- **New chapters of one title, at most, each check:** 3, 10 or 25, so a title that was just moved
  does not download hundreds of chapters.
- **Chapters Mangarove keeps downloaded by itself, at most:** no limit, 100, 250, 500, 1000 or
  2500. **When that is reached:** stop and say so, or remove the oldest read ones. Only its own
  downloads count and are removed.

When the disk is nearly full (less than 2 GB or 5% free), Mangarove stops downloading by itself in
any case. It can only see the disk when Suwayomi's downloads folder is mounted as
[`DOWNLOADS_DIR`](configuration.md#where-mangarove-listens-and-keeps-its-data).

Separately from this, the server always pulls the next 5 chapters of what you read into
Suwayomi's cache, so turning a chapter is quick. That is not a download and needs no setting.

The **Downloads** page shows the queue, and frees space again: delete the read chapters or all of
them, for one title or the whole library.

## Checking sources

**Ask each source whether it still answers:** off, every hour, every few hours, or daily. One
source at a time, for the first page of its popular list. The result shows as a dot next to each
source in Browse and Sources.

## Messages about new chapters

Suwayomi looks for new chapters on its own schedule (Updates shows when, and has **Check now**).
Mangarove notices what came in and tells you, once the chapters really open:

- **Tell me about new chapters:** as notifications on the devices switched on, and in Telegram
  when it is connected. One message per check.
- **Only for these categories:** tick none to hear about the whole library.
- **Only about favourites** (with [favourites](features.md#favourites) on): only new chapters of
  favourites, in the chosen categories.
- **Do not disturb:** messages wait during the hours you choose, and the chapters that came in the
  meantime arrive in one message. Times are the server's, from `TZ`.
- **Private categories:** count only ("1 new chapter in private categories"), or name the titles.

Webhooks have their own events and categories (see [Webhooks](#webhooks)).

## Telegram

Settings > Automation > Telegram connects a bot step by step:

1. In Telegram, open [@BotFather](https://t.me/BotFather), send `/newbot`, and choose a name and a
   user name ending in `bot`. It answers with a token.
2. Paste the token in Mangarove and press **Check**. It stays on the server, and only its last four
   characters are shown.
3. Press **Open @yourbot**, then **Start** in Telegram. For a group, add the bot to the group and
   send the code Mangarove shows there. The code works once, for ten minutes. If that does not
   work, Mangarove asks for the chat ID instead.

**Send a test message** checks it. When Telegram refuses messages for good (the bot was blocked or
its token replaced), the page says so.

Messages list the new chapters with links, so set
[`PUBLIC_URL`](configuration.md#address-and-time). New chapters can be downloaded first (see
above), so the message waits for them and says which are not saved.

To set the bot on the server instead, use `TELEGRAM_BOT_TOKEN` and `TELEGRAM_CHAT_ID`
([Configuration](configuration.md#telegram)). Then the page shows it and cannot change it.

## Notifications on devices

New chapters as a notification on your phone or computer, also when Mangarove is closed. Switch it
on per device under **Notifications on this device** on the same page; on an iPhone, add Mangarove
to the home screen first. See [Offline reading](offline.md#notifications) for what browsers need.

## Webhooks

Settings > Automation > Webhooks calls addresses when something happens:

| Event | When |
|---|---|
| `new_chapters` | New chapters, once they really open, as for Telegram |
| `download_failed` | A download failed |
| `downloads_done` | Downloads finished |
| `check_done` | A check for new chapters finished |
| `failing` | A title or source keeps failing |
| `title_finished` | A title was read to its end |

Each webhook has its own events, categories and form: JSON (Home Assistant, n8n and others),
Discord or ntfy. Titles of private categories are only counted. There can be up to 20 webhooks.

The JSON form looks like this:

```json
{"version": 1, "event": "new_chapters", "at": "2026-12-18T10:00:00Z", "site": "https://manga.example.com",
 "text": "2 new chapters\n...", "titles": [{"id": 12, "title": "...", "url": "https://manga.example.com/m/12",
 "chapters": [{"id": 345, "name": "Chapter 41", "url": "https://manga.example.com/r/345"}]}]}
```

### Checking the signature

Every call has the headers `X-Mangarove-Event`, `X-Mangarove-Timestamp` and `X-Mangarove-Signature`.
The signature is `sha256=` and the HMAC-SHA256 of `timestamp.body` with the webhook's secret
(**Copy secret**). Check it like this:

```python
import hashlib, hmac

expected = "sha256=" + hmac.new(secret.encode(), f"{timestamp}.{body}".encode(), hashlib.sha256).hexdigest()
valid = hmac.compare_digest(expected, signature)
```

### Delivery

A receiver has 10 seconds to answer. A failed call is tried again after 1, 5 and 30 minutes, and a
webhook that fails for three days is switched off, which the page says. Redirects are only followed
on the same host. Addresses are shown shortened and never written to the log.

### Receivers

- **Home Assistant:** see [Home Assistant](#home-assistant) for a package to copy.
- **Discord:** in a channel's settings, Integrations > Webhooks, copy the address and choose the
  Discord form.
- **ntfy:** use `https://ntfy.sh/<your topic>` (or your own server) with the ntfy form. The title
  of the push names the event; a tap opens the title.

## Feeds and dashboards

Feed readers and dashboards cannot sign in, so **Settings > Feeds** makes an address with a long
secret key, such as `https://manga.example.com/feed/<key>/updates.xml`. The key only opens these,
only for reading. **Make a new one** ends the old address.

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

Behind a proxy that asks for a login, let `/feed/` through without it.
[Reverse proxy](reverse-proxy.md) shows how for Caddy, nginx and Traefik. With Caddy:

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

## Home Assistant

Mangarove on a Home Assistant dashboard and in automations, without an integration to install.
[`examples/home-assistant/`](../examples/home-assistant) holds a package, a dashboard card and the
lines for `secrets.yaml`:

- **Sensors**, from `status.json` every five minutes: unread chapters (with the newest chapters, the
  categories and the last check as attributes), titles to read, new today, downloads waiting and
  failed, failing titles, and whether Mangarove and Suwayomi answer.
- **A phone notification** for new chapters, with a button that opens the first one, from a webhook.
- **A lamp that flashes** when a title of one category gets a chapter, from a second webhook that
  only has that category.

To set it up:

1. In Mangarove, Settings > Feeds: make the address, and copy the `status.json` one.
2. In Home Assistant's `secrets.yaml`, add the lines from
   [`secrets.example.yaml`](../examples/home-assistant/secrets.example.yaml): the status address,
   and two long random texts as webhook IDs. The address and the IDs work like passwords, so they
   stay out of the package.
3. Turn on packages in `configuration.yaml` if they are not on yet
   (`homeassistant: packages: !include_dir_named packages`), copy
   [`mangarove.yaml`](../examples/home-assistant/mangarove.yaml) into `packages/`, and change
   `notify.mobile_app_my_phone` and `light.reading_lamp` to your own.
4. In Mangarove, Settings > Automation > Webhooks: add
   `http://homeassistant.local:8123/api/webhook/<first ID>` in the JSON form for "New chapters", and
   the second ID for the lamp, choosing its category.
5. Restart Home Assistant, then add the card from
   [`dashboard-card.yaml`](../examples/home-assistant/dashboard-card.yaml) (Edit dashboard, Add card,
   Manual).

The webhooks only accept calls from the home network (`local_only`). Home Assistant cannot check the
signature header, so the long webhook IDs are what keeps others out. Behind a proxy that asks for a
login, `/feed/` has to be let through for the sensors (see [Feeds and dashboards](#feeds-and-dashboards)).

The package was checked with Home Assistant 2026.12's configuration check.
