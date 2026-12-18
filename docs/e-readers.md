# E-readers

Read on a Kobo, a Kindle or another e-reader with [KOReader](https://koreader.rocks), and go on in
Mangarove at the same page. Mangarove builds no second catalogue and no second sync: Suwayomi has
both. Settings > E-readers shows the address to use, what Suwayomi's settings decide, and signs
Suwayomi in to KOReader sync. For reading Mangarove itself on an e-ink screen, see
[E-ink screens](#reading-mangarove-on-an-e-ink-screen) below.

There are two ways to read:

- **Page by page, with Wi-Fi.** KOReader opens a chapter from Suwayomi's catalogue and fetches each
  page as you turn to it. Suwayomi counts each page as progress (its setting "pages read page by
  page count as progress", on unless changed), so Mangarove goes on there. Nothing else to set up.
- **Downloaded, without Wi-Fi, with KOReader sync.** KOReader downloads the chapter as a CBZ file.
  KOReader and Suwayomi both use a KOReader sync server (the public `https://sync.koreader.rocks/`
  or your own): KOReader sends its page there, Suwayomi asks for it when the chapter opens in
  Mangarove, and pages read in Mangarove are sent there for KOReader.

## The catalogue

1. **Give Suwayomi a login KOReader can use.** KOReader cannot use a login page, only a user name
   and password (HTTP Basic). Set Suwayomi's login to Basic (`server.authMode = BASIC_AUTH` with
   `server.authUsername` and `server.authPassword`, or Suwayomi's own settings), and Mangarove's
   `SUWAYOMI_AUTH=basic` with the same login. With Simple or UI login, Suwayomi still accepts the
   user name and password for the catalogue and for reading page by page, but not for downloading
   whole chapters or for covers.
2. **Let the catalogue past your proxy's login.** E-readers cannot get through a login page such as
   Authelia's either. Send `/api/opds/` and `/api/v1/` to Suwayomi without it, and let Suwayomi's
   own login keep others out, as for `/feed/` in [Reverse proxy](reverse-proxy.md). Never do this
   while Suwayomi has no login: anyone could read and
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
   - On an address of Suwayomi's own: set [`SUWAYOMI_PUBLIC_URL`](configuration.md#address-and-time) to it, so Settings shows that one,
     and let the same paths through there.

   A proxy that asks for a user name and password itself (HTTP Basic, such as Caddy's
   `basic_auth`) also works with KOReader, but then only one of the two can ask: KOReader sends one
   user name and password.
3. **In KOReader:** in the file browser, open the search menu, OPDS catalog, and add one with the
   address from Settings and Suwayomi's user name and password. Download chapters in Mangarove
   first to get them as files; any chapter can be read page by page.

## KOReader sync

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

## Limits

- Only KOReader. The own readers of Kobo and Kindle have no catalogue and no KOReader sync.
- Progress is kept per chapter. KOReader knows nothing of the next chapter, the title's other
  chapters or what is unread; Mangarove's lists only change after Suwayomi learnt the page.
- Suwayomi asks the sync server when a chapter opens, not while it is open: start the chapter again
  to see a page read meanwhile on the e-reader.
- Matching by file name depends on the name KOReader gives the downloaded file, so keep Binary.
- Suwayomi's setting "skip the chapter metadata feed" (for KOReader's automatic downloads) ignores
  Ask and keeps Suwayomi's page.
- One sync account per Suwayomi, like one reader per Mangarove.

## Reading Mangarove on an e-ink screen

The browser of an e-reader can also open Mangarove itself. Settings > This device > **E-ink
screen** suits it:

- **Black on white:** the Paper theme, also a theme of its own under Theme.
- **Nothing moves:** no transitions or animations, which e-ink draws slowly and leaves ghosts of.
- **Larger buttons:** everything to tap is at least 56 px high.
- **Turning pages** instead of scrolling: one page at a time.
- **Grey pages as wide as the screen:** the image quality "Grey, screen size" makes each page a
  grey JPEG on the server, as wide as the screen in steps of 100 px, so less has to travel over the
  e-reader's slow Wi-Fi. It can also be chosen without the e-ink setting.

Theme, the way pages follow each other and the quality only change while not chosen on purpose:
a choice made on this device, or for one title, stays.
