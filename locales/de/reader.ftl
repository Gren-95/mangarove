# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = Zurück
reader-chapters = Kapitel
reader-auto = Automatisch scrollen
# Tooltip; (s) is the key for it.
reader-auto-key = Automatisch scrollen (s)
reader-bookmark = Lesezeichen für dieses Kapitel
# Tooltip of the bookmark button.
reader-bookmark-short = Lesezeichen setzen
reader-keep = Auf diesem Gerät behalten
reader-full = Vollbild
# Tooltip; (f) is the key for it.
reader-full-key = Vollbild (f)
reader-settings = Einstellungen
reader-previous = Vorheriges Kapitel
reader-next = Nächstes Kapitel
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = Kapitel und Seiten
# Tooltip of the page count; (c) is the key for it.
reader-count-key = Kapitel (c)

## At the end of the last chapter

reader-end-finished = Du hast diesen Titel zu Ende gelesen.
reader-end-latest = Das war das neueste Kapitel.

## Pages and chapters that did not load

reader-failed-page = Seite, die nicht geladen wurde
reader-try-again = Erneut versuchen
reader-try-all-again = Alle erneut versuchen
reader-stuck = Das nächste Kapitel wurde nicht geladen.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = Scrollt automatisch
reader-auto-stop = Scrollen stoppen
# Tooltips; the key is in brackets.
reader-auto-stop-key = Stopp (s)
reader-slower = Langsamer
reader-slower-key = Langsamer (-)
reader-faster = Schneller
reader-faster-key = Schneller (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = So liest du hier
reader-hint-bars = Tippe auf die Seite, um die Leisten ein- oder auszublenden.
reader-hint-count = Tippe auf die Seitenzahl für die Kapitel.
reader-hint-gear = Unter dem Zahnrad findest du die Einstellungen und kannst Kapitel auf diesem Gerät behalten.
reader-hints-done = Verstanden

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = Zu einer Seite springen, sie speichern oder teilen (g)
reader-page = Seite
reader-close = Schließen
reader-go-to-page = Zu Seite springen
reader-go = Los
reader-save-page = Diese Seite speichern
reader-share-page = Diese Seite teilen
reader-page-error = Die Seite konnte nicht abgerufen werden. Bitte versuch es noch einmal.

## Keyboard shortcuts, the list opened with ?

reader-keys = Tastenkürzel
reader-key-next = Nächstes Kapitel
reader-key-previous = Vorheriges Kapitel
reader-key-turn = Im Seitenmodus: umblättern
reader-key-down = Nach unten scrollen
reader-key-zoom = Vergrößern, verkleinern, zurücksetzen
reader-key-auto = Automatisch scrollen oder anhalten
reader-key-speed = Beim automatischen Scrollen: schneller, langsamer
reader-key-chapters = Kapitel
reader-key-page = Zu einer Seite springen
reader-key-full = Vollbild
reader-key-bookmark = Lesezeichen für das Kapitel
reader-key-back = Zurück zum Titel
reader-key-list = Diese Liste
reader-zoom-note = Zoomen geht auch mit zwei Fingern, Doppeltippen oder Strg und dem Mausrad.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = Keine Gruppe genannt
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = Auch von
# Description of a page picture for screen readers.
reader-page-alt = Seite { $page } von { $total }
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = Kapitel { $first } fehlt bei dieser Quelle.
reader-gap-many = Die Kapitel { $first } bis { $last } fehlen bei dieser Quelle.
reader-other-sources = In anderen Quellen suchen

## A chapter that did not open

reader-source-said = Die Quelle meldete: { $cause }
reader-update-offer = Für diese Quelle gibt es ein Update. Das behebt so etwas oft.
reader-update = Updaten
reader-refresh = Kapitelliste aktualisieren
reader-open-title = Titel öffnen
reader-move = Zu einer anderen Quelle umziehen
# Back to the title's page.
reader-title = Titel
reader-library = Zur Bibliothek
reader-skip = Zum Kapitel danach springen
reader-refresh-on-title = Kapitelliste auf der Titelseite aktualisieren

## Texts the reader's script fills in

js-reader-page-retrying = Seite { $n } wurde nicht geladen. Neuer Versuch…
js-reader-page-failed = Seite { $n } wurde nicht geladen
js-reader-page-loading = Lade Seite { $n }…
js-reader-not-on-device = Das nächste Kapitel ist nicht auf diesem Gerät.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }: Seite { $page } von { $total }, Kapitel
js-reader-count-pair = { $shown }: Seiten { $first } und { $second } von { $total }, Kapitel
js-reader-bookmarked = Lesezeichen gesetzt
js-reader-bookmark-removed = Lesezeichen entfernt
js-reader-failed = Das hat nicht geklappt. Bitte versuch es noch einmal.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/min
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, Seite { $page } von { $total }
js-reader-go-to-page = Zu Seite springen (1 bis { $total })
