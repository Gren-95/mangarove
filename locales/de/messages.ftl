# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove ist verbunden. Neue Kapitel erscheinen in diesem Chat.
message-telegram-test = Mangarove erreicht dich hier. Neue Kapitel erscheinen in diesem Chat.
# The first line of a message about new chapters.
message-telegram-heading = Neue Kapitel
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count } Kapitel, { $first } bis { $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = und { $count } weitere Titel: { $link }
message-telegram-updates = Neuigkeiten
message-telegram-private = { $count ->
    [one] { $count } neues Kapitel in privaten Kategorien
   *[other] { $count } neue Kapitel in privaten Kategorien
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (nicht gespeichert)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
    [one] { $count } neues Kapitel
   *[other] { $count } neue Kapitel
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = Neue Kapitel
message-push-test = Benachrichtigungen funktionieren auf diesem Gerät.
# New chapters of titles that are only counted.
message-push-private = In privaten Kategorien
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } und { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } und { $count } weitere

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = Neue Kapitel
message-event-download-failed = Ein Download ist fehlgeschlagen
message-event-downloads-finished = Downloads abgeschlossen
message-event-check-finished = Eine Suche nach neuen Kapiteln ist fertig
message-event-failing = Ein Titel oder eine Quelle schlägt immer wieder fehl
message-event-read-to-end = Ein Titel wurde zu Ende gelesen
message-event-test = Test
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove: { $event }
# The first line of a call.
message-event-test-summary = Mangarove erreicht diese Adresse.
message-event-check-done = { $titles ->
    [one] Die Suche nach neuen Kapiteln ist fertig: { $titles } Titel, { $failed } konnten nicht geprüft werden
   *[other] Die Suche nach neuen Kapiteln ist fertig: { $titles } Titel, { $failed } konnten nicht geprüft werden
}
message-event-titles-failing = Diese Titel konnten nicht geprüft werden
message-event-downloads-failed = { $count ->
    [one] Ein Download ist fehlgeschlagen
   *[other] { $count } Downloads sind fehlgeschlagen
}
# A title with some of its new chapters.
message-webhook-title = { $title }: { $chapters }
message-webhook-title-more = { $title }: { $chapters } und { $count } weitere
message-webhook-private = { $count } in privaten Kategorien

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = Die Quelle { $source } schlägt immer wieder fehl: { $why }
message-source-no-answer = Keine Antwort innerhalb von { $seconds } s

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = Der Speicher ist fast voll: { $free } frei.
message-limit-reached = Das Limit von { $limit } Kapiteln, die Mangarove herunterlädt, ist erreicht.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } hat nicht geantwortet: { $why }
message-scanner-key-refused = { $server } hat den API-Schlüssel nicht akzeptiert
message-scanner-status = { $server } antwortete mit Status { $status }
message-scanner-unexpected = { $server } hat nicht wie erwartet geantwortet
message-scanner-unexpected-because = { $server } hat nicht wie erwartet geantwortet: { $why }
message-scanner-no-library = { $server } hat keine Bibliothek mit diesen Namen
