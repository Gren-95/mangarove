# Troubleshooting

Start with **Settings > Saved data > Maintenance**. It lists the titles that need attention and the
last errors, with addresses, keys and tokens left out so you can paste them into a report.
`docker logs mangarove` shows what the server said.

- [Mangarove cannot reach Suwayomi](#mangarove-cannot-reach-suwayomi)
- [Suwayomi refused the login](#suwayomi-refused-the-login)
- [A source fails](#a-source-fails)
- [A chapter does not open](#a-chapter-does-not-open)
- [Covers are missing or old](#covers-are-missing-or-old)
- [The installed app does not update](#the-installed-app-does-not-update)
- [Chapters kept on a device are gone](#chapters-kept-on-a-device-are-gone)
- [No notifications](#no-notifications)
- [Telegram stays silent](#telegram-stays-silent)
- [A webhook was switched off](#a-webhook-was-switched-off)
- [Downloads stop by themselves](#downloads-stop-by-themselves)
- [Restoring a backup fails](#restoring-a-backup-fails)
- [Feeds or Home Assistant ask for a login](#feeds-or-home-assistant-ask-for-a-login)
- [Every page warns that anyone can use Mangarove](#every-page-warns-that-anyone-can-use-mangarove)
- [Settings says a file was damaged](#settings-says-a-file-was-damaged)

## Mangarove cannot reach Suwayomi

The page says so and shows the address it asked. Usually:

- Suwayomi is not running, or still starting. That can take a minute.
- `SUWAYOMI_URL` points somewhere else. Inside a container, `localhost` is the container itself:
  use the name or address of Suwayomi's container, such as `http://suwayomi:4567`, and put both on
  the same Docker network.
- Suwayomi asks for a login: set `SUWAYOMI_AUTH`, `SUWAYOMI_USER` and `SUWAYOMI_PASSWORD`
  ([Configuration](configuration.md#suwayomi)).

`/healthz?deep=1` answers 503 with the reason while Suwayomi is away. Restarting Mangarove does not
help then; Mangarove itself stays healthy.

If About says your Suwayomi is outside the tested builds, things may still work. If something
breaks, say which build you have when you report it.

## Suwayomi refused the login

Suwayomi asks for a login and did not accept the one Mangarove has. Check `SUWAYOMI_AUTH` (it must
be the mode Suwayomi uses: `basic`, `simple` or `ui`), `SUWAYOMI_USER` and `SUWAYOMI_PASSWORD` or
`SUWAYOMI_PASSWORD_FILE`, then restart Mangarove. A wrong mode is named in the log.

## A source fails

Sources break when their site changes, is down, or puts a check in front of it.

- **See which.** Switch on **Settings > Automation > Ask each source whether it still answers**.
  A dot next to each source in Browse and Sources shows the result. Maintenance lists titles that
  failed in the last check for new chapters.
- **Update it.** Browse says when an extension has an update, with **Update all**. An update
  often fixes a source after its site changed.
- **Clear the built-in browser.** Suwayomi opens some sites in a browser of its own. **Maintenance >
  Clearing > Clear cookies and cache** helps when a source keeps failing its site check, or asks
  to sign in again and again.
- **Move the title.** On the title's page, **Other > Move to another source** switches it to another source and keeps
  read chapters, bookmarks and categories. Maintenance offers Move next to each title that needs
  attention.

## A chapter does not open

The reader says why, and offers what helps:

- **The source did not answer.** The site may be down, slow, or have changed. Try again later, or
  move the title to another source.
- **This chapter is gone at the source.** The source removed or renumbered it. Refreshing the
  chapter list (Refresh on the title's page) usually finds it again, under a new number.
- **This chapter no longer exists.** The chapter list changed since the link was made. Open the
  title to find the chapter again.

When a chapter has copies from other groups, the reader offers those too.

## Covers are missing or old

Mangarove keeps a small copy of every cover for good, so a new cover at the source does not show
up by itself.

- One title: **New cover** on its page, under **Other**.
- All titles: **Maintenance > Covers > Make all covers again**. They are made again from Suwayomi as
  you browse, which is slower for a while.
- Covers that look broken in Suwayomi too: **Maintenance > Clearing > Clear cached images**. Pages
  and covers kept from browsing are fetched again; downloads and the covers of your library stay.

If no cover loads at all, check that Mangarove can reach Suwayomi (above). Covers come through it.

## The installed app does not update

Every release installs the app anew the next time it reaches the server. If it seems stuck:

1. Make sure the site uses **HTTPS**. Without it there is no service worker, so nothing is kept or
   updated.
2. Open the site in the browser and **sign in to the proxy**. The update fetches pages with your
   login; while the login has run out, it waits and tries again later.
3. Close every window of the app, then open it again. A new version takes over once the old one is
   no longer open.
4. Still stuck: in the browser's site settings, clear the site's data. Chapters kept on that device
   are removed with it, and progress not yet sent is lost, so open the app online first.

## Chapters kept on a device are gone

- Safari may clear the data of a site that was not opened for a few weeks. Home screen apps are
  treated better.
- A private window forgets everything when it is closed.
- Another address is another site. After a move to a new address, keep the chapters again.

See [Offline reading](offline.md#what-browsers-limit).

## No notifications

- Notifications need HTTPS and must be switched on **on each device** under Settings > Automation.
- On an iPhone or iPad, add Mangarove to the home screen first and switch them on from there.
- **Tell me about new chapters** must be on, and the title must be in one of the chosen categories
  (or none ticked, for the whole library).
- Do not disturb holds messages during its hours.
- Mangarove only tells about chapters once they really open, and, when new chapters are
  downloaded first, waits up to half an hour for them.

## Telegram stays silent

Use **Send a test message**. When Telegram refused messages for good, the page says why: the bot
was blocked, or its token replaced. Connect it again. When `TELEGRAM_BOT_TOKEN` and
`TELEGRAM_CHAT_ID` are set on the server, the page cannot change them; fix them there. Set
`PUBLIC_URL` so the links in messages work.

## A webhook was switched off

A webhook that fails for three days is switched off, and the page says so. Check that the receiver
answers within 10 seconds, and that its address is right. Redirects are only followed on the same
host. Then switch it on again.

## Downloads stop by themselves

- The limit under **Chapters Mangarove keeps downloaded by itself, at most** was reached, and
  **When that is reached** is set to stop. Raise the limit, or let it remove the oldest read ones.
- The disk is nearly full: less than 2 GB or 5% free. Downloads shows it when
  [`DOWNLOADS_DIR`](configuration.md#where-mangarove-listens-and-keeps-its-data) is mounted. Free space
  under Downloads (delete read chapters, for one title or the whole library).

Chapters you downloaded yourself are never limited or removed.

## Restoring a backup fails

A file to restore may be up to 64 MB. nginx allows 1 MB unless told otherwise, so a larger file is
refused before it reaches Mangarove: add `client_max_body_size 64m;`
([Reverse proxy](reverse-proxy.md#things-every-proxy-needs)). A file that is not a Suwayomi backup
is refused after the check, and nothing changes.

## Feeds or Home Assistant ask for a login

The feed, calendar and status addresses must get past the proxy's login: let `/feed/` through
without it ([Reverse proxy](reverse-proxy.md)). They carry their own secret key. If the key leaked,
**Settings > Feeds > Make a new one** ends the old address.

## Every page warns that anyone can use Mangarove

Mangarove listens on an open address, and the page reached it without a proxy in between. Put
the [reverse proxy with a login](reverse-proxy.md) in front, and publish the port on `127.0.0.1`
only, or use a unix socket. If you are sure it is safe, for example on a machine only you use,
press **I know**; that hides it on this device.

## Settings says a file was damaged

Mangarove never stops for a damaged file in its data folder. It keeps the file beside the original
as `<name>.damaged-<time>`, starts without it, and says so. The settings in that file start over.
If you have a backup of the data folder, stop Mangarove, put the old file back and start it again
([Backups](install.md#backups)).
