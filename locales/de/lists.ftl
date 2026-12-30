# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = Neuigkeiten
lists-updates-none-unread = Hier gibt es keine ungelesenen Kapitel.
lists-updates-none = Noch keine neuen Kapitel. Such mit Jetzt prüfen nach welchen.
lists-show-older = Ältere zeigen
lists-unread-only = Nur ungelesene
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (gelesen)
# After the chapters shown of a title: how many more there are.
lists-more = { $count } weitere
lists-titles = { $count ->
    [one] { $count } Titel
   *[other] { $count } Titel
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first } bis { $last }
lists-all-chapters = { $count ->
    [one] { $count } Kapitel
   *[other] Alle { $count } Kapitel
}
lists-read = Lesen
lists-read-again = Erneut lesen
# Headings of the days in Updates and History.
lists-today = Heute
lists-yesterday = Gestern

## Checking for new chapters, at the top of Updates

lists-checking = Prüfe { $finished } von { $total }
lists-stuck = Seit { $time } kein Fortschritt: wartet auf { $title } ({ $source }).
lists-stuck-unknown = Seit { $time } kein Fortschritt.
lists-stuck-hint = Eine Quelle, die nie antwortet, hält ihre anderen Titel auf, und Suwayomi gibt nicht auf. Halte die Prüfung an; passiert es wieder, starte Suwayomi neu.
# $date is like "1 Dec, 14:05".
lists-last-checked = Zuletzt geprüft { $date }
lists-not-checked = Noch nicht geprüft
lists-check-now = Jetzt prüfen
lists-check-stop = Stopp
lists-failed = { $count ->
    [one] { $count } Titel konnte nicht geprüft werden
   *[other] { $count } Titel konnten nicht geprüft werden
}
lists-failed-move-all = Alle umziehen
lists-failed-move = Umziehen

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = Was geprüft wird und wie oft
# Next to the heading above, after a dot.
lists-checked-never = nie automatisch
lists-checked-every = alle { $hours } Stunden
# $date is like "1 Dec, 14:05".
lists-checked-every-next = alle { $hours } Stunden, nächste etwa { $date }
lists-checked-in-suwayomi = Das sind Suwayomis Einstellungen, sie gelten also auch dort.
lists-check-by-itself = Automatisch prüfen
# Choices for how often Suwayomi checks.
lists-check-never = Nie
lists-check-daily = Täglich
lists-check-weekly = Wöchentlich
lists-check-every = Alle { $hours } Stunden
lists-leave-out = Titel auslassen, die
lists-leave-out-completed = abgeschlossen sind
lists-leave-out-not-started = nicht angefangen sind
lists-leave-out-unread = noch ungelesene Kapitel haben
lists-categories = Kategorien
# A button next to each category.
lists-check-category = Prüfen
lists-check-only = Nur { $category } jetzt prüfen
lists-skipped = Bei der letzten Prüfung ausgelassen
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = in { $category }, die nie geprüft wird
lists-skipped-completed = abgeschlossen
lists-skipped-not-started = nicht angefangen
lists-skipped-unread = hat ungelesene Kapitel
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = Nicht in der Bibliothek
lists-skipped-by-suwayomi = Von Suwayomi ausgelassen

## History and Bookmarks

lists-history = Verlauf
lists-history-none = Kapitel, die du liest, erscheinen hier.
lists-continue = { $title } weiterlesen
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, Seite { $page }
lists-bookmarks = Lesezeichen
lists-bookmarks-none = Setz ein Lesezeichen für ein Kapitel über sein Menü oder in der Leseansicht, um es hier zu finden.

## Scripts on these pages

js-lists-failed = Das hat nicht geklappt. Bitte versuch es noch einmal.

## Statistics

stats-title = Statistik
# Under the big numbers at the top; $count is that number.
stats-this-week = Kapitel diese Woche
stats-this-month = diesen Monat
stats-last-week = { $count } letzte Woche
stats-last-month = { $count } letzten Monat
stats-total = insgesamt gelesen
stats-finished = { $count ->
    [one] Titel beendet
   *[other] Titel beendet
}
stats-streak = Du hast { $count } Tage am Stück etwas gelesen.
stats-chart-days = Gelesene Kapitel pro Tag, die letzten { $days } Tage
stats-chart-weeks = Gelesene Kapitel pro Woche, die letzten { $weeks } Wochen
stats-chart-months = Gelesene Kapitel pro Monat, die letzten { $months } Monate
stats-group-by = Gruppieren nach
stats-by-day = Tag
stats-by-week = Woche
stats-by-month = Monat
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }: { $count ->
    [one] { $count } Kapitel
   *[other] { $count } Kapitel
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = Woche ab { $date }: { $count ->
    [one] { $count } Kapitel
   *[other] { $count } Kapitel
}
# $from and $to are like "14:00".
stats-bar-hour = { $from } bis { $to }: { $count ->
    [one] { $count } Kapitel
   *[other] { $count } Kapitel
}
stats-today = Heute
stats-nothing-in-time = In diesem Zeitraum noch nichts gelesen.
stats-as-table = Als Tabelle zeigen
# Column headings of the tables under the charts.
stats-column-chapters = Kapitel
stats-column-hour = Stunde
stats-by-hour = Nach Tageszeit
stats-by-weekday = Nach Wochentag
stats-top-titles = Am meisten gelesen
stats-top-sources = Meistgelesene Quellen
stats-top-tags = Meistgelesene Tags
stats-nothing-yet = Noch nichts gelesen.
stats-only-last-reading = Suwayomi speichert nur das letzte Mal, als ein Kapitel gelesen wurde. Ein erneut gelesenes Kapitel zählt an diesem späteren Tag, frühere Lesungen zählen nicht.
stats-marked-together = Kapitel, die auf einmal als gelesen markiert wurden, zählen in den Summen und Listen, aber nicht in den Diagrammen, weil niemand weiß, wann sie gelesen wurden.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = Kalender
calendar-which-titles = Welche Titel
calendar-whole-library = Ganze Bibliothek
calendar-estimated = Quellen veröffentlichen keine Termine, daher werden kommende Kapitel aus früheren geschätzt.
# $time is like "14:05".
calendar-worked-out = Berechnet um { $time }.
calendar-legend = So liest du die Cover
calendar-legend-sure = hält seinen Tag ein
calendar-legend-rough = ungefähr dann
calendar-legend-out = erschienen
calendar-this-week = Diese Woche
calendar-earlier-this-week = Früher in dieser Woche
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = Wochen
calendar-previous-week = Vorige Woche
calendar-next-week = Nächste Woche
calendar-week-range = { $from } bis { $to }
calendar-week-empty = In dieser Woche ist nichts erschienen oder erwartet.
# Over today's column, in place of the weekday.
calendar-today-heading = Heute
calendar-nothing-due = Nichts fällig
calendar-nothing = Noch kein Titel erscheint regelmäßig genug für eine Schätzung. Titel brauchen erst ein paar Veröffentlichungen.
calendar-late = Früher erwartet
calendar-days-late = { $count ->
    [one] { $count } Tag zu spät
   *[other] { $count } Tage zu spät
}
# What is expected of a title.
calendar-chapter = Kapitel { $number }
calendar-next-chapter = Nächstes Kapitel
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
    [one] { $count } Kapitel
   *[other] { $count } Kapitel
}
# A chapter that came out, for screen readers.
calendar-out = erschienen

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = ungefähr dann
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = jeden { $weekday }
calendar-every-weeks = alle { $count } Wochen
calendar-every-days = alle { $count } Tage
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }, alle { $count } Tage
calendar-around-day = ungefähr { $day }
calendar-today = heute
calendar-tomorrow = morgen
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = Nächstes Kapitel: { $when }
calendar-next-late = Nächstes Kapitel: früher erwartet, { $day }

## On this device

offline-title = Auf diesem Gerät
# After the reason there is no connection, such as "This device has no network."
offline-still-works = Du kannst lesen, was hier gespeichert ist; dein Fortschritt wird später gesendet.
offline-try-again = Erneut versuchen
offline-lost-title = Nicht verbunden
offline-lost-waiting = Die Seite öffnet sich von selbst, sobald der Server antwortet. Schon geöffnete Seiten sind im Menü weiter erreichbar, so wie sie zuletzt waren.
offline-empty = Hier ist noch nichts. Öffne das Menü eines Kapitels und wähle Auf diesem Gerät behalten.
offline-remove-read = Gelesene Kapitel entfernen
offline-remove = Von diesem Gerät entfernen
offline-space = Speicher auf diesem Gerät
offline-limit = Höchstens behalten
offline-no-limit = Kein Limit
offline-when-full = Wenn das erreicht ist
offline-full-stop = Anhalten und Bescheid geben
offline-full-oldest = Die ältesten gelesenen entfernen
offline-drop-read = Ein Kapitel von diesem Gerät entfernen, sobald es gelesen ist

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove ist umgezogen
offline-moved-heading = Mangarove hat eine neue Adresse
offline-moved-text = Du wirst jetzt dorthin gebracht. Auf diesem Gerät behaltene Kapitel bleiben bei der alten Adresse; behalte sie dort erneut.
offline-moved-go = Jetzt hin

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = Auf diesem Gerät ist kein Platz mehr, um das zu speichern. Entferne einige der hier behaltenen Kapitel.
js-lists-device-full = Auf diesem Gerät ist kein Platz mehr.
# While a chapter is saved: $done of $total pages.
js-lists-saving = Speichere { $name }: { $done } von { $total }
js-lists-cannot-keep = Dieser Browser kann keine Kapitel behalten.
js-lists-limit-reached = Das Limit für dieses Gerät ist erreicht. Ändere es unter Auf diesem Gerät.
js-lists-limit-reached-some = Das Limit für dieses Gerät ist erreicht: { $kept } von { $count } Kapiteln wurden gespeichert. Ändere es unter Auf diesem Gerät.
js-lists-saved = { $n ->
    [one] Auf diesem Gerät gespeichert
   *[other] { $n } Kapitel auf diesem Gerät gespeichert
}
js-lists-saving-stopped = Speichern abgebrochen. { $kept } von { $count } Kapiteln wurden gespeichert.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
    [one] { $count } Kapitel, { $size }
   *[other] { $count } Kapitel, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = { $kept } belegt.
js-lists-space-limit = { $kept } von höchstens { $limit } belegt.
js-lists-space-left = { $kept } belegt, { $left } frei für diese Seite.
js-lists-space-limit-left = { $kept } von höchstens { $limit } belegt, { $left } frei für diese Seite.
# Why the page asked for could not be loaded.
js-lists-offline-network = Dieses Gerät hat kein Netzwerk.
js-lists-offline-unreachable = Der Server ist nicht erreichbar. Unterwegs ist vielleicht das VPN aus.
js-lists-offline-down = Der Server antwortet, aber Mangarove läuft nicht.
js-lists-offline-slow = Der Server braucht zu lange.
js-lists-copy = So sah die Seite zuletzt aus: { $when }.
js-lists-try-again = Erneut versuchen
js-lists-lost-kept = Hier Gespeichertes lesen ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = Kein Netzwerk. Auf diesem Gerät behaltene Kapitel lassen sich weiter öffnen.
js-lists-connection-unreachable = Server nicht erreichbar. Auf diesem Gerät behaltene Kapitel lassen sich weiter öffnen.
js-lists-connection-suwayomi = Suwayomi antwortet nicht. Bereits geöffnete Seiten funktionieren weiter.
js-lists-connection-signin = Deine Anmeldung ist abgelaufen.
js-lists-sign-in = Anmelden
js-lists-connection-ok = Mangarove und Suwayomi antworten.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = Verbindung, geprüft um { $time }: { $state }

## Categories, a section of Settings

categories-title = Kategorien
categories-kept-in-suwayomi = In Suwayomi gespeichert, für jedes Gerät.
categories-new = Neue Kategorie
categories-add = Hinzufügen
categories-none = Füge eine Kategorie hinzu, um deine Bibliothek zu ordnen.
categories-choose-icon = Symbol wählen
categories-is-private = Privat: Ihre Titel bleiben ausgeblendet, bis sie angezeigt werden
categories-make-private = Privat machen
categories-order = Reihenfolge von { $category }
categories-order-hint = Ziehen oder die Pfeiltasten nach oben und unten nutzen
categories-more = Mehr zu { $category }
categories-not-private = Nicht mehr privat
categories-use-finished = Für fertig gelesene Titel verwenden
categories-not-finished = Nicht mehr für fertig gelesene Titel
categories-is-finished = Für fertig gelesene Titel
categories-rename = Umbenennen
categories-delete = Löschen
# The dialog for choosing the icon of a category.
categories-icon = Symbol
categories-icon-where = Wird neben der Kategorie im Menü angezeigt.
categories-no-icon = Kein Symbol
js-lists-category-new-name = Neuer Name für { $name }
js-lists-category-rename = Umbenennen
js-lists-category-delete-sure = „{ $name }“ löschen? Ihre Titel bleiben in deiner Bibliothek.
js-lists-category-delete = Löschen
js-lists-category-icon-for = Symbol für { $name }

## Private categories, a section of Settings

privacy-title = Private Kategorien
privacy-about = Titel in einer privaten Kategorie bleiben aus der Bibliothek, den Neuigkeiten, dem Verlauf, den Lesezeichen, den Downloads, Feeds und Nachrichten heraus, bis du im Menü Privates zeigen wählst. Markiere eine Kategorie als privat mit dem Schloss daneben unter Kategorien.
privacy-no-protection = Das hält Dinge auf einem geteilten Bildschirm aus dem Blick. Es ist kein Schutz: Einmal angezeigt, werden die Titel wie gewohnt gesendet, und Suwayomi selbst zeigt alles.
privacy-change-pin = PIN ändern
privacy-ask-pin = Vor dem Anzeigen nach einer PIN fragen
privacy-new-pin = Neue PIN
privacy-pin = PIN
privacy-save = Speichern
privacy-no-pin = Keine PIN
privacy-show-first = Zeig zuerst private Kategorien an, um das zu ändern.
js-lists-category-moved = { $name } ist jetzt Nummer { $place }
