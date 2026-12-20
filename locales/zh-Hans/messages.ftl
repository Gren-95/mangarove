# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove 已连接。新章节将列在此聊天中。
message-telegram-test = Mangarove 可以在这里联系到你。新章节将列在此聊天中。
# The first line of a message about new chapters.
message-telegram-heading = 新章节
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count } 章，{ $first } 到 { $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = 以及另外 { $count } 部作品：{ $link }
message-telegram-updates = 更新
message-telegram-private = { $count ->
   *[other] 私密分类中有 { $count } 个新章节
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter }（未保存）

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
   *[other] { $count } 个新章节
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = 新章节
message-push-test = 本设备的通知工作正常。
# New chapters of titles that are only counted.
message-push-private = 私密分类中
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } 和 { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } 及另外 { $count } 部

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = 新章节
message-event-download-failed = 下载失败
message-event-downloads-finished = 下载完成
message-event-check-finished = 新章节检查已完成
message-event-failing = 作品或图源持续出错
message-event-read-to-end = 一部作品已读完
message-event-test = 测试
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove：{ $event }
# The first line of a call.
message-event-test-summary = Mangarove 可以访问此地址。
message-event-check-done = { $titles ->
   *[other] 新章节检查已完成：{ $titles } 部作品，{ $failed } 部无法检查
}
message-event-titles-failing = 这些作品无法检查
message-event-downloads-failed = { $count ->
    [1] 一个下载失败
   *[other] { $count } 个下载失败
}
# A title with some of its new chapters.
message-webhook-title = { $title }：{ $chapters }
message-webhook-title-more = { $title }：{ $chapters } 及另外 { $count } 章
message-webhook-private = 私密分类中 { $count } 章

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = 图源 { $source } 持续出错：{ $why }
message-source-no-answer = { $seconds } 秒内无响应

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = 磁盘快满了：剩余 { $free }。
message-limit-reached = 已达到 Mangarove 下载章节数上限（{ $limit } 章）。

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } 没有响应：{ $why }
message-scanner-key-refused = { $server } 不接受该 API 密钥
message-scanner-status = { $server } 返回了状态 { $status }
message-scanner-unexpected = { $server } 的响应不符合预期
message-scanner-unexpected-because = { $server } 的响应不符合预期：{ $why }
message-scanner-no-library = { $server } 中没有这些名称的库
