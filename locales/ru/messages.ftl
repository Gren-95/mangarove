# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove подключён. Новые главы будут появляться в этом чате.
message-telegram-test = Mangarove может писать сюда. Новые главы будут появляться в этом чате.
# The first line of a message about new chapters.
message-telegram-heading = Новые главы
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count ->
    [one] { $count } глава, с { $first } по { $last }
    [few] { $count } главы, с { $first } по { $last }
    [many] { $count } глав, с { $first } по { $last }
   *[other] { $count } главы, с { $first } по { $last }
}
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = { $count ->
    [one] и ещё { $count } тайтл: { $link }
    [few] и ещё { $count } тайтла: { $link }
    [many] и ещё { $count } тайтлов: { $link }
   *[other] и ещё { $count } тайтла: { $link }
}
message-telegram-updates = Обновления
message-telegram-private = { $count ->
    [one] { $count } новая глава в приватных категориях
    [few] { $count } новые главы в приватных категориях
    [many] { $count } новых глав в приватных категориях
   *[other] { $count } новой главы в приватных категориях
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (не скачана)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
    [one] { $count } новая глава
    [few] { $count } новые главы
    [many] { $count } новых глав
   *[other] { $count } новой главы
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = Новые главы
message-push-test = Уведомления на этом устройстве работают.
# New chapters of titles that are only counted.
message-push-private = В приватных категориях
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } и { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } и ещё { $count }

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = Новые главы
message-event-download-failed = Загрузка не удалась
message-event-downloads-finished = Загрузки завершены
message-event-check-finished = Проверка новых глав завершена
message-event-failing = Тайтл или источник постоянно выдаёт ошибки
message-event-read-to-end = Тайтл дочитан до конца
message-event-test = Проверка
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove: { $event }
# The first line of a call.
message-event-test-summary = Mangarove может достучаться до этого адреса.
message-event-check-done = { $titles ->
    [one] Проверка новых глав завершена: { $titles } тайтл, не удалось проверить: { $failed }
    [few] Проверка новых глав завершена: { $titles } тайтла, не удалось проверить: { $failed }
    [many] Проверка новых глав завершена: { $titles } тайтлов, не удалось проверить: { $failed }
   *[other] Проверка новых глав завершена: { $titles } тайтла, не удалось проверить: { $failed }
}
message-event-titles-failing = Эти тайтлы не удалось проверить
message-event-downloads-failed = { $count ->
    [1] Загрузка не удалась
    [one] Не удалась { $count } загрузка
    [few] Не удались { $count } загрузки
    [many] Не удались { $count } загрузок
   *[other] Не удались { $count } загрузки
}
# A title with some of its new chapters.
message-webhook-title = { $title }: { $chapters }
message-webhook-title-more = { $title }: { $chapters } и ещё { $count }
message-webhook-private = В приватных категориях: { $count }

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = Источник { $source } постоянно выдаёт ошибку: { $why }
message-source-no-answer = Нет ответа за { $seconds } с

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = Диск почти заполнен: свободно { $free }.
message-limit-reached = Достигнут предел в { $limit } глав, скачанных Mangarove.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } не ответил: { $why }
message-scanner-key-refused = { $server } не принял ключ API
message-scanner-status = { $server } ответил со статусом { $status }
message-scanner-unexpected = { $server } ответил не так, как ожидалось
message-scanner-unexpected-because = { $server } ответил не так, как ожидалось: { $why }
message-scanner-no-library = У { $server } нет библиотеки с такими названиями
