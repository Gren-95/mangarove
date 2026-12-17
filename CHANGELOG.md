# Changes

## 0.9.0

- **Sources:** Browse shows source updates with Update all, Look now, and extensions that no
  longer get updates, with the titles that use them.
- **Chapters that do not open** say why (Suwayomi down, gone at the source, the source failing)
  and offer what helps, including an update of the source when there is one.
- **Chapter list:** newest or oldest first, by source order, number or upload date; filters for
  unread, bookmarked, downloaded and on this device; Where I stopped and Go to chapter.
- **Tags** on the page of a title, and a tag filter in the library.
- **Scroll by itself** in the reader, with the speed in Settings.
- **Health check:** `mangarove --health` and a Docker `HEALTHCHECK`; `/healthz?deep=1` also asks
  Suwayomi.

## 0.8.0: Yomu is now Mangarove

"Yomu" means "to read" in Japanese, and many reading apps already use it, other manga readers
among them. The new name is Mangarove: manga and mangrove. Nothing else changes in this release.

The repository moved to `github.com/Gren-95/mangarove`. Old links and clones still work, as GitHub
sends them on.

### What stays as it was

- Settings saved on each device, the remembered library view, category icons and automation all
  carry over. Old cookie names (`yomu_*`) are read once and replaced.
- Chapters kept on a device and progress not sent yet stay, as long as the site keeps its address.
- `/data` and the settings from the environment keep their names.

### What to change when updating

- **Image and container:** the binary is now `mangarove`, and the image is built as
  `mangarove:latest`. Rename the service and container in your Compose file if you like.
- **Keep your data volume.** If your Compose file says `yomu-data:/data`, keep that volume name, or
  copy the data over first. A volume with a new name starts empty, and the list of downloads made
  by the automation lives there.
- **Unix socket:** the default is now `unix:/run/mangarove/mangarove.sock`. If your proxy talks to
  the old `/run/yomu/yomu.sock`, either mount the shared folder at `/run/mangarove` and point the
  proxy at `mangarove.sock`, or keep the old path with `LISTEN=unix:/run/yomu/yomu.sock`.
- **Reverse proxy:** nothing to change unless you also give the site a new address.

### Before moving to a new address

Chapters kept on a device and progress made without a connection belong to the address of the
site. Open the site once at the old address while connected, so unsent progress reaches the
server, then move. Keep chapters on the device again at the new address.

An installed app keeps its old name and icon until the browser updates it or it is installed again.
