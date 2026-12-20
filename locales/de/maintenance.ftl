# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = Wartung
# Link back to the Settings page.
maintenance-back = Einstellungen
maintenance-intro = Pflege von Suwayomi und Mangarove. Das meiste wird selten gebraucht.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = Abschnitte
# The row of links to the parts of the page.
maintenance-nav-backups = Backups
maintenance-nav-clearing = Leeren
maintenance-nav-version = Version
maintenance-nav-covers = Cover
maintenance-nav-attention = Zu prüfen
maintenance-nav-errors = Fehler

## Maintenance: backups

maintenance-backup-heading = Backups von Suwayomi
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = Ein Backup enthält deine Bibliothek, Kategorien, was gelesen wurde, und Einstellungen. { $warning } Es geht direkt als Download auf dieses Gerät und wird nirgends sonst gespeichert.
maintenance-backup-intro-warning = Es kann auch Anmeldungen bei Trackern enthalten, also bewahre es sicher auf und teile es nicht.
# Opens the list of what goes into a backup.
maintenance-backup-choose = Inhalt auswählen
maintenance-backup-manga = Titel in der Bibliothek
maintenance-backup-categories = Kategorien
maintenance-backup-chapters = Kapitel und was gelesen wurde
maintenance-backup-history = Leseverlauf
maintenance-backup-tracking = Tracker
maintenance-backup-tracking-hint = Kann Anmeldungen bei Tracker-Websites enthalten.
maintenance-backup-client-data = Daten von Apps wie Mangarove
maintenance-backup-client-data-hint = Notizen, ausgeblendete Gruppen und andere in Suwayomi gespeicherte Einstellungen.
maintenance-backup-server-settings = Suwayomis Einstellungen
maintenance-backup-make = Backup erstellen
maintenance-backup-unreadable = Diese Datei ist kein Backup, das Suwayomi lesen kann. Sie ist vielleicht beschädigt, abgeschnitten oder von einer anderen App.
maintenance-restore-heading = Backup prüfen oder wiederherstellen
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = Wähle eine Backup-Datei. Sie wird zuerst geprüft; nichts ändert sich, bis du sie wiederherstellst. Bis zu { $most } MB.
maintenance-restore-choose = Backup-Datei wählen
maintenance-restore-start = Dieses Backup wiederherstellen
maintenance-restore-dialog-title = Dieses Backup wiederherstellen?
maintenance-restore-dialog-adds = Titel, Kategorien und was gelesen wurde, werden aus dem Backup zu dem hinzugefügt, was Suwayomi jetzt hat.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }, ebenso die Daten von Apps wie Mangarove: Notizen, ausgeblendete Gruppen und Ähnliches.
maintenance-restore-dialog-replace = Einstellungen im Backup ersetzen die, die Suwayomi jetzt hat
maintenance-restore-dialog-undo = Das lässt sich nicht rückgängig machen. Erstelle vorher ein Backup, wenn du den jetzigen Stand vielleicht zurückhaben willst.
maintenance-restore-cancel = Abbrechen
maintenance-restore-confirm = Wiederherstellen

## Maintenance: clearing

maintenance-clearing-heading = Leeren
maintenance-clear-images-heading = Zwischengespeicherte Bilder
maintenance-clear-images-hint = Hilft, wenn Seiten oder Cover kaputt oder veraltet aussehen, oder um Platz auf dem Server zu schaffen.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = Leeren
maintenance-clear-images-confirm = Zwischengespeicherte Bilder leeren? Beim Stöbern gespeicherte Seiten und Cover werden entfernt und bei Bedarf neu von den Quellen geholt. Heruntergeladene Kapitel und die Cover deiner Bibliothek bleiben.
maintenance-clear-images = Bilder-Cache leeren
maintenance-clear-browser-heading = Cookies und Cache des eingebauten Browsers
maintenance-clear-browser-hint = Suwayomi öffnet manche Websites in einem eigenen Browser. Ihn zu leeren hilft, wenn eine Quelle immer wieder an ihrer Website-Prüfung scheitert oder ständig eine neue Anmeldung verlangt.
maintenance-clear-browser-confirm = Cookies und Cache des eingebauten Browsers leeren? Anmeldungen bei Quellen und bestandene Website-Prüfungen werden vergessen.
maintenance-clear-browser = Cookies und Cache leeren

## Maintenance: the version of Suwayomi

maintenance-version-heading = Suwayomi-Version
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = Nach neuerer Version suchen
maintenance-version-install = Eine neue Version zu installieren ist Sache dessen, der den Server betreibt.
maintenance-version-unknown = Suwayomi antwortet nicht, daher ist seine Version unbekannt.

## Maintenance: covers

maintenance-covers-heading = Cover
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
    [one] { $count } Cover gespeichert, { $size }.
   *[other] { $count } Cover gespeichert, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = Heruntergeladene Kapitel: { $size }. { $link }
maintenance-downloads-see = Zu den Downloads
maintenance-covers-explain = Mangarove behält von jedem Cover dauerhaft eine kleine Kopie, daher erscheint ein neues Cover bei der Quelle nicht von selbst. Für das neue Cover eines Titels nutze Neues Cover auf seiner Seite, unter Sonstiges.
# The button that confirms, in the question before it.
maintenance-covers-again-yes = Neu erstellen
maintenance-covers-again-confirm = Alle Cover neu erstellen? Sie werden beim Stöbern neu aus Suwayomi erstellt, was eine Weile langsamer ist.
maintenance-covers-again = Alle Cover neu erstellen

## Maintenance: titles that need attention

maintenance-attention-heading = Titel, die Aufmerksamkeit brauchen
# $cause is an error, often in English.
maintenance-attention-unread = Die letzte Prüfung konnte nicht gelesen werden: { $cause }
maintenance-attention-none = Nichts braucht Aufmerksamkeit.
maintenance-attention-hint = Zieh einen Titel zu einer anderen Quelle um oder aktualisiere ihn, um seine Quelle erneut zu fragen.
maintenance-attention-move = Umziehen
maintenance-attention-refresh = Aktualisieren
# Under a title, why it needs attention.
maintenance-trouble-no-source = Seine Quelle ist nicht installiert
maintenance-trouble-no-chapters = Er hat keine Kapitel
maintenance-trouble-failed-check = Er ist bei der letzten Suche nach neuen Kapiteln fehlgeschlagen

## Maintenance: the last errors

maintenance-errors-heading = Letzte Fehler
maintenance-errors-none = Keine Fehler seit dem Start von Mangarove.
maintenance-errors-count = { $count ->
    [one] { $count } Fehler seit dem Start von Mangarove
   *[other] { $count } Fehler seit dem Start von Mangarove
}
maintenance-errors-hint = Adressen, Schlüssel und Tokens werden weggelassen, damit sie in einer Meldung geteilt werden können.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }, { $place }, { $times }-mal
# When the time of an error is not known.
maintenance-some-time = irgendwann
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = ein privater Titel

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file } wurde von einem neueren Mangarove geschrieben (Format { $found }, dieses kennt { $known }). Was diese Version versteht, wird genutzt; die ursprüngliche Datei wird als { $copy } aufbewahrt.
# $cause is an error in English.
maintenance-file-damaged = { $file } konnte nicht gelesen werden ({ $cause }), daher ist Mangarove ohne sie gestartet.
maintenance-file-damaged-kept = { $file } konnte nicht gelesen werden ({ $cause }), daher ist Mangarove ohne sie gestartet. Die Datei wird als { $copy } aufbewahrt.

## Maintenance: texts for the page's script

js-maintenance-backup-making = Backup wird erstellt. Bei einer großen Bibliothek kann das eine Minute dauern.
js-maintenance-backup-failed = Das Backup konnte nicht erstellt werden. Suwayomi ist vielleicht beschäftigt oder nicht erreichbar. Bitte versuch es noch einmal.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = Backup erstellt: { $name }, { $size }. Bewahre es sicher auf.
js-maintenance-file-too-big = { $name } ist { $size } groß, mehr als ein Backup sein darf.
js-maintenance-checking = Prüfe { $name }…
js-maintenance-not-sent = Die Datei konnte nicht gesendet werden. Bitte versuch es noch einmal.
js-maintenance-too-large = Diese Datei ist zu groß für ein Backup.
js-maintenance-no-answer = Suwayomi hat nicht geantwortet. Bitte versuch es noch einmal.
js-maintenance-readable = { $name } ist ein Backup, das Suwayomi lesen kann.
# $list is a list of names.
js-maintenance-missing-sources = Genutzte Quellen, die nicht installiert sind: { $list }. Ihre Titel kommen zurück, bekommen aber keine neuen Kapitel, bis die Quelle installiert ist.
js-maintenance-missing-trackers = Genutzte Tracker ohne Anmeldung: { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = Wartet auf den Start
js-maintenance-step-categories = Kategorien werden wiederhergestellt
js-maintenance-step-manga = Titel werden wiederhergestellt
js-maintenance-step-meta = Daten von Apps werden wiederhergestellt
js-maintenance-step-settings = Einstellungen werden wiederhergestellt
js-maintenance-step-other = Wird wiederhergestellt
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }: { $done } von { $total }…
js-maintenance-restored = Das Backup ist wiederhergestellt.
js-maintenance-restore-failed = Die Wiederherstellung ist mittendrin fehlgeschlagen. Was bis dahin wiederhergestellt wurde, bleibt.
js-maintenance-sending = Backup wird gesendet…
js-maintenance-restore-not-started = Die Wiederherstellung konnte nicht starten. Bitte versuch es noch einmal.
js-maintenance-cleared-images = Zwischengespeicherte Bilder sind geleert.
js-maintenance-cleared-browser = Cookies und Cache des eingebauten Browsers sind geleert.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = Suche…
js-maintenance-version-failed = Konnte nicht nach einer neueren Version suchen. Suwayomi hat vielleicht keine Internetverbindung.
js-maintenance-newest = Das ist die neueste Version.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = Eine neuere Version ist erschienen: { $tag }.{ " " }
js-maintenance-what-is-new = Was ist neu
js-maintenance-covers-again = Cover werden beim Stöbern neu erstellt.

## Downloads: the page

downloads-title = Downloads
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = Automatisierung
downloads-stored-heading = Auf dem Server
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove hat aufgehört, von selbst herunterzuladen. { $why } Ändere das Limit unter { $link }.
downloads-own = { $count ->
    [one] Mangarove hat { $count } dieser Kapitel selbst heruntergeladen.
   *[other] Mangarove hat { $count } dieser Kapitel selbst heruntergeladen.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
    [one] Mangarove hat { $count } dieser Kapitel selbst heruntergeladen, von höchstens { $limit }.
   *[other] Mangarove hat { $count } dieser Kapitel selbst heruntergeladen, von höchstens { $limit }.
}
# $free and $total are sizes such as 120 GB.
downloads-disk = Der Speicher hat { $free } von { $total } frei.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = Der Speicher hat { $free } von { $total } frei, { $warning }.
downloads-disk-nearly-full = fast voll
downloads-stored-none = Keine Kapitel heruntergeladen.
downloads-stored-summary = { $count ->
    [one] { $count } Kapitel
   *[other] { $count } Kapitel
} aus { $titles ->
    [one] { $titles } Titel
   *[other] { $titles } Titeln
}, davon { $read } gelesen.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = Löschen
downloads-delete-read-confirm = { $count ->
    [one] { $count } gelesenes Kapitel löschen? Kapitel mit Lesezeichen bleiben.
   *[other] { $count } gelesene Kapitel löschen? Kapitel mit Lesezeichen bleiben.
}
downloads-delete-read-title = Gelesene Kapitel löschen
downloads-delete-read = Gelesene löschen
downloads-delete-all-confirm = { $count ->
    [one] Das { $count } Kapitel vom Server löschen?
   *[other] Alle { $count } Kapitel vom Server löschen?
}
downloads-delete-all-title = Alle Downloads löschen
downloads-delete-all = Alle löschen
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count ->
        [one] { $count } Kapitel
       *[other] { $count } Kapitel
    }
   *[other] { $count ->
        [one] { $count } Kapitel, { $read } gelesen
       *[other] { $count } Kapitel, { $read } gelesen
    }
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = Die gelesenen Kapitel von { $title } löschen?
downloads-title-delete-read-label = Gelesene Kapitel von { $title } löschen
# Short button beside each title, next to its icon.
downloads-title-delete-read = Gelesene
downloads-title-delete-all-confirm = Alle heruntergeladenen Kapitel von { $title } löschen?
downloads-title-delete-all-label = Alle Downloads von { $title } löschen
# Short button beside each title, next to its icon.
downloads-title-delete-all = Alle

## Downloads: new chapters

downloads-new-heading = Neue Kapitel
downloads-new-who = Wer neue Kapitel von selbst herunterlädt
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] Zwei Dinge laden Kapitel von selbst herunter. { $suwayomi } kann neue Kapitel herunterladen, sobald eine Prüfung sie findet, für die hier gewählten Kategorien. Das sind Suwayomis Einstellungen, sie gelten also auch dort. { $mangarove } kann beim Lesen die nächsten Kapitel heruntergeladen halten, unter { $link } (gerade aus).
   *[other] Zwei Dinge laden Kapitel von selbst herunter. { $suwayomi } kann neue Kapitel herunterladen, sobald eine Prüfung sie findet, für die hier gewählten Kategorien. Das sind Suwayomis Einstellungen, sie gelten also auch dort. { $mangarove } hält beim Lesen die nächsten { $ahead } Kapitel heruntergeladen, unter { $link }.
}
downloads-new-suwayomi = Suwayomi lädt neue Kapitel herunter
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = Wie üblich
downloads-include-always = Immer
downloads-include-never = Nie

## Downloads: the queue

downloads-queue-empty = Nichts wartet.
downloads-queue-waiting = { $count } wartend
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count } wartend, { $failed }
downloads-queue-failed = { $count } fehlgeschlagen
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. Pausiert.
downloads-queue-pause = Pause
# Starts the paused queue again.
downloads-queue-resume = Weiter
downloads-queue-retry-all = Alle erneut versuchen
# The button that confirms, in the question before it.
downloads-queue-clear-yes = Leeren
downloads-queue-clear-confirm = { $count ->
    [one] Das { $count } Kapitel aus der Warteschlange nehmen?
   *[other] Alle { $count } Kapitel aus der Warteschlange nehmen?
}
downloads-queue-clear = Leeren
downloads-queue-hint = Öffne einen Titel, um Kapitel auf den Server zu speichern.
downloads-queue-first-title = Diese zuerst herunterladen
downloads-queue-first = Zuerst
downloads-queue-cancel-title = Alles von diesem Titel abbrechen
downloads-queue-cancel-label = Alles von { $title } abbrechen
# After the name of a chapter that failed to download.
downloads-item-failed = · fehlgeschlagen
downloads-item-failed-after = { $tries ->
    [one] · fehlgeschlagen nach { $tries } Versuch
   *[other] · fehlgeschlagen nach { $tries } Versuchen
}
downloads-item-retry = Erneut versuchen
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = Früher: { $chapter }
downloads-item-later = Später: { $chapter }
downloads-item-cancel = { $chapter } abbrechen

## Downloads: texts for the page's script

js-downloads-not-done = Das hat nicht geklappt. Bitte versuch es noch einmal.

## Duplicates: the list

duplicates-title = Duplikate
duplicates-intro = Titel, die wahrscheinlich doppelt in deiner Bibliothek sind, meist von zwei Quellen. Der Fortschritt ist dann aufgeteilt, und beide werden nach neuen Kapiteln geprüft. Vergleiche sie und behalte einen: Was gelesen wurde, kommt mit.
duplicates-none = Kein Titel scheint doppelt in deiner Bibliothek zu sein.
# Why titles are thought to be the same.
duplicates-same-name = Gleicher Name
duplicates-by-anilist = Andere Namen passen, laut AniList
duplicates-similar = Ähnliche Namen, weniger sicher
duplicates-no-source = Quelle nicht installiert
duplicates-unread = { $count } ungelesen
duplicates-compare = Vergleichen
# Marks a group as not being the same title.
duplicates-dismiss = Nicht derselbe

## Duplicates: comparing

duplicates-compare-title = Vergleichen
duplicates-nothing-to-compare = Nichts zu vergleichen
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = Wähle zwei bis sechs Titel deiner Bibliothek unter { $link }.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = Kapitel
duplicates-open-from-each = von jedem öffnen
# Labels of the facts about each title.
duplicates-fact-source = Quelle
duplicates-fact-status = Status
duplicates-fact-author = Autor
duplicates-fact-chapters = Kapitel
duplicates-fact-newest = Neuestes
duplicates-fact-missing = Fehlend
duplicates-fact-read = Gelesen
duplicates-fact-bookmarked = Mit Lesezeichen
duplicates-fact-downloaded = Heruntergeladen
# The source of a title is not installed.
duplicates-not-installed = Nicht installiert
duplicates-author-unknown = Unbekannt
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = Keins
duplicates-more-gaps = und { $count } weitere Lücken
duplicates-date-unknown = Datum unbekannt
duplicates-today = heute
duplicates-yesterday = gestern
duplicates-days-ago = { $count ->
    [one] vor { $count } Tag
   *[other] vor { $count } Tagen
}
duplicates-months-ago = { $count ->
    [one] vor { $count } Monat
   *[other] vor { $count } Monaten
}
duplicates-years-ago = { $count ->
    [one] vor { $count } Jahr
   *[other] vor { $count } Jahren
}
duplicates-open = { $chapter } öffnen
duplicates-no-chapter = Kein Kapitel { $number } hier
duplicates-keep-this = Diesen behalten

## Duplicates: keeping one

duplicates-keep-title = Einen behalten
duplicates-keep-heading = Diesen behalten?
duplicates-keep-counts = { $count ->
    [one] { $count } Kapitel, { $read } gelesen
   *[other] { $count } Kapitel, { $read } gelesen
}
# A title merged into the one kept, and its source.
duplicates-from = Von { $title } ({ $source })
duplicates-from-no-source = Von { $title } (Quelle nicht installiert)
duplicates-plan-read = Als gelesen zu markierende Kapitel: { $count }.
duplicates-plan-started = Angefangene Kapitel, die ihre Seite behalten: { $count }.
duplicates-plan-bookmarked = Lesezeichen, die mitkommen: { $count }.
duplicates-plan-leaves = Seine Kategorien kommen mit, und er verlässt deine Bibliothek.
duplicates-plan-nothing-unread = Nichts Gelesenes wird ungelesen.
duplicates-keep-no-chapters = Dieser Titel hat keine Kapitel, daher kann nichts mit ihm zusammengeführt werden. Behalte einen anderen.
duplicates-delete-downloads = { $count ->
    [one] Auch das { $count } von den anderen heruntergeladene Kapitel löschen. Sonst bleibt es auf dem Server.
   *[other] Auch die { $count } von den anderen heruntergeladenen Kapitel löschen. Sonst bleiben sie auf dem Server.
}

## Duplicates: texts for the page's script

js-duplicates-none = Kein Titel scheint doppelt in deiner Bibliothek zu sein.
