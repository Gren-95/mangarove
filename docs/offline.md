# Offline reading and the app

Mangarove can be installed like an app, keep chapters on your phone or computer, and read them
without a connection. Progress made offline is sent when you are back.

All of this needs **HTTPS**: browsers only allow service workers, saved chapters and notifications
on a secure site. The [reverse proxy](reverse-proxy.md) gives you that. Plain `http://` works for
reading, but not for this page.

## Installing the app

| Device | How |
|---|---|
| Android (Chrome, Edge, Samsung Internet) | Open the site, then the browser menu, then **Install app** or **Add to Home screen** |
| iPhone and iPad (Safari) | Open the site, tap **Share**, then **Add to Home Screen** |
| Desktop (Chrome, Edge) | The install button at the end of the address bar, or the menu, then **Install** |
| Desktop Firefox | Firefox does not install sites as apps, but keeping chapters and offline reading work in a tab |

The installed app opens without the browser's bars, on the page chosen under **Settings > This
device > Open the app on**: the library as you left it, one category, Updates or another place.

It updates by itself: every release of Mangarove installs anew the next time the app reaches the
server.

## Keeping chapters

- **One chapter:** open the menu of a chapter (the three dots) on the title's page and choose
  **Keep on this device**, or use the phone button in the reader.
- **Several:** **Select** on the title's page, tick chapters, then **Keep here**.

Kept chapters are listed under **On this device** in the sidebar (on a phone, under **More**).
That page also shows the space they use and what the browser leaves for the site, and sets the
rules:

- **Keep at most** 250 MB, 500 MB, 1 GB, 2 GB, 5 GB or no limit.
- **When that is reached:** stop and say so, or remove the oldest read chapters.
- **Remove a chapter from this device once it is read.**

These rules belong to the browser on that device, not to the server.

## Reading without a connection

When the server cannot be reached, you stay where you are. The library, Updates, History,
Bookmarks, Favourites, Calendar, Statistics and the titles you opened before show as they last were (the latest
40 pages), with a line that says why and from when. Any other page waits at its address, with a way
to the chapters kept on the device. Either way the real page opens by itself once the server
answers. The reason is one of: the device has no network, the server cannot be reached (away from
home, a VPN may be off), or the server answers but Mangarove is not running.

Kept chapters open in the reader as usual. Progress is stored on the device and sent once the server
answers again.

Copies of pages are not made while private categories are shown. They go when you sign out, when
what is private changes, and with each new release.

**Settings > Check the connection** (off by default, per device) adds a small line that says when
Mangarove, Suwayomi or the network is away, or the sign in ended, and what still works. Waiting
progress is sent once it is back.

## Notifications

New chapters can come as a notification, also when Mangarove is closed. Switch it on per device
under **Settings > Automation > Notifications on this device**. What counts as new is set on the
same page, under **Tell me about new chapters**.

- On an **iPhone or iPad**, add Mangarove to the home screen first. Safari only offers
  notifications to installed web apps.
- There is one notification per check, opening the title or Updates, with the number on the app's
  icon where the system supports it.
- Notifications go through the push service of your browser's maker (Google, Mozilla, Apple or
  Microsoft) but carry no titles: the app asks Mangarove what is new when one arrives.

## What browsers limit

- **Space.** Each browser gives a site part of the free disk. Mangarove asks the browser to keep
  its data for good (`navigator.storage.persist`), but the browser decides. When the device is
  full, Mangarove says so instead of failing quietly.
- **Safari** may clear the data of a site you have not opened for a few weeks. Apps added to the
  home screen are treated better. Open the app now and then, or keep important chapters again.
- **Private windows** forget everything when closed.
- **Another address is another site.** Chapters kept for `https://manga.example.com` are not
  there for `https://old.example.com`. After [moving to a new address](install.md#moving-to-a-new-address),
  keep them again.
- **Signing out.** When the proxy's login runs out, kept chapters still open. Open the site and
  sign in to sync again.

See also [Troubleshooting](troubleshooting.md#the-installed-app-does-not-update).
