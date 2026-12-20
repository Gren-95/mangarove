# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangaroveに接続しました。新しい話はこのチャットでお知らせします。
message-telegram-test = Mangaroveからここに届いています。新しい話はこのチャットでお知らせします。
# The first line of a message about new chapters.
message-telegram-heading = 新しい話
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count }話、{ $first }〜{ $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = ほか{ $count }作品：{ $link }
message-telegram-updates = 更新
message-telegram-private = { $count ->
   *[other] 非公開カテゴリに新しい話が{ $count }話
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter }（未保存）

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
   *[other] 新しい話が{ $count }話
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = 新しい話
message-push-test = この端末で通知が届きます。
# New chapters of titles that are only counted.
message-push-private = 非公開カテゴリ
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles }、{ $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles }ほか{ $count }件

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = 新しい話
message-event-download-failed = ダウンロードに失敗
message-event-downloads-finished = ダウンロード完了
message-event-check-finished = 新しい話のチェック完了
message-event-failing = 作品またはソースで失敗が続いている
message-event-read-to-end = 作品を最後まで読んだ
message-event-test = テスト
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove：{ $event }
# The first line of a call.
message-event-test-summary = Mangaroveからこのアドレスに届いています。
message-event-check-done = { $titles ->
   *[other] 新しい話のチェックが完了しました：{ $titles }作品、チェックできなかったもの{ $failed }件
}
message-event-titles-failing = チェックできなかった作品
message-event-downloads-failed = { $count ->
    [1] ダウンロードに失敗しました
   *[other] { $count }件のダウンロードに失敗しました
}
# A title with some of its new chapters.
message-webhook-title = { $title }：{ $chapters }
message-webhook-title-more = { $title }：{ $chapters }ほか{ $count }件
message-webhook-private = 非公開カテゴリに{ $count }件

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = ソース「{ $source }」で失敗が続いています：{ $why }
message-source-no-answer = { $seconds }秒以内に応答がありません

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = ディスクの空きがほとんどありません（残り{ $free }）。
message-limit-reached = Mangaroveでダウンロードできる上限の{ $limit }話に達しました。

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server }から応答がありません：{ $why }
message-scanner-key-refused = { $server }でAPIキーが受け付けられませんでした
message-scanner-status = { $server }がステータス{ $status }を返しました
message-scanner-unexpected = { $server }から想定外の応答がありました
message-scanner-unexpected-because = { $server }から想定外の応答がありました：{ $why }
message-scanner-no-library = { $server }にその名前のライブラリがありません
