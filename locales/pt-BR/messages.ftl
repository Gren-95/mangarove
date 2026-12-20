# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = O Mangarove está conectado. Os novos capítulos serão listados neste chat.
message-telegram-test = O Mangarove consegue falar com você aqui. Os novos capítulos serão listados neste chat.
# The first line of a message about new chapters.
message-telegram-heading = Novos capítulos
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count } capítulos, de { $first } a { $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = e mais { $count } títulos: { $link }
message-telegram-updates = Atualizações
message-telegram-private = { $count ->
    [one] { $count } novo capítulo em categorias privadas
   *[other] { $count } novos capítulos em categorias privadas
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (não salvo)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
    [one] { $count } novo capítulo
   *[other] { $count } novos capítulos
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = Novos capítulos
message-push-test = As notificações funcionam neste dispositivo.
# New chapters of titles that are only counted.
message-push-private = Em categorias privadas
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } e { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } e mais { $count }

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = Novos capítulos
message-event-download-failed = Um download falhou
message-event-downloads-finished = Downloads concluídos
message-event-check-finished = Uma busca por novos capítulos terminou
message-event-failing = Um título ou fonte continua falhando
message-event-read-to-end = Um título foi lido até o fim
message-event-test = Teste
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove: { $event }
# The first line of a call.
message-event-test-summary = O Mangarove consegue acessar este endereço.
message-event-check-done = { $titles ->
    [one] A busca por novos capítulos terminou: { $titles } título, { $failed } com falha na verificação
   *[other] A busca por novos capítulos terminou: { $titles } títulos, { $failed } com falha na verificação
}
message-event-titles-failing = Estes títulos não puderam ser verificados
message-event-downloads-failed = { $count ->
    [one] Um download falhou
   *[other] { $count } downloads falharam
}
# A title with some of its new chapters.
message-webhook-title = { $title }: { $chapters }
message-webhook-title-more = { $title }: { $chapters } e mais { $count }
message-webhook-private = { $count } em categorias privadas

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = A fonte { $source } continua falhando: { $why }
message-source-no-answer = Sem resposta em { $seconds } s

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = O disco está quase cheio: { $free } livres.
message-limit-reached = O limite de { $limit } capítulos baixados pelo Mangarove foi atingido.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } não respondeu: { $why }
message-scanner-key-refused = { $server } não aceitou a chave de API
message-scanner-status = { $server } respondeu com o status { $status }
message-scanner-unexpected = { $server } não respondeu como esperado
message-scanner-unexpected-because = { $server } não respondeu como esperado: { $why }
message-scanner-no-library = { $server } não tem nenhuma biblioteca com esses nomes
