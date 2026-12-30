# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = Zurück
# The cover; it opens a larger view.
title-larger-cover = Größeres Cover
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = Lesen: { $chapter }
title-continue = Weiter: { $chapter }
# Every chapter is read: from the last one again.
title-reread = Nochmal: { $chapter }
title-in-library = In der Bibliothek
title-remove = Entfernen
title-remove-question = Diesen Titel aus deiner Bibliothek entfernen?
title-add = Zur Bibliothek
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = Das scheint schon in deiner Bibliothek zu sein:
# After a title in that list: the source it is read from.
title-already-from = von { $source }
title-source-not-installed = Quelle nicht installiert
title-compare = Vergleichen
title-refresh = Aktualisieren
title-refresh-hint = Die Quelle nach neuen Kapiteln fragen
title-share = Teilen
title-share-hint = Link teilen oder kopieren
title-source-gone = Die Quelle dieses Titels ist nicht mehr installiert, daher bekommt er keine neuen Kapitel. Wähle mit Umziehen eine andere.

## Tabs: About, Comments, Other

title-tabs = Mehr zu diesem Titel
title-tab-about = Über
title-tab-comments = Kommentare
title-tab-other = Sonstiges
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status } auf { $source }
title-no-tags = Noch keine Tags.
title-tag-in-library = Titel in deiner Bibliothek mit dem Tag { $tag }
# A small search button after a tag.
title-tag-in-source = { $tag } in dieser Quelle
title-tag-in-source-hint = In dieser Quelle danach suchen
# Unfolds the tags; $count is how many there are.
title-show-all = Alle { $count } zeigen
title-show-fewer = Weniger zeigen
# Unfold and fold a long text.
title-more = Mehr
title-less = Weniger
title-no-description = Die Quelle liefert keine Beschreibung.
title-loading = Lädt…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = Wertungen, Rezensionen und Forenthreads können von AniList kommen. Schalte das ein unter { $link }.
title-comments-off-link = Einstellungen, unter Automatisierung
title-move = Zu einer anderen Quelle umziehen
title-open-at-source = Auf der Website der Quelle öffnen
title-new-cover = Neues Cover
title-new-cover-hint = Das aktuelle Cover der Quelle holen
title-categories = Kategorien
title-note = Notiz
title-note-hint = Eine eigene Notiz zu diesem Titel
title-edit-note = Bearbeiten
title-add-note = Notiz hinzufügen
title-note-example = Zum Beispiel: beim Turnier aufgehört
title-note-kept = In Suwayomi gespeichert, daher zeigt jedes Gerät sie an. Die Bibliothekssuche durchsucht auch Notizen.
title-cancel = Abbrechen
title-save = Speichern
title-done = Fertig
# The larger cover.
title-cover-of = Cover von { $title }
# The name of the file when the cover is saved.
title-cover-file = { $title } Cover

## Where the text comes from, such as "From AniList"

title-from = Von { $source }

## AniList: names and facts in the About tab

title-also-called = Auch bekannt als
title-all-names = Alle Namen
title-fewer-names = Weniger Namen
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $kind } ab { $year }, { $status }
    [ky] { $kind } ab { $year }
    [ks] { $kind }, { $status }
    [ys] Ab { $year }, { $status }
    [y] Ab { $year }
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = Story und Zeichnungen von { $names }
title-facts-story-and-art = Story von { $story }, Zeichnungen von { $art }
title-facts-story = Story von { $names }
title-facts-art = Zeichnungen von { $names }
title-more-from-anilist = Mehr von AniList
title-description = Beschreibung
title-tags = Tags
title-related = Verwandte Titel
title-similar = Ähnliche Titel
title-search-sources = Deine Quellen durchsuchen
title-name-opens-search = Ein Name startet eine Suche in deinen Quellen.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = Wertungen, Rezensionen und Forenthreads zu diesem Titel. Beim Nachschlagen wird sein Name an AniList gesendet.
title-find-on-anilist = Auf AniList suchen
title-mu-ask = Das neueste Kapitel, das irgendwo erschienen ist, und welche Gruppen diesen Titel übersetzen. Beim Nachschlagen wird sein Name an MangaUpdates gesendet.
title-find-on-mu = Auf MangaUpdates suchen
# $name is the name that was looked for.
title-anilist-none = AniList kennt keinen Titel namens { $name }.
title-mu-none = MangaUpdates kennt keinen Titel namens { $name }.
title-which = Welcher davon ist es?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
    [one] { $count } Kapitel
   *[other] { $count } Kapitel
}
# After a title found: other names it has.
title-candidate-also = auch { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $kind } ab { $year }
title-this-one = Dieser
title-another-name = Anderer Name zum Suchen
title-another-name-mu = Anderer Name zum Suchen auf MangaUpdates
title-look-for-name = Nach diesem Namen suchen
title-not-on-anilist = Nicht auf AniList
title-not-on-mu = Nicht auf MangaUpdates
title-open-on-anilist = Auf AniList öffnen
title-open-on-mu = Auf MangaUpdates öffnen
title-not-this = Nicht dieser Titel?
title-marked-not-on-anilist = Als nicht auf AniList markiert.
title-marked-not-on-mu = Als nicht auf MangaUpdates markiert.
title-look-again = Erneut suchen
title-anilist-down = AniList hat nicht geantwortet. Der Rest von Mangarove funktioniert wie gewohnt; versuch es später noch einmal.
title-mu-down = MangaUpdates hat nicht geantwortet. Der Rest von Mangarove funktioniert wie gewohnt; versuch es später noch einmal.
title-try-again = Erneut versuchen

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = { $score } Durchschnittswertung
title-readers = { $count } Leser
title-reviews = Rezensionen
title-review = { $score }/100 von { $user }
title-review-helpful = { $score }/100 von { $user }, { $helpful } von { $rated } fanden es hilfreich
title-forum = Forum
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
    [one] { $replies } Antwort, zuletzt { $when }
   *[other] { $replies } Antworten, zuletzt { $when }
}
title-ago-today = heute
title-ago-yesterday = gestern
title-ago-days = { $count ->
    [one] vor { $count } Tag
   *[other] vor { $count } Tagen
}
title-ago-months = { $count ->
    [one] vor { $count } Monat
   *[other] vor { $count } Monaten
}
title-no-discussion = Noch keine Rezensionen oder Threads.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = Neuestes erschienenes Kapitel: { $number }.
title-mu-newest-complete = Neuestes erschienenes Kapitel: { $number }, abgeschlossen.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, bei { $newest }.
title-mu-behind-by = Deine Quelle ist { $count } zurück
title-mu-has-it = Deine Quelle hat es.
title-mu-no-number = MangaUpdates kennt noch keine Kapitelnummer.
# $groups is the list of groups.
title-mu-translated-by = Übersetzt von { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (nicht mehr)
title-mu-releases = Neueste Veröffentlichungen
title-mu-release = Kapitel { $chapter }
title-mu-release-by = Kapitel { $chapter } von { $groups }

## A chapter with no web page

title-not-on-web = Nicht im Web
title-no-web-page = Keine Webseite für dieses Kapitel
title-no-web-address = Seine Quelle gibt keine Adresse im Web an.
title-back-to-chapter = Zurück zum Kapitel

## The chapter list

title-chapter-count = { $count ->
    [one] { $count } Kapitel
   *[other] { $count } Kapitel
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count } angezeigt
title-newest-first = Neueste zuerst
title-oldest-first = Älteste zuerst
title-groups = Gruppen
title-groups-hint = Gruppen auswählen und ordnen, die diesen Titel übersetzen
title-next-5 = Nächste 5
title-next-5-hint = Die nächsten 5 ungelesenen Kapitel herunterladen
title-all-unread = Alle ungelesenen
title-all-unread-hint = Alle ungelesenen Kapitel herunterladen
title-no-chapters = Die Quelle hat keine Kapitel geliefert. Frag mit Aktualisieren erneut.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
    [one] { $count } Kapitel von ausgeblendeten Gruppen nicht aufgeführt.
   *[other] { $count } Kapitel von ausgeblendeten Gruppen nicht aufgeführt.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
    [one] { $count } Kopie einer anderen Gruppe nicht aufgeführt.
   *[other] { $count } Kopien anderer Gruppen nicht aufgeführt.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
    [one] { $count } Notiz zwischen Kapiteln weggelassen.
   *[other] { $count } Notizen zwischen Kapiteln weggelassen.
}
title-show-notes = Anzeigen
title-keep-notes = Hier immer aufführen
title-notes-kept = Notizen zwischen Kapiteln werden für diesen Titel immer aufgeführt.
title-leave-notes-out = Wie eingestellt weglassen
title-all-read = Du hast alle Kapitel gelesen.
title-none-match = Keine Kapitel passen zu diesen Filtern.
# Where a chapter is missing.
title-look-elsewhere = In anderen Quellen suchen

## Order and filters of the chapter list

title-order = Reihenfolge
title-order-by = Sortieren nach
title-by-source = Nach Reihenfolge der Quelle
title-by-number = Nach Nummer
title-by-date = Nach Upload-Datum
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = Ungelesen
title-filter-bookmarked = Mit Lesezeichen
title-filter-downloaded = Heruntergeladen
title-filter-device = Auf diesem Gerät
title-select = Auswählen
title-select-hint = Mehrere Kapitel auswählen, um sie auf einmal zu ändern
title-where-stopped = Wo ich aufgehört habe
title-where-stopped-hint = Zum nächsten zu lesenden Kapitel scrollen
# Short for chapter, in the field for a chapter number.
title-chapter-short = Kap.
title-go-to-number = Zu Kapitelnummer springen
title-go-to = Zu Kapitel springen

## A chapter in the list

title-stopped-at-page = Bei Seite { $page } aufgehört
title-bookmarked = Mit Lesezeichen
title-on-device = Auf diesem Gerät
title-on-server = Auf dem Server
# A button that marks the chapter read or unread.
title-read-chapter = Gelesen: { $chapter }
title-read-or-unread = Gelesen oder ungelesen
title-more-for = Mehr für { $chapter }

## Choosing several chapters

title-selected = Ausgewählte Kapitel
title-all-shown = Alle gezeigten
title-all-shown-hint = Alle angezeigten Kapitel auswählen
title-read = Gelesen
title-mark-read = Als gelesen markieren
title-unread = Ungelesen
title-mark-unread = Als ungelesen markieren
title-bookmark = Lesezeichen
title-unbookmark = Ohne Lesezeichen
title-remove-bookmarks = Lesezeichen entfernen
title-download = Download
title-download-to-server = Auf den Server herunterladen
title-keep-here = Behalten
title-keep-on-device = Auf diesem Gerät behalten
title-delete = Löschen
title-delete-from-server = Vom Server löschen

## The groups of a title

title-groups-about = Wenn ein Kapitel von mehreren Gruppen kommt, geht es mit der zuletzt gelesenen Gruppe weiter. Hat sie keine Version, wird die erste Gruppe in dieser Liste gewählt. Ausgeblendete Gruppen fehlen in der Liste, beim Lesen und in den Zahlen.
# Chapters with no group named by the source.
title-no-group = Keine Gruppe genannt
title-group-up = { $group } nach oben schieben
title-group-down = { $group } nach unten schieben
title-reset = Zurücksetzen

## The menu of a chapter

title-chapter = Kapitel
title-remove-bookmark = Lesezeichen entfernen
title-keep-next-5 = Dieses und die nächsten 4 auf diesem Gerät behalten
title-drop-from-device = Von diesem Gerät entfernen
title-read-before = Alle früheren Kapitel als gelesen markieren

## In scripts

js-title-show-notes = Anzeigen
js-title-hide-notes = Ausblenden
js-title-failed = Das hat nicht geklappt. Bitte versuch es noch einmal.
js-title-added = Zur Bibliothek hinzugefügt.
js-title-removed = Aus der Bibliothek entfernt.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }: als gelesen markiert
js-title-done-unread = { $name }: als ungelesen markiert
js-title-done-bookmark = { $name }: Lesezeichen gesetzt
js-title-done-unbookmark = { $name }: Lesezeichen entfernt
js-title-done-delete = { $name }: vom Server gelöscht
js-title-done-download = { $name }: zum Download eingereiht
js-title-marked-read = { $n ->
    [one] { $n } Kapitel als gelesen markiert
   *[other] { $n } Kapitel als gelesen markiert
}
js-title-no-such-chapter = Dieses Kapitel gibt es hier nicht.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
    [one] { $n } Kapitel
   *[other] { $n } Kapitel
}
js-title-delete-question = { $n ->
    [one] { $n } Kapitel vom Server löschen?
   *[other] { $n } Kapitel vom Server löschen?
}
js-title-delete = Löschen
js-title-download-question = { $n ->
    [one] { $n } Kapitel auf den Server herunterladen?
   *[other] { $n } Kapitel auf den Server herunterladen?
}
js-title-download = Download
js-title-edit-note = Bearbeiten
js-title-add-note = Notiz hinzufügen
js-title-note-saved = Notiz gespeichert
js-title-note-removed = Notiz entfernt
js-title-link-copied = Link kopiert
js-title-copy-link = Link kopieren:
js-title-done = Fertig
js-title-new-cover = Das Cover ist neu
js-title-discussion-failed = Die Diskussion wurde nicht geladen.
js-title-mu-failed = Die Daten von MangaUpdates wurden nicht geladen.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = Als gelesen markieren
js-title-unlink-question = Diesen Titel von { $name } trennen? Der Fortschritt wird dann nicht mehr dorthin gesendet.
js-title-unlink = Trennen
js-title-remove-there-question = Auch aus deiner Liste auf { $name } entfernen?
js-title-remove-there = Dort auch entfernen
js-title-keep-there = Dort behalten

## Favourites

title-favourite = Favorit
title-favourite-hint = Diesen Titel als Favorit markieren oder die Markierung entfernen. Er bleibt in seinen Kategorien.
