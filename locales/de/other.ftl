# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [one] Kapitel { $first } fehlt
   *[other] Die Kapitel { $first } bis { $last } fehlen
}

## Saved searches, under Browse

other-search-needs-name = Eine gespeicherte Suche braucht einen Namen
other-searches-at-most = Höchstens { $most } Suchen können gespeichert werden

## Favourites

favourites-title = Favoriten
favourites-shown-as = Favoriten anzeigen
favourites-by-category = Nach Kategorie
favourites-together = Alle zusammen
favourites-none = Noch keine Favoriten. Markiere einen Titel mit dem Stern auf seiner Seite oder wähle in der Bibliothek mit „Auswählen“ mehrere aus.
favourites-suwayomi-note = Favoriten speichert Mangarove. Suwayomi und seine anderen Apps zeigen sie nicht an.

## The setup walkthrough, on a first start

setup-title = Mangarove einrichten
setup-step = Schritt { $step } von { $steps }
setup-welcome = Willkommen bei Mangarove
setup-welcome-text = Ein paar Entscheidungen, bevor es losgeht. Für jede ist schon etwas gewählt, und alle lassen sich später in den Einstellungen ändern.
setup-device-note = Sprache und Design werden auf diesem Gerät gespeichert, so kann jedes Handy und jeder Computer eigene haben.
setup-favourites = Favoriten
setup-favourites-text = Markiere die Titel, die du am liebsten magst, mit einem Stern. Sie bekommen in jeder Kategorie eine eigene Zeile, einen Filter und eine Seite, die sie aus allen Kategorien sammelt, mit neuen Kapiteln zuerst. Ein Titel bleibt in seinen Kategorien.
setup-other-sites = Details von anderen Websites
setup-other-sites-text = Die Seite eines Titels kann Diskussionen, andere Namen und Details von AniList zeigen sowie das neueste Kapitel und Gruppen von MangaUpdates. Um sie zu finden, sendet Mangarove die Namen deiner Titel an diese Websites.
setup-ready = Fertig
setup-ready-text = Das war's. Füge unter Entdecken Quellen hinzu, um Titel zu finden, und schau in den Einstellungen nach Downloads im Voraus, Nachrichten zu neuen Kapiteln und mehr.
setup-back = Zurück
setup-next = Weiter
setup-finish = Jetzt lesen

## Background work: a line in the menu, and pages that wait for it

work-dismiss = Meldung ausblenden
work-refreshing-one = Aktualisiere { $title }
work-refreshing = Aktualisiere Titel: { $done } von { $total }
work-refreshed = { $count ->
    [one] Ein Titel aktualisiert
   *[other] { $count } Titel aktualisiert
}
work-refresh-failed = { $count ->
    [one] Einer von { $total } nicht aktualisiert: { $reason }
   *[other] { $count } von { $total } nicht aktualisiert: { $reason }
}
work-refresh-failed-one = Nicht aktualisiert: { $reason }
work-refresh-failed-named = Nicht aktualisiert: { $title }. { $reason }
work-moving = Ziehe { $title } um
work-moving-a-title = Ziehe einen Titel um
work-moved = Zur neuen Quelle umgezogen
work-move-failed = Nicht umgezogen: { $reason }
work-looking = Frage die Repositorys nach neuen Quellen
work-looked = Die Liste der Quellen ist aktuell
work-look-failed = Die Repositorys haben nicht geantwortet: { $reason }
work-downloading = Lade Kapitel herunter: { $done } von { $total }
work-downloaded = Downloads fertig
work-wait-details = Hole Details und Kapitel von { $source }
work-wait-chapters = Hole die Kapitel von { $source }
work-wait-note = Das läuft weiter, wenn du die Seite verlässt, und das Menü zeigt, wie weit es ist.
