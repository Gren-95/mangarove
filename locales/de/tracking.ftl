# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = Anmeldung
tracking-signing-in = Anmelden…
tracking-trackers = Tracker
tracking-settings-intro = Hält deine Leselisten auf diesen Seiten beim Lesen aktuell. Verknüpfe einen Titel auf seiner Seite unter Sonstiges mit ihnen.
tracking-no-tracker-list = Suwayomi hat nicht gesagt, welche Tracker es hat. Versuch es später noch einmal.
tracking-none = Dieses Suwayomi hat keine Tracker.
tracking-expired = Die Anmeldung ist abgelaufen. Melde dich erneut an.
tracking-signed-in = Angemeldet
tracking-not-signed-in = Nicht angemeldet
tracking-sign-out = Abmelden
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = Bei { $tracker } anmelden
# The name to sign in with, as a hint in the field.
tracking-name = Name
tracking-name-on = Name bei { $tracker }
tracking-password = Passwort
tracking-password-on = Passwort bei { $tracker }
tracking-sign-in = Anmelden
tracking-kept-by-suwayomi = Namen, Passwörter und Anmeldungen gehen an Suwayomi, das sie speichert. Mangarove speichert sie nicht.
tracking-sign-in-refused = Der Tracker hat die Anmeldung nicht akzeptiert
tracking-password-refused = Der Tracker hat Name oder Passwort nicht akzeptiert

## A title's links, on its page under Other

tracking-heading = Tracking
tracking-not-reached = Das hat den Tracker nicht erreicht. Versuch es später noch einmal.
tracking-no-records = Suwayomi hat nicht gesagt, was getrackt wird. Versuch es später noch einmal.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = Halte deine Leseliste auf AniList und anderen Seiten aktuell: Melde dich dort an, in { $link }.
tracking-sign-in-first-link = Einstellungen, unter Tracker
tracking-find-on = Auf { $tracker } suchen
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, Kapitel { $chapter }
tracking-summary-of = { $status }, Kapitel { $chapter } von { $total }
tracking-summary-score = { $status }, Kapitel { $chapter }, Wertung { $score }
tracking-summary-of-score = { $status }, Kapitel { $chapter } von { $total }, Wertung { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = Die Anmeldung bei { $tracker } ist abgelaufen, daher wartet der Fortschritt. { $link }.
tracking-sign-in-again = Erneut anmelden
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = Nicht bei { $tracker } angemeldet, daher wartet der Fortschritt. { $link }.
tracking-behind = Hier bis Kapitel { $chapter } gelesen, aber { $tracker } hat es noch nicht übernommen.
tracking-send-now = Jetzt senden
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker } ist weiter, bei Kapitel { $chapter }.
tracking-take-over = Hier als gelesen markieren
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [one] Markiert Kapitel { $first } hier als gelesen.
   *[other] Markiert { $count } Kapitel hier als gelesen, die Kapitel { $first } bis { $last }.
}
tracking-change = Ändern
tracking-status = Status
tracking-last-chapter = Zuletzt gelesenes Kapitel
tracking-score = Wertung
# No score given.
tracking-score-none = Keine
# Dates of reading.
tracking-started = Begonnen
tracking-finished = Beendet
tracking-private-on = Privat auf { $tracker }
tracking-save = Speichern
tracking-read-again = Erneut von { $tracker } lesen
tracking-unlink = Trennen

## Finding a title on a tracker

tracking-find = Suchen
tracking-keep-private = Auf { $tracker } privat halten
tracking-no-answer = { $tracker } hat nicht geantwortet. Versuch es später noch einmal.
tracking-nothing-found = Nichts gefunden. Versuch einen anderen Namen.
tracking-pick = Wähle den Eintrag, der dieser Titel ist. Bis dahin wird nichts verknüpft.
tracking-best-match = Beste Übereinstimmung
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
    [one] { $count } Kapitel
   *[other] { $count } Kapitel
}
tracking-see-on = Auf { $tracker } ansehen
tracking-link = Verknüpfen

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = Fortsetzung
anilist-relation-prequel = Vorgeschichte
anilist-relation-parent = Hauptgeschichte
anilist-relation-side-story = Nebengeschichte
anilist-relation-spin-off = Spin-off
anilist-relation-alternative = Andere Version
anilist-relation-character = Gleiche Figuren
anilist-relation-summary = Zusammenfassung
anilist-relation-compilation = Sammlung
anilist-relation-contains = Teil davon
anilist-relation-source = Basiert auf
anilist-relation-adaptation = Adaption
anilist-relation-other = Verwandt
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = abgeschlossen
anilist-status-releasing = erscheint noch
anilist-status-not-yet-released = noch nicht erschienen
anilist-status-cancelled = abgebrochen
anilist-status-hiatus = pausiert
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = Abgeschlossen
anilist-status-releasing-alone = Erscheint noch
anilist-status-not-yet-released-alone = Noch nicht erschienen
anilist-status-cancelled-alone = Abgebrochen
anilist-status-hiatus-alone = Pausiert
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = Roman
anilist-kind-one-shot = One-Shot
anilist-kind-manhwa = Manhwa
anilist-kind-manhua = Manhua
anilist-kind-manga = Manga
