# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove está conectado. Los capítulos nuevos aparecerán en este chat.
message-telegram-test = Mangarove puede contactarte aquí. Los capítulos nuevos aparecerán en este chat.
# The first line of a message about new chapters.
message-telegram-heading = Capítulos nuevos
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count } capítulos, { $first } a { $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = y { $count } títulos más: { $link }
message-telegram-updates = Novedades
message-telegram-private = { $count ->
    [one] { $count } capítulo nuevo en categorías privadas
   *[other] { $count } capítulos nuevos en categorías privadas
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (no guardado)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
    [one] { $count } capítulo nuevo
   *[other] { $count } capítulos nuevos
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = Capítulos nuevos
message-push-test = Las notificaciones funcionan en este dispositivo.
# New chapters of titles that are only counted.
message-push-private = En categorías privadas
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } y { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } y { $count } más

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = Capítulos nuevos
message-event-download-failed = Falló una descarga
message-event-downloads-finished = Descargas terminadas
message-event-check-finished = Terminó una búsqueda de capítulos nuevos
message-event-failing = Un título o una fuente sigue fallando
message-event-read-to-end = Se leyó un título hasta el final
message-event-test = Prueba
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove: { $event }
# The first line of a call.
message-event-test-summary = Mangarove puede llegar a esta dirección.
message-event-check-done = { $titles ->
    [one] Terminó la búsqueda de capítulos nuevos: { $titles } título, { $failed } no se pudieron comprobar
   *[other] Terminó la búsqueda de capítulos nuevos: { $titles } títulos, { $failed } no se pudieron comprobar
}
message-event-titles-failing = No se pudieron comprobar estos títulos
message-event-downloads-failed = { $count ->
    [one] Falló una descarga
   *[other] Fallaron { $count } descargas
}
# A title with some of its new chapters.
message-webhook-title = { $title }: { $chapters }
message-webhook-title-more = { $title }: { $chapters } y { $count } más
message-webhook-private = { $count } en categorías privadas

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = La fuente { $source } sigue fallando: { $why }
message-source-no-answer = Sin respuesta en { $seconds } s

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = El disco está casi lleno: quedan { $free } libres.
message-limit-reached = Se alcanzó el límite de { $limit } capítulos descargados por Mangarove.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } no respondió: { $why }
message-scanner-key-refused = { $server } no aceptó la clave de API
message-scanner-status = { $server } respondió con el estado { $status }
message-scanner-unexpected = { $server } no respondió como se esperaba
message-scanner-unexpected-because = { $server } no respondió como se esperaba: { $why }
message-scanner-no-library = { $server } no tiene ninguna biblioteca con esos nombres
