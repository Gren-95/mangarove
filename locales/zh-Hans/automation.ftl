# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = 自动化
automation-intro = 保存在服务器上，对所有设备生效：服务器自动执行的操作。
# The two choices of many settings here.
automation-off = 关闭
automation-on = 开启
# Opens the longer explanation under a setting.
automation-more = 了解更多

## Downloads

automation-downloads = 下载
automation-ahead = 阅读时，保持接下来的章节已下载
automation-ahead-help = 适用于书库中的作品。
automation-clean = 读完后删除这些章节
automation-keep = 保留
automation-delete = 删除
automation-clean-help = 你自己下载或加了书签的章节永远不会被删除。
automation-download-new = 先下载新章节，再发送通知
automation-download-new-help = 指“新章节”中所选分类的新章节，或整个书库的新章节。消息最多等待半小时，然后说明哪些章节未保存。读完后的清理也包括这些章节。
automation-new-most = 每次检查时单部作品最多下载的新章节数
automation-new-most-help = 这样刚迁移过的作品就不会一下子下载几百个章节。
automation-limit = Mangarove 自动下载并保留的章节数上限
automation-no-limit = 无上限
automation-at-limit = 达到上限时
automation-at-limit-stop = 停止并提示
automation-at-limit-oldest = 删除最早的已读章节
automation-at-limit-help = 只计算和删除它自己下载的章节。如果它能看到磁盘（DOWNLOADS_DIR），磁盘快满时无论如何都会停止。

## Chapters

automation-chapters = 章节
automation-notes = 省略章节间的公告
automation-notes-only = 仅公告
automation-notes-all = 全部
automation-notes-help = 像 45.5 这样的章节以及第 0 章，往往只是一条公告：休刊、延期或预告。一旦后面的章节已发布，或作品已完结，它们就不再算作未读，接着阅读时也会被跳过。“仅公告”只省略较短的和标明为公告的章节，保留番外。不会将任何章节标为已读，每部作品也可以选择保留它们。

## Sources

automation-sources = 图源
automation-source-checks = 检查每个图源是否仍有响应
# How often sources are asked.
automation-every-hours = { $count ->
    [1] 每小时
   *[other] 每 { $count } 小时
}
automation-daily = 每天
automation-source-checks-help = 每次检查一个图源，读取其热门列表的第一页。结果会以圆点显示在每个图源旁边。

## Other sites

automation-other-sites = 其他网站
automation-anilist = 来自 AniList 的作品详情
automation-anilist-help = 显示 AniList 上的评分、评论和论坛帖子；对于已在那里关联的作品，还会显示其别名、详情和相关作品。别名也有助于在其他图源中查找作品，以及发现书库中的重复作品。当你在那里查找一部作品时，它的名称会发送给另一家公司 AniList；之后只发送它的 AniList 编号。无需账号。
automation-mangaupdates = 来自 MangaUpdates 的最新章节和翻译组
automation-mangaupdates-help = 在作品页上显示 MangaUpdates 所知的最新章节，让你知道自己的图源是否落后，以及哪些翻译组在翻译它。当你在那里查找一部作品时，它的名称会发送给另一家公司 MangaUpdates；之后每隔几天只发送它的 MangaUpdates 编号。无需账号。

## Komga and Kavita

automation-scanners = Komga 和 Kavita
automation-scan-after = 下载后扫描
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = 如果 Komga 或 Kavita 也读取 Suwayomi 的下载内容，Mangarove 可以在章节下载或删除后立即让它扫描。请在服务器上进行设置：{ $link }。
# After the name of a server, such as "Komga: ".
automation-scan-none = 下次下载后扫描。
# $ago is a time such as "3 min ago".
automation-scan-last = 上次请求扫描：{ $ago }。
automation-scan-now = 立即扫描
automation-read-sync = 也在那里标为已读
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = 尚未发送任何内容。
automation-read-sync-last = 上次发送：{ $ago }。
automation-read-sync-waiting = { $count ->
   *[other] { $count } 章等待中。
}
automation-read-sync-help = 你在 Mangarove 中读过的章节，也会在 Komga 和 Kavita 中标为已读。它们通过文件匹配，所以只计算以 CBZ 格式下载的章节。服务器尚未显示的章节会等待它的下一次扫描，最多一周；服务器离线期间也不会丢失任何内容。在 Komga 或 Kavita 中阅读不会改变 Mangarove。

# When a scan was asked for, or chapters were last sent.
automation-ago-now = 刚刚
automation-ago-minutes = { $count } 分钟前
automation-ago-hours = { $count } 小时前
automation-ago-days = { $count } 天前

## New chapters: messages and notifications

automation-new-chapters = 新章节
automation-notify = 通知我新章节
automation-notify-help = 以通知形式发送到下面已开启的设备，如果已连接 Telegram 也会发送到那里。每次检查一条消息，在章节真正可以打开后发送。
automation-categories = 仅限这些分类
automation-categories-help = 都不勾选则通知整个书库的新章节。
automation-quiet = 勿扰时段
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = 从
automation-quiet-to = 到
automation-quiet-help = 消息会等到勿扰时段结束，期间到来的章节会合并成一条消息。时间以服务器为准。
automation-private = 私密分类
automation-private-count = 仅计数
automation-private-names = 列出作品名称
automation-private-help = 不列名称时，消息会显示“私密分类中有 1 个新章节”。
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = 消息语言
automation-language-default = 默认（English）
# A language whose translation is not finished yet.
automation-language-unfinished = { $name }（未完成）
automation-language-help = 用于 Telegram、设备通知和 Webhook，它们发送时没有设备可以提供语言。

## Notifications on this device

automation-push = 本设备的通知
automation-push-no-key = 服务器无法生成通知密钥。它的日志中有原因。
automation-push-looking = 检查中…
automation-push-switch-on = 开启
automation-push-test = 发送测试通知
automation-push-help = 按上面的设置通知新章节，Mangarove 关闭时也会通知。在 iPhone 或 iPad 上，请先将 Mangarove 添加到主屏幕。通知会经过你的浏览器厂商（Google、Mozilla、Apple 或 Microsoft）的推送服务，但不包含作品名称：通知到达时，应用会向 Mangarove 查询有什么新内容。
automation-push-devices = 设备
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = ，自 { $day } 起
automation-push-some-time = 某个时间
automation-push-remove = 移除
automation-push-remove-label = 移除 { $device }
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $system } 上的 { $browser }
automation-push-device-unknown = 某个浏览器
automation-push-unknown = Mangarove 不认识此浏览器的推送服务
automation-push-not-on = 本设备未开启

## Telegram

automation-telegram-refused = Telegram 永久拒绝了上一条消息：{ $why }。机器人可能已被屏蔽，或其令牌已更换。
automation-telegram-test = 发送测试消息
automation-telegram-unset = 在服务器上设置 TELEGRAM_BOT_TOKEN 和 TELEGRAM_CHAT_ID 即可接收新章节消息。
automation-telegram-server = 已在服务器上通过 TELEGRAM_BOT_TOKEN 和 TELEGRAM_CHAT_ID 设置，因此无法在这里修改。
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = 已连接：{ $bot } 会向 { $chat } 发送消息。
automation-telegram-token-end = 令牌末尾为 …{ $end }
automation-telegram-disconnect = 断开连接
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = 创建机器人：在 Telegram 中打开 { $botfather }，发送 { $command }，然后选择一个名称和一个以 bot 结尾的用户名。它会回复一个令牌。
automation-telegram-step-token = 将令牌粘贴到这里。它保存在服务器上，只显示最后四个字符。
automation-telegram-token-label = 机器人令牌
automation-telegram-check = 检查
# $open is a button that opens the bot.
automation-telegram-step-start = 打开机器人并点“Start”：{ $open }
automation-telegram-open = 打开 @{ $bot }
automation-telegram-group = 如果是群组，请将机器人加入群组，并在群里发送 { $code }。此代码只能使用一次，十分钟内有效。
automation-telegram-waiting = 等待你点“Start”…
automation-telegram-chat-example = 聊天 ID，例如 123456789
automation-telegram-chat-label = 聊天 ID
automation-telegram-connect = 连接
# Why a bot could not be connected.
automation-telegram-on-server = Telegram 已在服务器上设置
automation-telegram-not-token = 这看起来不像机器人令牌。令牌中有一个冒号，例如 123456:ABC-DEF…
automation-telegram-token-refused = Telegram 不接受此令牌。请从 @BotFather 重新复制。
automation-telegram-webhook = 此机器人将消息转交给另一个程序（Webhook），所以 Mangarove 看不到代码。请改为输入聊天 ID。
automation-telegram-other-reader = 另一个程序在读取此机器人的消息，所以 Mangarove 看不到代码。请改为输入聊天 ID。
automation-telegram-expired = 代码已过期。请重新开始。
automation-telegram-not-chat = 聊天 ID 是一个数字，例如 123456789 或 -1001234567890，或者是频道名称，例如 @mychannel
automation-telegram-token-first = 请先粘贴机器人令牌
# $why is Telegram's answer.
automation-telegram-no-welcome = 欢迎消息未送达：{ $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = 你的聊天

## Webhooks

automation-webhooks = Webhook
automation-webhooks-intro = 发生事件时，Mangarove 会调用这些地址：适用于 Home Assistant、ntfy、Discord、n8n 等。每次调用都用该 Webhook 的密钥签名；Mangarove 仓库中的 docs/automation.md 说明了如何校验。和消息一样，私密分类中的作品只计数。
automation-webhook-test = 测试
automation-webhook-copy-title = 复制用于签名调用的密钥
automation-webhook-copy = 复制密钥
automation-webhook-remove-label = 移除 Webhook
automation-webhook-remove = 移除
automation-webhook-local = 位于本机或你自己的网络中：请确认这是你想要的地址。
automation-webhook-switch-on = 开启
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = 自 { $since } 起一直失败。会再重试几次，三天后自动关闭。
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $mon }{ $day }日 { $time } UTC
automation-webhook-address = 地址
# The kind of message a webhook gets.
automation-webhook-form = 表单
automation-webhook-json = JSON（Home Assistant、n8n 等）
# Which events call the webhook.
automation-webhook-when = 触发事件
automation-webhook-categories = 仅限以下分类中的作品
automation-webhook-categories-help = 都不勾选则适用于整个书库。
automation-webhook-add = 添加 Webhook
automation-webhook-choose-event = 请至少选择一个事件
automation-webhook-most = 最多 { $count } 个 Webhook
automation-webhook-none = 没有这个 Webhook
automation-webhook-not-address = 请使用以 http:// 或 https:// 开头的地址
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = 连续失败三天后已关闭：{ $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = 10 秒内无响应
automation-webhook-redirect = { $status }：未跟随到其他地址的重定向
automation-webhook-status = 接收方返回了 { $status }

## Scripts on the Automation settings

js-automation-failed = 操作失败，请重试。
js-automation-saved = 已保存
js-automation-sent-telegram = 已发送。请查看 Telegram。
js-automation-push-ios = 在 iPhone 或 iPad 上，请将 Mangarove 添加到主屏幕，然后在那里开启通知。
js-automation-push-none = 此浏览器无法接收通知。
js-automation-push-blocked = 此网站的通知已被屏蔽。请在浏览器中为此网站允许通知，然后回来。
js-automation-push-switch-off = 关闭
js-automation-push-switch-on = 开启
js-automation-push-on = 本设备已开启。
js-automation-push-off = 本设备已关闭。
# $why is what went wrong.
js-automation-failed-because = 操作失败：{ $why }
js-automation-push-sent = 已发送，稍后就会显示。
# On the button after copying a secret.
js-automation-copied = 已复制
js-automation-webhook-remove = 移除此 Webhook？
js-automation-webhook-remove-yes = 移除
js-automation-webhook-sent = 已发送。接收方已响应。
js-automation-webhook-failed = 未送达：{ $why }
js-automation-telegram-stop = 停止向 Telegram 发送消息？机器人本身保持不变。
js-automation-telegram-stop-yes = 停止

## Favourites

automation-favourites-heading = 最爱
automation-favourites = 最爱
automation-favourites-help = 给你最喜欢的作品加上星标，在书库中为它们提供单独的一行和筛选，还有专属页面。作品仍留在原来的分类中。
automation-favourite-ahead = 最爱作品保持已下载的章节数
automation-favourite-ahead-same = 与其他作品相同
automation-favourite-ahead-help = 对最爱作品用这个数值代替上面的数值，让你最常追的作品随时可读。
automation-favourites-only = 只通知最爱
automation-favourites-only-help = 消息和通知只告知所选分类中最爱作品的新章节。
