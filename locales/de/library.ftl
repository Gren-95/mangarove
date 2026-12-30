# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = Bibliothek
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
    [one] { $count } Titel durchsuchen
   *[other] { $count } Titel durchsuchen
}
library-search-label = Titel durchsuchen
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = Alle
library-categories = Kategorien
library-edit-categories = Kategorien bearbeiten
library-select = Auswählen
library-select-hint = Mehrere Titel auswählen, um sie auf einmal zu ändern
library-favourites = Favoriten
library-other-titles = Andere Titel
library-favourite = Favorit
library-favourite-hint = Alle ausgewählten Titel als Favoriten markieren
library-unfavourite = Kein Favorit
library-unfavourite-hint = Die Favoriten-Markierung von allen ausgewählten Titeln entfernen
library-unread = Ungelesen
library-not-started = Nicht angefangen
library-downloaded = Heruntergeladen
# Name of the filter menu of publishing status.
library-status = Status
# Name of the filter menu of sources.
library-source = Quelle
library-tags = Tags
library-sort-by = Sortieren nach
library-sort-recent = Zuletzt gelesen
library-sort-unread = Meiste ungelesen
library-sort-added = Hinzugefügt
library-sort-title = Titel

## The covers

library-duplicates = { $count ->
    [one] Ein Titel ist vielleicht doppelt in deiner Bibliothek
   *[other] { $count } Titel sind vielleicht doppelt in deiner Bibliothek
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count } heruntergeladen
library-tags-hint = Einmal tippen für Titel mit einem Tag, nochmal für Titel ohne.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = Ausgewählte Titel
library-select-all = Alle angezeigten Titel auswählen
library-all-shown = Alle gezeigten
library-mark-read-hint = Alle Kapitel als gelesen markieren
library-mark-read = Gelesen
library-mark-unread-hint = Alle Kapitel als ungelesen markieren
library-mark-unread = Ungelesen
library-download-hint = Ungelesene Kapitel herunterladen
library-download = Download
library-delete-downloads-hint = Heruntergeladene Kapitel löschen
library-delete-downloads = Downloads löschen
library-refresh-hint = Die Quellen nach neuen Kapiteln fragen
library-refresh = Aktualisieren
library-move-hint = Zu anderen Quellen umziehen
library-move = Umziehen
library-compare-hint = Zwei bis sechs Titel nebeneinander vergleichen
library-compare = Vergleichen
library-remove-hint = Aus der Bibliothek entfernen
library-remove = Entfernen
library-done = Fertig
library-categories-hint = Für jeden ausgewählten Titel. Ein halb angehaktes Kästchen: Nur manche haben sie.
library-download-text = Die nächsten ungelesenen Kapitel jedes ausgewählten Titels.
library-next-5 = Nächste 5
library-next-10 = Nächste 10
library-all-unread = Alle ungelesenen

## An empty library, and searches that find nothing

library-empty = Deine Bibliothek ist leer
library-empty-text = Finde Titel in deinen Quellen und füge sie hinzu, oder hol eine frühere Bibliothek zurück.
library-find = Titel unter Entdecken finden
library-restore = Hattest du schon eine Bibliothek? Stell ein Suwayomi-Backup auf Suwayomis eigener Seite wieder her, unter Einstellungen, Backup.
library-none-filtered = Keine Titel passen zu diesen Filtern.
library-none = Keine Titel gefunden. Versuch weniger Wörter oder eine andere Kategorie.

## Publishing status of a title, from its source

status-ongoing = Laufend
status-completed = Abgeschlossen
status-hiatus = Pausiert
status-cancelled = Abgebrochen
status-licensed = Lizenziert
status-unknown = Status unbekannt

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = Ungelesen
library-chapters-bookmarked = Mit Lesezeichen
library-chapters-downloaded = Heruntergeladen
library-chapters-device = Auf diesem Gerät
library-chapters-by-source = Reihenfolge der Quelle
library-chapters-by-number = Nummer
library-chapters-by-date = Upload-Datum

## Texts the library's script fills in

js-library-selected = { $n } ausgewählt
js-library-undo = Rückgängig
js-library-undo-failed = Rückgängig machen hat nicht geklappt.
js-library-failed = Das hat nicht geklappt. Bitte versuch es noch einmal.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
    [one] { $count } Titel konnte nicht geändert werden: { $reason }
   *[other] { $count } Titel konnten nicht geändert werden: { $reason }
}
js-library-not-refreshed = { $count ->
    [one] { $count } Titel konnte nicht aktualisiert werden: { $reason }
   *[other] { $count } Titel konnten nicht aktualisiert werden: { $reason }
}
js-library-not-removed = { $count ->
    [one] { $count } Titel konnte nicht entfernt werden: { $reason }
   *[other] { $count } Titel konnten nicht entfernt werden: { $reason }
}
js-library-not-queued = { $count ->
    [one] { $count } Titel konnte nicht eingereiht werden: { $reason }
   *[other] { $count } Titel konnten nicht eingereiht werden: { $reason }
}
js-library-mark-read-question = { $count ->
    [one] Alle Kapitel von { $count } Titel als gelesen markieren?
   *[other] Alle Kapitel von { $count } Titeln als gelesen markieren?
}
js-library-mark-read = Als gelesen markieren
js-library-mark-unread-question = { $count ->
    [one] Alle Kapitel von { $count } Titel als ungelesen markieren?
   *[other] Alle Kapitel von { $count } Titeln als ungelesen markieren?
}
js-library-mark-unread = Als ungelesen markieren
js-library-delete-question = { $count ->
    [one] Die heruntergeladenen Kapitel von { $count } Titel vom Server löschen?
   *[other] Die heruntergeladenen Kapitel von { $count } Titeln vom Server löschen?
}
js-library-delete = Löschen
js-library-compare-count = Wähle zwei bis sechs Titel zum Vergleichen.
js-library-refreshing = { $count ->
    [one] Ein Titel wird im Hintergrund aktualisiert. Das Menü zeigt, wie weit es ist.
   *[other] { $count } Titel werden im Hintergrund aktualisiert. Das Menü zeigt, wie weit es ist.
}
js-library-removed = { $count ->
    [one] { $count } Titel aus der Bibliothek entfernt.
   *[other] { $count } Titel aus der Bibliothek entfernt.
}
# $name is the category.
js-library-added-to = { $count ->
    [one] { $count } Titel zu { $name } hinzugefügt.
   *[other] { $count } Titel zu { $name } hinzugefügt.
}
js-library-removed-from = { $count ->
    [one] { $count } Titel aus { $name } entfernt.
   *[other] { $count } Titel aus { $name } entfernt.
}
js-library-downloading = { $count ->
    [one] Lade für { $count } Titel herunter. Siehe Downloads.
   *[other] Lade für { $count } Titel herunter. Siehe Downloads.
}
library-continue-reading = Weiterlesen
library-resume-unread = { $count ->
    [one] Ein ungelesenes Kapitel
   *[other] { $count } ungelesene Kapitel
}

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = Fertig
finished-title = Fertig gelesene Titel
finished-count = { $count ->
    [one] { $count } fertig gelesener Titel kann nach { $shelf }
   *[other] { $count } fertig gelesene Titel können nach { $shelf }
}
finished-explain = Du hast sie alle ganz gelesen, und sie sind abgeschlossen. Sie verlassen ihre jetzigen Kategorien.
finished-why = Du hast alles gelesen, und der Titel ist abgeschlossen.
# A hint on the button that moves one title.
finished-leaves = Er verlässt seine jetzigen Kategorien
finished-move = Nach { $shelf } verschieben
finished-moved = Nach { $shelf } verschoben.
finished-stay = Hier lassen
finished-stay-all = Alle lassen, wo sie sind
