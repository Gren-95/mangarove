# Komga and Kavita

Komga and Kavita can read Suwayomi's downloads folder as it is, next to Mangarove. This page says
what works, what to set, and what is not shared.

Showing a Komga or Kavita library inside Mangarove is not planned. To read a Komga library in
Mangarove, use Suwayomi's Komga extension: it adds Komga as a source.

## What Suwayomi writes

- **CBZ files, once switched on.** In Suwayomi's settings, turn on downloading as CBZ
  (`server.downloadAsCbz = true` in `server.conf`). It is off by default, and then each chapter is
  a folder of images, which Komga does not read as a book. Chapters downloaded before the switch
  stay folders until downloaded again.
- **One folder per title and source:** `<downloads>/mangas/<source>/<title>/<group>_<chapter>.cbz`.
  The group comes first only when the chapter has one. Characters that a file name cannot hold
  are replaced.
- **A `ComicInfo.xml` in every chapter,** with the title as `Series`, the chapter number as
  `Number`, the chapter's name as `Title`, the author, the artist, the group as `Translator`, the
  genres, the description, the chapter's address at the source as `Web`, its date and the title's
  status.
- **No cover file in the folder.** Suwayomi keeps covers in `<downloads>/thumbnails`, so Komga and
  Kavita show the first page of the first chapter instead.

Give Komga and Kavita the downloads folder read only: they only need to read it, and nothing they
do can then change what Suwayomi and Mangarove rely on.

## Komga

- **The library:** point it at `<downloads>/mangas`. Komga makes a series of every folder with
  books in it, whatever the depth, so each title of each source is a series of its own.
- **Names and numbers:** Komga reads `ComicInfo.xml` when it refreshes metadata, so the series
  name, the chapter numbers and their names come out right, not only the file names.
- **New chapters:** Komga scans on a schedule. Set how often in the library's settings, or scan
  it by hand.
- **Chapters deleted by Suwayomi or Mangarove** go to Komga's trash, marked unavailable. They come
  back if the file returns; otherwise empty the trash, by hand or after each scan as the library
  is set.

## Kavita

- **The library:** a Manga library on `<downloads>/mangas`. Kavita wants every series in a folder
  of its own, which this is.
- **Names and numbers:** turn on "Enable Metadata (ComicInfo/Epub/PDF)" in the library, so the
  `Series` and `Number` from `ComicInfo.xml` are used. Without it Kavita reads the file names,
  such as `Group_Chapter 12.cbz`, which it also understands.
- **New chapters:** Kavita scans every night. For new chapters to show sooner, turn on Folder
  Watching under Admin settings, General; it is off by default. In Docker it can need a higher
  inotify limit, as Kavita's FAQ explains.
- **Chapters deleted by Suwayomi or Mangarove** leave Kavita when it scans again.

## Scanning right after a download

Komga scans on a schedule and Kavita every night, so new chapters can take hours to show there.
Mangarove can ask them to scan as soon as chapters are downloaded or deleted: set an address and
an API key for each (see [Configuration](configuration.md#komga-and-kavita)). It looks at the
number of downloaded chapters every two minutes, and asks once that number holds still, so a
batch of downloads makes one scan. Settings > Automation shows how the last scan went and has a
Scan now button. Without them set, nothing is asked.

## Things to know

- **Mangarove can delete chapters by itself.** With "Delete those chapters after reading" or a
  download limit under Automation, chapters it downloaded for you leave Komga and Kavita too.
  If you read there as well, keep them (Automation, Downloads), or download those titles in
  Suwayomi yourself: chapters you download yourself are never deleted by Mangarove.
- **Moving a title to another source** in Mangarove starts a new folder under the new source,
  so Komga and Kavita show a new series. The old one empties as its chapters are deleted.
- **Not shared:** what you have read, bookmarks and categories stay separate. Each app keeps its
  own.
- **Notes between chapters** that Mangarove leaves out (see
  [Features](features.md)) are still files, so Komga and Kavita show them if they were
  downloaded.

Marking a chapter read on both sides may come later: see
[issue 83](https://github.com/Gren-95/mangarove/issues/83).
