# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove is connected. New chapters will be listed in this chat.
message-telegram-test = Mangarove can reach you here. New chapters will be listed in this chat.
# The first line of a message about new chapters.
message-telegram-heading = New chapters
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count } chapters, { $first } to { $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = and { $count } more titles: { $link }
message-telegram-updates = Updates
message-telegram-private = { $count ->
    [one] { $count } new chapter in private categories
   *[other] { $count } new chapters in private categories
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (not saved)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
    [one] { $count } new chapter
   *[other] { $count } new chapters
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = New chapters
message-push-test = Notifications work on this device.
# New chapters of titles that are only counted.
message-push-private = In private categories
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } and { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } and { $count } more

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = New chapters
message-event-download-failed = A download failed
message-event-downloads-finished = Downloads finished
message-event-check-finished = A check for new chapters finished
message-event-failing = A title or source keeps failing
message-event-read-to-end = A title was read to its end
message-event-test = Test
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove: { $event }
# The first line of a call.
message-event-test-summary = Mangarove can reach this address.
message-event-check-done = { $titles ->
    [one] The check for new chapters finished: { $titles } title, { $failed } could not be checked
   *[other] The check for new chapters finished: { $titles } titles, { $failed } could not be checked
}
message-event-titles-failing = These titles could not be checked
message-event-downloads-failed = { $count ->
    [one] A download failed
   *[other] { $count } downloads failed
}
# A title with some of its new chapters.
message-webhook-title = { $title }: { $chapters }
message-webhook-title-more = { $title }: { $chapters } and { $count } more
message-webhook-private = { $count } in private categories

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = The source { $source } keeps failing: { $why }
message-source-no-answer = No answer within { $seconds } s

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = The disk is nearly full: { $free } free.
message-limit-reached = The limit of { $limit } chapters downloaded by Mangarove is reached.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } did not answer: { $why }
message-scanner-key-refused = { $server } did not accept the API key
message-scanner-status = { $server } answered with status { $status }
message-scanner-unexpected = { $server } did not answer as expected
message-scanner-unexpected-because = { $server } did not answer as expected: { $why }
message-scanner-no-library = { $server } has no library of those names
