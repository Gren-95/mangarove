# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $day }. { $month }
# 1 Dec
date-day-mon = { $day }. { $mon }
# 1 Dec, 14:05
date-day-mon-time = { $day }. { $mon }, { $time }
# Tue 1 Dec
date-wd-day-mon = { $wd }, { $day }. { $mon }
# 1 December 2026
date-day-month-year = { $day }. { $month } { $year }
# 1 Dec 2026
date-day-mon-year = { $day }. { $mon } { $year }
# December 2026
date-month-year = { $month } { $year }
# Tuesday, 1 December
date-weekday-day-month = { $weekday }, { $day }. { $month }

month-1 = Januar
month-2 = Februar
month-3 = März
month-4 = April
month-5 = Mai
month-6 = Juni
month-7 = Juli
month-8 = August
month-9 = September
month-10 = Oktober
month-11 = November
month-12 = Dezember
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = Januar
month-alone-2 = Februar
month-alone-3 = März
month-alone-4 = April
month-alone-5 = Mai
month-alone-6 = Juni
month-alone-7 = Juli
month-alone-8 = August
month-alone-9 = September
month-alone-10 = Oktober
month-alone-11 = November
month-alone-12 = Dezember
month-short-1 = Jan.
month-short-2 = Feb.
month-short-3 = März
month-short-4 = Apr.
month-short-5 = Mai
month-short-6 = Juni
month-short-7 = Juli
month-short-8 = Aug.
month-short-9 = Sept.
month-short-10 = Okt.
month-short-11 = Nov.
month-short-12 = Dez.

# Monday is 1.
weekday-1 = Montag
weekday-2 = Dienstag
weekday-3 = Mittwoch
weekday-4 = Donnerstag
weekday-5 = Freitag
weekday-6 = Samstag
weekday-7 = Sonntag
weekday-short-1 = Mo.
weekday-short-2 = Di.
weekday-short-3 = Mi.
weekday-short-4 = Do.
weekday-short-5 = Fr.
weekday-short-6 = Sa.
weekday-short-7 = So.

## Words shared by many pages

common-library = Bibliothek
common-settings = Einstellungen
common-to-top = Nach oben
common-about = Über
common-signed-in = Angemeldet als { $user }.
common-sign-out = Abmelden
common-cancel = Abbrechen
common-ok = OK
common-show = Anzeigen
common-close = Schließen
common-try-again = Erneut versuchen
common-go-to-library = Zur Bibliothek
common-titles = { $count ->
    [one] { $count } Titel
   *[other] { $count } Titel
}
common-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
}
common-hours = { $count ->
    [one] { $count } Stunde
   *[other] { $count } Stunden
}
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = { $count } ungelesen

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = Zum Inhalt springen
# Names the menu for screen readers.
common-nav-main = Hauptmenü
common-show-categories = Kategorien anzeigen
common-show-categories-title = Kategorien ein- oder ausblenden
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = { $waiting } wartend, { $failed } fehlgeschlagen
common-downloads-failed = { $count } fehlgeschlagen
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = Mehr

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = Entdecken
place-updates = Neu
place-history = Verlauf
place-bookmarks = Lesezeichen
place-downloads = Downloads
place-device = Auf diesem Gerät
place-device-short = Gerät
place-calendar = Kalender
place-stats = Statistik
place-favourites = Favoriten

## Private categories and blurred covers, switched in the menu

common-hide-private = Privates ausblenden
common-hide-private-title = Private Kategorien wieder ausblenden
common-show-private = Privates zeigen
common-show-private-title = Private Kategorien anzeigen
common-blur-switch = Cover verwischen
common-blur-switch-title = Alle Cover verwischen oder wieder anzeigen
# The dialog that shows private categories: for how long.
common-show-private-for = Für
common-show-private-visit = Diesen Besuch
# A title from a private category, opened while those are out of sight.
common-out-of-sight = Ausgeblendet
common-out-of-sight-text = Das liegt in einer privaten Kategorie. Zeig private Kategorien an, um es zu öffnen.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = Jeder, der diese Adresse erreicht, kann Mangarove benutzen.
common-open-warning = { $first } Setze AUTH_USER und AUTH_PASSWORD_HASH für die eigene Anmeldung, oder stell einen Proxy davor, der danach fragt. Wie das geht, steht in docs/reverse-proxy.md im Repository von Mangarove.
common-open-warning-ok = Verstanden

## Filter menus. $menu is the name of the menu.

common-filters = Filter
common-filters-clear = Filter zurücksetzen
common-filter-any = Alle
common-filter-only = Nur
common-filter-hide = Ausblenden
common-filter-show = Zeigen
common-filter-hidden = { $name }: ausgeblendet
common-filter-remove = Filter entfernen: { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = Standard
common-filter-descending = { $name }, absteigend
common-filter-ascending = { $name }, aufsteigend

## Keys, as About and the reader list them

common-key-right = Pfeil rechts
common-key-left = Pfeil links
common-key-down = Pfeil runter
common-key-up = Pfeil hoch
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } oder { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - und +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = Bibliothek durchsuchen
common-shortcut-next = Nächstes Kapitel
common-shortcut-previous = Vorheriges Kapitel
common-shortcut-scroll = Automatisch scrollen oder anhalten
common-shortcut-speed = Langsamer und schneller beim Scrollen
common-shortcut-leave = Leseansicht verlassen
common-letters-off = Tasten mit einem Buchstaben oder Zeichen sind in den Einstellungen aus. Die Pfeile, Leertaste, Bild auf, Bild ab und Esc funktionieren weiterhin.

## About, in Settings

common-about-text = Ein schneller Web-Reader für deine Suwayomi-Bibliothek.
common-about-keyboard = Tastatur
common-about-website = Website
# What changed in this version.
common-about-new = Was ist neu
common-about-source = Quellcode
common-about-report = Problem melden
common-about-donate = Mangarove unterstützen
common-about-license = Freie Software unter der Lizenz GPL-3.0.
# In place of Suwayomi's version.
common-about-not-answering = Antwortet nicht
common-about-untested = Mangarove wurde mit den Suwayomi-Versionen { $oldest } bis { $newest } getestet, nicht mit { $version }. Das meiste sollte funktionieren; wenn etwas fehlschlägt, melde es bitte.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi hat das nicht verstanden: { $fields }. Seine API hat sich geändert; bitte melde es.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = Noch nicht geprüft
common-dot-answering = Antwortet
common-dot-slow = Antwortet langsam
common-dot-unsure = Hat einmal nicht geantwortet
common-dot-failing = Antwortet nicht
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, in { $seconds } s
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }: { $error }
common-dot-checked = { $state }. Geprüft { $date }

## Pages that did not load

common-failure-title = Diese Seite wurde nicht geladen
common-failure-unreachable = Mangarove erreicht Suwayomi nicht
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove liest alles über Suwayomi und hat es unter { $address } ohne Antwort angefragt. Meistens:
common-failure-down-starting = Suwayomi läuft nicht oder startet noch: Das kann eine Minute dauern.
common-failure-down-address = SUWAYOMI_URL zeigt woandershin. In einem Container ist localhost der Container selbst: Nimm den Namen oder die Adresse von Suwayomis Container.
common-failure-down-login = Suwayomi verlangt eine Anmeldung: Setze SUWAYOMI_AUTH, SUWAYOMI_USER und SUWAYOMI_PASSWORD.

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi hat nicht geantwortet
common-why-down-advice = Mangarove liest alles über Suwayomi, das vielleicht gerade neu startet. Versuch es gleich noch einmal.
common-why-login = Suwayomi hat die Anmeldung abgelehnt
common-why-login-advice = Suwayomi verlangt eine Anmeldung und hat die von Mangarove nicht akzeptiert. Prüfe SUWAYOMI_AUTH, SUWAYOMI_USER und SUWAYOMI_PASSWORD auf dem Server und starte Mangarove dann neu.
common-why-unknown = Dieses Kapitel gibt es nicht mehr
common-why-unknown-advice = Die Kapitelliste dieses Titels hat sich geändert, seit dieser Link erstellt wurde. Öffne den Titel, um das Kapitel wiederzufinden.
common-why-gone = Dieses Kapitel ist bei der Quelle weg
common-why-gone-advice = Die Quelle hat es entfernt oder neu nummeriert. Wenn du die Kapitelliste aktualisierst, findet es sich meist wieder, unter einer neuen Nummer.
common-why-source = Die Quelle hat ein Problem
common-why-source-advice = Versuche es später noch einmal oder verschiebe den Titel zu einer anderen Quelle.
common-said-uninstalled = Ihre Erweiterung ist nicht mehr installiert. Installiere sie unter Stöbern neu oder verschiebe den Titel zu einer anderen Quelle.
common-said-slow = Die Website hat zu lange nicht geantwortet.
common-said-busy = Die Website bittet um eine Pause: zu viele Besuche in kurzer Zeit.
common-said-blocked = Die Website hat den Besuch abgewiesen, oft um Roboter auszusortieren.
common-said-login = Die Website verlangt eine Anmeldung. Das geht in den Einstellungen der Quelle.
common-said-gone = Das gibt es auf der Website nicht mehr.
common-said-broken = Die Website selbst hat gerade eine Störung.
common-said-unreachable = Die Website ist nicht zu finden oder nicht erreichbar. Vielleicht ist sie offline oder umgezogen.
common-said-empty = Die Quelle führt keine Kapitel für diesen Titel.
common-said-changed = Die Website hat sich geändert, und die Erweiterung kann sie nicht lesen. Meist hilft ein Update der Erweiterung.
common-said-unclear = Bei der Quelle ist etwas schiefgegangen.
common-said-details = Technische Details

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = Neue Kapitel

## Texts for scripts

js-common-ok = OK
js-common-cancel = Abbrechen
js-common-failed = Das hat nicht geklappt. Bitte versuch es noch einmal.
js-common-pin-wrong = Diese PIN stimmt nicht.
js-common-pin-too-many = Zu viele falsche Versuche. Bitte warte ein paar Minuten.
# Under a search field: the searches made before on this device.
js-common-recent = Letzte Suchen
js-common-recent-clear = Leeren
js-common-recent-remove = { $search } aus den letzten Suchen entfernen

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = Deine Manga-Bibliothek

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = Anmelden
common-login-user = Name
common-login-password = Passwort
common-login-button = Anmelden
common-login-wrong = Name und Passwort passen nicht zusammen.
common-login-resting = { $minutes ->
    [one] Zu viele Versuche. Versuch es in { $minutes } Minute noch einmal.
   *[other] Zu viele Versuche. Versuch es in { $minutes } Minuten noch einmal.
}
# The form was sent from another site.
common-login-elsewhere = Melde dich auf der Seite von Mangarove selbst an.
common-login-failed = Anmelden hat nicht geklappt: Der Server konnte die Sitzung nicht speichern. Sieh in sein Protokoll.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = Melde dich zuerst an.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = Mit { $provider } anmelden
common-login-oidc-down = { $provider } hat nicht geantwortet, darum geht die Anmeldung darüber gerade nicht. Versuch es später noch einmal.
common-login-oidc-refused = { $provider } hat dich nicht hereingelassen, oder die Anmeldung wurde abgebrochen.
common-login-oidc-stale = Diese Anmeldung wurde woanders oder vor zu langer Zeit begonnen. Fang sie hier neu an.
common-login-oidc-token = { $provider } hat geantwortet, aber die Antwort war nicht in Ordnung. Das Protokoll des Servers sagt, warum.
common-login-oidc-group = Du bist dort angemeldet, aber in keiner Gruppe, die Mangarove benutzen darf.
# On the login page after signing out.
common-login-signed-out = Du bist abgemeldet.
common-updates-fresh = { $count ->
    [one] Ein Titel hat neue Kapitel
   *[other] { $count } Titel haben neue Kapitel
}
common-find = Alles durchsuchen
common-find-what = Titel, Seiten und Einstellungen
js-common-find-sources = Alle Quellen nach „{ $text }“ durchsuchen
