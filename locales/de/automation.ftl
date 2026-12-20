# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = Automatisierung
automation-intro = Auf dem Server gespeichert, für jedes Gerät: was er von selbst erledigt.
# The two choices of many settings here.
automation-off = Aus
automation-on = An
# Opens the longer explanation under a setting.
automation-more = Mehr dazu

## Downloads

automation-downloads = Downloads
automation-ahead = Beim Lesen die nächsten Kapitel heruntergeladen halten
automation-ahead-help = Funktioniert für Titel in deiner Bibliothek.
automation-clean = Diese Kapitel nach dem Lesen löschen
automation-keep = Behalten
automation-delete = Löschen
automation-clean-help = Kapitel, die du selbst heruntergeladen oder mit Lesezeichen versehen hast, werden nie gelöscht.
automation-download-new = Neue Kapitel herunterladen, bevor Bescheid gegeben wird
automation-download-new-help = Neue Kapitel in den unter Neue Kapitel gewählten Kategorien oder in der ganzen Bibliothek. Eine Nachricht wartet bis zu einer halben Stunde auf sie und nennt dann, welche nicht gespeichert sind. Das Aufräumen nach dem Lesen gilt auch für sie.
automation-new-most = Höchstens so viele neue Kapitel pro Titel und Prüfung
automation-new-most-help = Damit ein gerade umgezogener Titel nicht Hunderte Kapitel herunterlädt.
automation-limit = Höchstens so viele Kapitel, die Mangarove selbst heruntergeladen hält
automation-no-limit = Kein Limit
automation-at-limit = Wenn das erreicht ist
automation-at-limit-stop = Anhalten und Bescheid geben
automation-at-limit-oldest = Die ältesten gelesenen entfernen
automation-at-limit-help = Nur seine eigenen Downloads zählen und werden entfernt. Wenn der Speicher fast voll ist, hält es auf jeden Fall an, sofern es den Speicher sehen kann (DOWNLOADS_DIR).

## Chapters

automation-chapters = Kapitel
automation-notes = Notizen zwischen Kapiteln weglassen
automation-notes-only = Nur Notizen
automation-notes-all = Alle davon
automation-notes-help = Kapitel wie 45.5 und Kapitel 0 sind oft nur eine Notiz: eine Pause, eine Verzögerung, ein Teaser. Sobald ein späteres Kapitel erschienen oder der Titel abgeschlossen ist, zählen sie nicht mehr als ungelesen und werden beim Weiterlesen übersprungen. Nur Notizen lässt die kurzen und die so benannten weg und behält Nebengeschichten. Nichts wird als gelesen markiert, und jeder Titel kann sie behalten.

## Sources

automation-sources = Quellen
automation-source-checks = Jede Quelle fragen, ob sie noch antwortet
# How often sources are asked.
automation-every-hours = { $count ->
    [one] Jede Stunde
   *[other] Alle { $count } Stunden
}
automation-daily = Täglich
automation-source-checks-help = Eine Quelle nach der anderen, nach der ersten Seite ihrer Beliebt-Liste. Das Ergebnis erscheint als Punkt neben jeder Quelle.

## Other sites

automation-other-sites = Andere Websites
automation-anilist = Mehr über Titel von AniList
automation-anilist-help = Zeigt die Wertung, Rezensionen und Forenthreads von AniList und für einen dort verknüpften Titel seine anderen Namen, Details und verwandte Titel. Andere Namen helfen auch, einen Titel in anderen Quellen und doppelt in deiner Bibliothek zu finden. Wenn du einen Titel dort nachschlägst, wird sein Name an AniList gesendet, eine andere Firma; danach nur noch seine AniList-Nummer. Kein Konto nötig.
automation-mangaupdates = Neueste Kapitel und Gruppen von MangaUpdates
automation-mangaupdates-help = Zeigt auf der Seite eines Titels das neueste Kapitel, das MangaUpdates kennt, damit du siehst, wann deine Quelle zurückliegt, und welche Gruppen ihn übersetzen. Wenn du einen Titel dort nachschlägst, wird sein Name an MangaUpdates gesendet, eine andere Firma; danach nur noch seine MangaUpdates-Nummer, alle paar Tage. Kein Konto nötig.

## Komga and Kavita

automation-scanners = Komga und Kavita
automation-scan-after = Nach Downloads scannen
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = Wenn Komga oder Kavita auch Suwayomis Downloads liest, kann Mangarove es bitten zu scannen, sobald Kapitel heruntergeladen oder gelöscht werden. Richte das auf dem Server ein: { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = scannt nach den nächsten Downloads.
# $ago is a time such as "3 min ago".
automation-scan-last = letzter Scan angefragt { $ago }.
automation-scan-now = Jetzt scannen
automation-read-sync = Kapitel dort auch als gelesen markieren
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = noch nichts gesendet.
automation-read-sync-last = zuletzt gesendet { $ago }.
automation-read-sync-waiting = { $count ->
    [one] { $count } Kapitel wartet.
   *[other] { $count } Kapitel warten.
}
automation-read-sync-help = Ein Kapitel, das du in Mangarove liest, wird auch in Komga und Kavita als gelesen markiert. Sie werden über ihre Dateien gefunden, daher zählen nur als CBZ heruntergeladene Kapitel. Eins, das ein Server noch nicht zeigt, wartet auf seinen nächsten Scan, höchstens eine Woche, und nichts geht verloren, solange ein Server weg ist. Lesen in Komga oder Kavita ändert nichts in Mangarove.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = gerade eben
automation-ago-minutes = vor { $count } Min.
automation-ago-hours = vor { $count } Std.
automation-ago-days = vor { $count } Tagen

## New chapters: messages and notifications

automation-new-chapters = Neue Kapitel
automation-notify = Über neue Kapitel informieren
automation-notify-help = Als Benachrichtigung auf den unten eingeschalteten Geräten und in Telegram, wenn es verbunden ist. Eine Nachricht pro Prüfung, sobald sich die Kapitel wirklich öffnen lassen.
automation-categories = Nur für diese Kategorien
automation-categories-help = Hake keine an, um über die ganze Bibliothek informiert zu werden.
automation-quiet = Nicht stören
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = Von
automation-quiet-to = bis
automation-quiet-help = Nachrichten warten bis dahin, und die Kapitel, die in der Zwischenzeit kamen, kommen in einer Nachricht. Es gelten die Zeiten des Servers.
automation-private = Private Kategorien
automation-private-count = Nur zählen
automation-private-names = Titel nennen
automation-private-help = Ohne Namen sagt eine Nachricht „1 neues Kapitel in privaten Kategorien“.
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = Sprache der Nachrichten
automation-language-default = Standard (English)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (unvollständig)
automation-language-help = Für Telegram, Benachrichtigungen auf Geräten und Webhooks, die ohne ein Gerät rausgehen, von dem die Sprache kommen könnte.

## Notifications on this device

automation-push = Benachrichtigungen auf diesem Gerät
automation-push-no-key = Der Server konnte seinen Schlüssel für Benachrichtigungen nicht erstellen. Sein Log sagt, warum.
automation-push-looking = Suche…
automation-push-switch-on = Einschalten
automation-push-test = Testbenachrichtigung senden
automation-push-help = Neue Kapitel, wie oben eingestellt, auch wenn Mangarove geschlossen ist. Auf einem iPhone oder iPad füge Mangarove zuerst zum Home-Bildschirm hinzu. Benachrichtigungen laufen über den Push-Dienst des Herstellers deines Browsers (Google, Mozilla, Apple oder Microsoft), enthalten aber keine Titel: Wenn eine ankommt, fragt die App Mangarove, was neu ist.
automation-push-devices = Geräte
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , seit { $day }
automation-push-some-time = einiger Zeit
automation-push-remove = Entfernen
automation-push-remove-label = { $device } entfernen
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $browser } auf { $system }
automation-push-device-unknown = Ein Browser
automation-push-unknown = Den Push-Dienst dieses Browsers kennt Mangarove nicht
automation-push-not-on = Dieses Gerät ist nicht eingeschaltet

## Telegram

automation-telegram-refused = Telegram hat die letzte Nachricht endgültig abgelehnt: { $why }. Vielleicht wurde der Bot blockiert oder sein Token ersetzt.
automation-telegram-test = Testnachricht senden
automation-telegram-unset = Setze TELEGRAM_BOT_TOKEN und TELEGRAM_CHAT_ID auf dem Server, um Nachrichten über neue Kapitel zu bekommen.
automation-telegram-server = Auf dem Server mit TELEGRAM_BOT_TOKEN und TELEGRAM_CHAT_ID gesetzt, daher hier nicht änderbar.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = Verbunden: { $bot } sendet Nachrichten an { $chat }.
automation-telegram-token-end = Token endet auf …{ $end }
automation-telegram-disconnect = Trennen
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = Erstelle einen Bot: Öffne in Telegram { $botfather }, sende { $command } und wähle einen Namen und einen Benutzernamen, der auf bot endet. Er antwortet mit einem Token.
automation-telegram-step-token = Füge das Token hier ein. Es bleibt auf dem Server, und nur seine letzten vier Zeichen werden angezeigt.
automation-telegram-token-label = Bot-Token
automation-telegram-check = Prüfen
# $open is a button that opens the bot.
automation-telegram-step-start = Öffne den Bot und tippe auf Start: { $open }
automation-telegram-open = @{ $bot } öffnen
automation-telegram-group = Für eine Gruppe füge den Bot hinzu und sende dort { $code }. Der Code funktioniert einmal, zehn Minuten lang.
automation-telegram-waiting = Warte darauf, dass du auf Start tippst…
automation-telegram-chat-example = Chat-ID, zum Beispiel 123456789
automation-telegram-chat-label = Chat-ID
automation-telegram-connect = Verbinden
# Why a bot could not be connected.
automation-telegram-on-server = Telegram ist auf dem Server eingerichtet
automation-telegram-not-token = Das sieht nicht nach einem Bot-Token aus. Es enthält einen Doppelpunkt, etwa 123456:ABC-DEF…
automation-telegram-token-refused = Telegram hat dieses Token nicht akzeptiert. Kopiere es erneut von @BotFather.
automation-telegram-webhook = Dieser Bot gibt seine Nachrichten an ein anderes Programm weiter (einen Webhook), daher kann Mangarove den Code nicht sehen. Gib stattdessen die Chat-ID ein.
automation-telegram-other-reader = Ein anderes Programm liest die Nachrichten dieses Bots, daher kann Mangarove den Code nicht sehen. Gib stattdessen die Chat-ID ein.
automation-telegram-expired = Der Code ist abgelaufen. Fang noch einmal an.
automation-telegram-not-chat = Eine Chat-ID ist eine Zahl, etwa 123456789 oder -1001234567890, oder ein Kanalname wie @mychannel
automation-telegram-token-first = Füge zuerst das Token des Bots ein
# $why is Telegram's answer.
automation-telegram-no-welcome = Die Begrüßungsnachricht ist nicht angekommen: { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = deinen Chat

## Webhooks

automation-webhooks = Webhooks
automation-webhooks-intro = Mangarove ruft diese Adressen auf, wenn etwas passiert: für Home Assistant, ntfy, Discord, n8n und andere. Jeder Aufruf wird mit dem Geheimnis des Webhooks signiert; wie man das prüft, steht in docs/automation.md im Repository von Mangarove. Titel privater Kategorien werden nur gezählt, wie in Nachrichten.
automation-webhook-test = Testen
automation-webhook-copy-title = Das Geheimnis kopieren, das seine Aufrufe signiert
automation-webhook-copy = Geheimnis kopieren
automation-webhook-remove-label = Webhook entfernen
automation-webhook-remove = Entfernen
automation-webhook-local = Auf diesem Rechner oder in deinem eigenen Netzwerk: Prüfe, ob das die gemeinte Adresse ist.
automation-webhook-switch-on = Einschalten
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = Schlägt seit { $since } fehl. Es wird noch einige Male versucht und nach drei Tagen ausgeschaltet.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $day }. { $mon } { $time } UTC
automation-webhook-address = Adresse
# The kind of message a webhook gets.
automation-webhook-form = Formular
automation-webhook-json = JSON (Home Assistant, n8n und andere)
# Which events call the webhook.
automation-webhook-when = Wann
automation-webhook-categories = Nur Titel in
automation-webhook-categories-help = Hake keine an für die ganze Bibliothek.
automation-webhook-add = Webhook hinzufügen
automation-webhook-choose-event = Wähle mindestens ein Ereignis
automation-webhook-most = Höchstens { $count } Webhooks
automation-webhook-none = Diesen Webhook gibt es nicht
automation-webhook-not-address = Nimm eine Adresse, die mit http:// oder https:// beginnt
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = Ausgeschaltet, nachdem er drei Tage lang fehlschlug: { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = keine Antwort innerhalb von 10 Sekunden
automation-webhook-redirect = { $status }: Einer Weiterleitung an eine andere Adresse wurde nicht gefolgt
automation-webhook-status = der Empfänger antwortete { $status }

## Scripts on the Automation settings

js-automation-failed = Das hat nicht geklappt. Bitte versuch es noch einmal.
js-automation-saved = Gespeichert
js-automation-sent-telegram = Gesendet. Schau in Telegram nach.
js-automation-push-ios = Auf einem iPhone oder iPad füge Mangarove zum Home-Bildschirm hinzu und schalte Benachrichtigungen dort ein.
js-automation-push-none = Dieser Browser kann keine Benachrichtigungen empfangen.
js-automation-push-blocked = Benachrichtigungen sind für diese Seite blockiert. Erlaube sie in den Browsereinstellungen für diese Seite und komm dann zurück.
js-automation-push-switch-off = Ausschalten
js-automation-push-switch-on = Einschalten
js-automation-push-on = An für dieses Gerät.
js-automation-push-off = Aus für dieses Gerät.
# $why is what went wrong.
js-automation-failed-because = Das hat nicht geklappt: { $why }
js-automation-push-sent = Gesendet. Sie sollte gleich erscheinen.
# On the button after copying a secret.
js-automation-copied = Kopiert
js-automation-webhook-remove = Diesen Webhook entfernen?
js-automation-webhook-remove-yes = Entfernen
js-automation-webhook-sent = Gesendet. Der Empfänger hat geantwortet.
js-automation-webhook-failed = Es ist nicht angekommen: { $why }
js-automation-telegram-stop = Keine Nachrichten mehr an Telegram senden? Der Bot selbst bleibt, wie er ist.
js-automation-telegram-stop-yes = Stoppen

## Favourites

automation-favourites-heading = Favoriten
automation-favourites = Favoriten
automation-favourites-help = Ein Stern für die Titel, die du am liebsten magst, eine Zeile und ein Filter für sie in der Bibliothek und eine eigene Seite. Titel bleiben in ihren Kategorien.
automation-favourite-ahead = Kapitel, die für Favoriten heruntergeladen bleiben
automation-favourite-ahead-same = Wie bei anderen
automation-favourite-ahead-help = Gilt für Favoriten statt der Zahl oben, damit die Titel, denen du am meisten folgst, immer bereit sind.
automation-favourites-only = Nur zu Favoriten
automation-favourites-only-help = Nachrichten und Benachrichtigungen informieren nur über neue Kapitel von Favoriten, in den gewählten Kategorien.
