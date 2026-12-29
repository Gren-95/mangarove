# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = Entdecken
# The label of the search buttons, for screen readers.
browse-search = Suchen
browse-back = Zurück
# The button that opens the page of installed sources.
browse-manage = Quellen verwalten
browse-manage-hint = Quellen hinzufügen, ein- und ausschalten, einstellen oder entfernen
browse-search-all = Alle Quellen durchsuchen
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = Neueste Titel
browse-latest-hint = Was deine Quellen zuletzt hinzugefügt oder aktualisiert haben
browse-latest-none = Keine deiner Quellen listet ihre neuesten Titel, oder keine antwortet gerade.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = Nur-Erwachsene ausblenden
browse-hide-mature-hint = Quellen nur für Erwachsene weglassen
browse-hide-source = { $source } bei Neueste Titel weglassen
browse-saved = Gespeicherte Suchen
browse-no-sources = Noch keine Quellen
browse-no-sources-text = Quellen sind die Websites, von denen Titel kommen. Jede steckt in einer Erweiterung, und Erweiterungen kommen aus einem Repository.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
    [one] { $count } Quelle antwortet nicht
   *[other] { $count } Quellen antworten nicht
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = Jede wird ab und zu gefragt, ob sie noch antwortet.
browse-only-answering = Nur antwortende
browse-checking = Prüfe…
browse-check-now = Jetzt prüfen
# While a search through every source runs; the page counts up as they answer.
browse-searching = Durchsuche { $count } Quellen

## Source updates, at the top of Browse

browse-up-to-date = Die Quellen sind aktuell.
browse-updates = { $count ->
    [one] { $count } Quellen-Update
   *[other] { $count } Quellen-Updates
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = Gesucht { $when }.
browse-not-looked = Seit dem Start von Mangarove nicht nach Updates gesucht.
browse-look-hint = Die Erweiterungs-Stores nach neuen Versionen fragen
browse-look-now = Jetzt suchen
browse-update-all = Alle updaten
# The state of one source update.
browse-update-waiting = Wartet
browse-update-running = Wird aktualisiert…
browse-update-failed = Fehlgeschlagen
browse-try-again = Erneut versuchen
browse-update-available = Update verfügbar
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi war mit dieser Quelle beschäftigt; versuch es später noch einmal
browse-obsolete = { $count ->
    [one] { $count } Erweiterung bekommt keine Updates mehr
   *[other] { $count } Erweiterungen bekommen keine Updates mehr
}
browse-obsolete-text = Wenn sich ihre Websites ändern, gehen sie endgültig kaputt. Zieh ihre Titel zu einer anderen Quelle um.
browse-move-all = Alle umziehen
browse-move = Umziehen
browse-obsolete-unused = Keine Titel in deiner Bibliothek nutzen sie.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = Treffer
browse-exact = Genaue Treffer
browse-all-results = Alle Ergebnisse
browse-in-library = In deiner Bibliothek
browse-show = Anzeigen
browse-show-all = Alle
browse-show-owned = In der Bibliothek
browse-show-not-owned = Nicht in der Bibliothek
browse-elsewhere = In deiner Bibliothek aus einer anderen Quelle
browse-hide = Beim Entdecken ausblenden
browse-hide-title = { $title } beim Entdecken ausblenden
browse-hide-dupes = Doppelte ausblenden
browse-hide-dupes-hint = Titel ausblenden, die du aus einer anderen Quelle hast
browse-show-hidden = Ausgeblendete zeigen
# Under a title found under another of its names.
browse-other-name = Anderer Name, laut AniList
browse-saved-remove = Gespeicherte Suche { $name } entfernen
browse-remove = Entfernen

## One source

browse-check = Prüfen
browse-check-hint = Diese Quelle jetzt fragen, ob sie antwortet
browse-move-source = Alle Titel umziehen
browse-move-source-hint = Alle Titel deiner Bibliothek von dieser Quelle zu anderen umziehen
# For screen readers: the tabs Popular and Latest.
browse-lists = Listen
browse-popular = Beliebt
browse-latest = Neueste
browse-search-source = { $source } durchsuchen
browse-filters = Filter
browse-filters-count = Filter ({ $count })
browse-save-search = Suche speichern
browse-save-search-hint = Diese Suche und ihre Filter unter einem Namen behalten, für jedes Gerät
# $filters are the names of the filters, as the source calls them.
browse-lost = Diese Quelle hat einige Filter der gespeicherten Suche nicht mehr, daher wurden sie weggelassen: { $filters }.
browse-asking = Frage { $source } nach Titeln
browse-no-exact-page = Kein genauer Treffer auf dieser Seite. { $count } ungenauere Ergebnisse stehen unter Alle Ergebnisse.
browse-nothing = Nichts gefunden. Versuch weniger Wörter.
browse-nothing-here = Diese Quelle hat hier nichts zu zeigen.
# For screen readers: the links to other pages of results.
browse-pages = Seiten
browse-previous = Zurück
browse-more = Weitere Titel
browse-next = Weiter
browse-loading = Lädt
browse-clear = Leeren
browse-show-results = Ergebnisse zeigen

## Sources: installed extensions, adding them, and repositories

sources-title = Quellen
sources-tab-installed = Installiert
sources-add = Quellen hinzufügen
sources-repos = Repositorys
sources-browse = Entdecken
sources-settings = Einstellungen
sources-remove = Entfernen
sources-cancel = Abbrechen
sources-no-extensions = Noch keine Erweiterungen installiert. Quellen stecken in Erweiterungen.
sources-installed-text = Jede Erweiterung enthält eine oder mehrere Quellen. Eine ausgeschaltete Quelle bleibt installiert, verschwindet aber aus Entdecken.
sources-titles = { $count ->
    [0] Keine Titel in deiner Bibliothek
    [one] { $count } Titel in deiner Bibliothek
   *[other] { $count } Titel in deiner Bibliothek
}
# $repo is the name or address of a repository.
sources-from = Von { $repo }
sources-obsolete = Bekommt keine Updates mehr
# Opens the list of sources of one extension.
sources-own = { $count ->
    [one] Ihre Quelle
   *[other] { $count } Quellen
}
sources-switch-on = { $source } einschalten
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] Keine Titel
    [one] { $count } Titel
   *[other] { $count } Titel
}
sources-remove-warning = { $titles } in deiner Bibliothek nutzen { $extension }. Ohne sie bekommen sie keine neuen Kapitel, und nicht heruntergeladene Kapitel öffnen sich nicht. Zieh sie vorher zu einer anderen Quelle um.
sources-move-first = Erst umziehen
sources-remove-anyway = Trotzdem entfernen
sources-in-use = { $count ->
    [one] { $count } Titel in deiner Bibliothek nutzt sie. Zieh ihn erst um oder entferne sie trotzdem.
   *[other] { $count } Titel in deiner Bibliothek nutzen sie. Zieh sie erst um oder entferne sie trotzdem.
}
sources-remove-failed = Sie wurde nicht entfernt. Suwayomi meldete: { $cause }
sources-failed = Das hat nicht geklappt. Suwayomi meldete: { $cause }

## Adding sources

sources-need-repo = Zuerst wird ein Repository gebraucht
sources-need-repo-text = Quellen stecken in Erweiterungen, und Erweiterungen kommen aus Repositorys: Listen, die andere Leute pflegen. Füge eins hinzu, dann erscheint hier, was es anbietet.
sources-add-repo = Repository hinzufügen
sources-search = Erweiterungen durchsuchen
sources-language = Sprache
sources-languages-in-use = Deine Sprachen
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = Deine Sprachen ({ $languages })
sources-all-languages = Alle Sprachen
sources-found = { $count ->
    [one] { $count } Erweiterung
   *[other] { $count } Erweiterungen
}
sources-found-left-out = { $count ->
    [one] { $count } Erweiterung
   *[other] { $count } Erweiterungen
}. { $left } mit Inhaltswarnung ausgelassen.
sources-hide-warned = Inhaltswarnungen ausblenden
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = Die Repositorys haben gerade nicht geantwortet, daher ist diese Liste vielleicht alt. { $cause }
sources-look-timeout = keine Antwort in 30 Sekunden
sources-nothing-offered = Die Repositorys bieten noch nichts an. Schau später noch einmal oder prüfe ihre Adressen unter Repositorys.
sources-nothing-fits = Nichts passt. Versuch weniger Wörter oder Alle Sprachen.
sources-page = Seite { $page } von { $pages }
sources-warning = Inhaltswarnung
sources-warning-adults = Ihre Titel sind nur für Erwachsene
sources-warning-some-adults = Einige ihrer Titel sind nur für Erwachsene
# That an extension is installed.
sources-installed = Installiert
sources-install = Installieren
sources-install-failed = Die Installation hat nicht geklappt. Suwayomi meldete: { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi hat sie nicht installiert. Vielleicht hat ihr Repository sie nicht mehr: Such nach neuen Versionen und versuch es erneut.
sources-install-unread = Sie wurde installiert, aber ihre Quellen konnten nicht gelesen werden: { $cause }
sources-languages-question = Installiert. Sie hat Quellen in { $count } Sprachen. Welche möchtest du?
sources-languages-others = Die anderen bleiben installiert, aber ausgeschaltet. Du kannst das später unter Installiert ändern.
sources-switch-on-chosen = Einschalten
sources-browse-popular = Beliebte ansehen
sources-open = Öffnen
sources-choose-language = Wähle mindestens eine Sprache.

## The settings of one source

sources-settings-text = Einstellungen dieser Quelle, in Suwayomi gespeichert. Jede Änderung wird sofort gespeichert.
sources-no-settings = Diese Quelle hat keine Einstellungen.
sources-not-saved = Nicht gespeichert. Suwayomi meldete: { $cause }

## Repositories

sources-repo-warning = Quellen stecken in Erweiterungen, und Erweiterungen kommen aus Repositorys. Eine Erweiterung ist Code von anderen Leuten und läuft auf dem Server, wo Suwayomi ist. Füge nur ein Repository hinzu, dem du vertraust.
sources-repo-no-suggestions = Mangarove schlägt keine vor. Die Adresse eines Repositorys endet meist auf index.min.json.
sources-repo-before = Bevor du eins hinzufügst
sources-repo-used = { $count ->
    [0] Keine deiner Erweiterungen kommt daher
    [one] { $count } deiner Erweiterungen kommt daher
   *[other] { $count } deiner Erweiterungen kommen daher
}
sources-repo-remove-hint = Dieses Repository entfernen
sources-repo-what = Was ist ein Repository?
sources-repo-add-label = Ein Repository über seine Adresse hinzufügen
sources-repo-add = Hinzufügen
sources-repo-understood = Mir ist klar, dass Erweiterungen Code von anderen Leuten sind, der auf dem Server läuft.
sources-repo-not-address = Das ist keine Webadresse. Eine Repository-Adresse beginnt mit https://
sources-repo-added-already = Dieses Repository ist schon hinzugefügt.
sources-repo-unreadable = Suwayomi konnte unter dieser Adresse kein Repository lesen. Es meldete: { $cause }

## Names of the languages of extensions

sources-lang-many = Viele Sprachen
sources-lang-en = Englisch
sources-lang-es = Spanisch
sources-lang-es-419 = Spanisch (Lateinamerika)
sources-lang-fr = Französisch
sources-lang-de = Deutsch
sources-lang-it = Italienisch
sources-lang-pt = Portugiesisch
sources-lang-pt-br = Portugiesisch (Brasilien)
sources-lang-ru = Russisch
sources-lang-uk = Ukrainisch
sources-lang-pl = Polnisch
sources-lang-tr = Türkisch
sources-lang-ar = Arabisch
sources-lang-ja = Japanisch
sources-lang-ko = Koreanisch
sources-lang-zh = Chinesisch
sources-lang-zh-hans = Chinesisch (vereinfacht)
sources-lang-zh-hant = Chinesisch (traditionell)
sources-lang-id = Indonesisch
sources-lang-vi = Vietnamesisch
sources-lang-th = Thailändisch

## Moving one title to another source

moving-title = Zu einer anderen Quelle umziehen
# $title is the title being moved.
moving-heading = { $title } umziehen
moving-text = Wähle denselben Titel in einer anderen Quelle. Gelesene Kapitel, Lesezeichen und Kategorien kommen mit.
moving-look-for = Gesuchter Titel
# $names are other names of the title, from AniList.
moving-other-names = Findet dieser Name nichts, wird auch nach { $names } gesucht.
moving-to-itself = Ein Titel kann nicht zu sich selbst umziehen
moving-no-chapters-short = Die neue Quelle hat keine Kapitel
moving-confirm = Diesen Titel umziehen?
# Above the old and the new title.
moving-from = Von
moving-to = Nach
moving-not-installed = Quelle nicht installiert
moving-chapters = { $count } Kapitel
moving-plan-read = Als gelesen zu markierende Kapitel: { $count }. In der alten Quelle gelesen: { $read }.
moving-plan-started = Angefangene Kapitel, die ihre Seite behalten: { $count }.
moving-plan-bookmarks = Lesezeichen, die mitkommen: { $count }.
moving-plan-leaves = Der alte Titel verlässt deine Bibliothek. Bereits davon heruntergeladene Kapitel bleiben auf dem Server.
moving-no-chapters = Die neue Quelle hat keine Kapitel für diesen Titel, daher kann er nicht dorthin umziehen.
moving-use-in-list = Diesen in der Umzugsliste verwenden
moving-move = Titel umziehen

## Moving many titles at once

moving-many-title = Titel umziehen
moving-many-heading = { $count ->
    [one] { $count } Titel zu anderen Quellen umziehen
   *[other] { $count } Titel zu anderen Quellen umziehen
}
moving-many-none = Keine Titel zum Umziehen.
# $titles are the first five titles.
moving-titles-and-more = { $titles } und { $count } weitere
moving-sources-order = In diesen Quellen suchen, in dieser Reihenfolge
moving-sources-order-text = Jeder Titel wird zuerst in der ersten Quelle gesucht; ist er dort nicht, in der nächsten. Nichts zieht um, bevor du es annimmst.
moving-source-up = { $source } nach oben schieben
moving-source-down = { $source } nach unten schieben
moving-look = Danach suchen
moving-list-title = Titel im Umzug
moving-list-empty = Nichts zieht gerade um. Wähle Titel in der Bibliothek und dann Umziehen.
moving-list-count = { $count ->
    [one] { $count } Titel.
   *[other] { $count } Titel.
}
moving-list-looking = Suche nach { $count } weiteren.
moving-list-summary = { $moved } umgezogen, { $check } zu prüfen, { $missing } nicht gefunden, { $failed } fehlgeschlagen, { $skipped } übersprungen.
moving-accept-sure = { $count } genaue Treffer annehmen, die alle Kapitel behalten
moving-clear = Liste leeren
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, { $chapters } Kapitel, { $read } gelesen
moving-looking = Suche…
moving-did-not-move = Nicht umgezogen: { $why }
moving-skipped = Übersprungen
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, { $chapters } Kapitel
moving-candidate-author = { $source }, { $chapters } Kapitel, { $author }
moving-similar = Ein ähnlicher Name
moving-missing = { $count } Kapitel fehlen
moving-other-matches = { $count ->
    [one] { $count } weiterer Treffer
   *[other] { $count } weitere Treffer
}
moving-moving = Zieht um…
moving-moved = Umgezogen
moving-no-match = Kein Treffer
moving-accept = Annehmen
moving-choose-another = Anderen wählen
moving-by-hand = Selbst suchen
moving-skip = Überspringen
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = Nicht gefunden. { $errors }
moving-not-in-sources = Kein Titel mit diesem Namen in den gewählten Quellen
moving-gone = Der Titel ist aus Suwayomi verschwunden
moving-source-no-answer = { $source }: keine Antwort

## Texts for scripts

js-browse-failed = Das hat nicht geklappt. Bitte versuch es noch einmal.
js-browse-loading = Lade weitere Titel
js-browse-the-end = Keine weiteren Titel
js-browse-hidden = Beim Entdecken ausgeblendet. Beim Umziehen eines Titels erscheint er weiter.
js-browse-source-hidden = Bei Neueste Titel weggelassen. Ausgeblendete anzeigen holt sie zurück.
js-browse-searched = { $done } von { $total } Quellen durchsucht
js-browse-found-in = Gefunden in { $count } von { $total } Quellen
js-browse-no-exact = Kein genauer Treffer
js-browse-nothing = Nichts gefunden. Versuch weniger Wörter.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
    [one] { $count } ungenaueres Ergebnis steht unter Alle Ergebnisse
   *[other] { $count } ungenauere Ergebnisse stehen unter Alle Ergebnisse
}
js-browse-no-answer = { $count } haben nicht geantwortet
js-browse-no-filters = Diese Quelle hat keine Filter.
js-browse-filters-failed = Die Filter wurden nicht geladen. Schließ das hier und versuch es erneut.
js-browse-checking = Prüfe…
js-browse-save-as = Diese Suche speichern als:
js-browse-save = Speichern
js-browse-updating = Wird aktualisiert…
js-browse-installing = Wird installiert…
js-browse-installed = Installiert
js-browse-try-again = Erneut versuchen
js-browse-choose-language = Wähle mindestens eine Sprache.
js-browse-remove-extension = { $name } entfernen?
js-browse-remove = Entfernen
js-browse-saving = Speichere…
js-browse-saved = Gespeichert
js-browse-adding = Füge hinzu…
js-browse-add = Hinzufügen
js-browse-remove-repo = Dieses Repository entfernen?
js-browse-remove-repo-used = { $count ->
    [one] Dieses Repository entfernen? Die Erweiterung daraus bleibt, bekommt aber keine Updates mehr.
   *[other] Dieses Repository entfernen? Die { $count } Erweiterungen daraus bleiben, bekommen aber keine Updates mehr.
}
js-browse-choose-source = Wähle mindestens eine Quelle.
