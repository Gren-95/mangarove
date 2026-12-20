# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove est connecté. Les nouveaux chapitres seront listés dans cette discussion.
message-telegram-test = Mangarove peut te joindre ici. Les nouveaux chapitres seront listés dans cette discussion.
# The first line of a message about new chapters.
message-telegram-heading = Nouveaux chapitres
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count } chapitres, de { $first } à { $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = et { $count } titres de plus : { $link }
message-telegram-updates = Mises à jour
message-telegram-private = { $count ->
    [one] { $count } nouveau chapitre dans les catégories privées
   *[other] { $count } nouveaux chapitres dans les catégories privées
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (non enregistré)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
    [one] { $count } nouveau chapitre
   *[other] { $count } nouveaux chapitres
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = Nouveaux chapitres
message-push-test = Les notifications fonctionnent sur cet appareil.
# New chapters of titles that are only counted.
message-push-private = Dans les catégories privées
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } et { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } et { $count } de plus

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = Nouveaux chapitres
message-event-download-failed = Un téléchargement a échoué
message-event-downloads-finished = Téléchargements terminés
message-event-check-finished = Une recherche de nouveaux chapitres est terminée
message-event-failing = Un titre ou une source échoue sans cesse
message-event-read-to-end = Un titre a été lu jusqu’au bout
message-event-test = Test
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove : { $event }
# The first line of a call.
message-event-test-summary = Mangarove peut joindre cette adresse.
message-event-check-done = { $titles ->
    [one] La recherche de nouveaux chapitres est terminée : { $titles } titre, { $failed } n’ont pas pu être vérifiés
   *[other] La recherche de nouveaux chapitres est terminée : { $titles } titres, { $failed } n’ont pas pu être vérifiés
}
message-event-titles-failing = Ces titres n’ont pas pu être vérifiés
message-event-downloads-failed = { $count ->
    [one] Un téléchargement a échoué
   *[other] { $count } téléchargements ont échoué
}
# A title with some of its new chapters.
message-webhook-title = { $title } : { $chapters }
message-webhook-title-more = { $title } : { $chapters } et { $count } de plus
message-webhook-private = { $count } dans les catégories privées

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = La source { $source } échoue sans cesse : { $why }
message-source-no-answer = Pas de réponse en { $seconds } s

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = Le disque est presque plein : { $free } libres.
message-limit-reached = La limite de { $limit } chapitres téléchargés par Mangarove est atteinte.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } n’a pas répondu : { $why }
message-scanner-key-refused = { $server } n’a pas accepté la clé d’API
message-scanner-status = { $server } a répondu avec le statut { $status }
message-scanner-unexpected = { $server } n’a pas répondu comme prévu
message-scanner-unexpected-because = { $server } n’a pas répondu comme prévu : { $why }
message-scanner-no-library = { $server } n’a aucune bibliothèque portant ces noms
