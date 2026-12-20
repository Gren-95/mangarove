# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = Automation
automation-intro = Kept on the server, for every device: what it does by itself.
# The two choices of many settings here.
automation-off = Off
automation-on = On
# Opens the longer explanation under a setting.
automation-more = More about this

## Downloads

automation-downloads = Downloads
automation-ahead = While reading, keep the next chapters downloaded
automation-ahead-help = Works for titles in your library.
automation-clean = Delete those chapters after reading
automation-keep = Keep
automation-delete = Delete
automation-clean-help = Chapters you downloaded yourself or bookmarked are never deleted.
automation-download-new = Download new chapters before telling about them
automation-download-new-help = New chapters in the categories chosen under New chapters, or in the whole library. A message waits up to half an hour for them, then says which are not saved. Cleaning up after reading includes them.
automation-new-most = New chapters of one title, at most, each check
automation-new-most-help = So a title that was just moved does not download hundreds of chapters.
automation-limit = Chapters Mangarove keeps downloaded by itself, at most
automation-no-limit = No limit
automation-at-limit = When that is reached
automation-at-limit-stop = Stop and say so
automation-at-limit-oldest = Remove the oldest read ones
automation-at-limit-help = Only its own downloads count and are removed. When the disk is nearly full it stops in any case, if it can see the disk (DOWNLOADS_DIR).

## Chapters

automation-chapters = Chapters
automation-notes = Leave out notes between chapters
automation-notes-only = Only notes
automation-notes-all = All of them
automation-notes-help = Chapters such as 45.5, and chapter 0, are often only a note: a break, a delay, a teaser. Once a later chapter is out, or the title is finished, they stop counting as unread and are skipped when reading on. Only notes leaves out the short ones and those named as such, and keeps side stories. Nothing is marked read, and each title can keep them.

## Sources

automation-sources = Sources
automation-source-checks = Ask each source whether it still answers
# How often sources are asked.
automation-every-hours = { $count ->
    [one] Every hour
   *[other] Every { $count } hours
}
automation-daily = Daily
automation-source-checks-help = One source at a time, for the first page of its popular list. The result shows as a dot next to each source.

## Other sites

automation-other-sites = Other sites
automation-anilist = More about titles from AniList
automation-anilist-help = Shows the score, reviews and forum threads from AniList, and for a title linked there its other names, details and related titles. Other names also help to find a title in other sources and in your library twice. When you look a title up there, its name is sent to AniList, another company; after that only its AniList number. No account is needed.
automation-mangaupdates = Newest chapters and groups from MangaUpdates
automation-mangaupdates-help = Shows on the page of a title the newest chapter MangaUpdates knows of, so you see when your source is behind, and which groups translate it. When you look a title up there, its name is sent to MangaUpdates, another company; after that only its MangaUpdates number, every few days. No account is needed.

## Komga and Kavita

automation-scanners = Komga and Kavita
automation-scan-after = Scan after downloads
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = When Komga or Kavita reads Suwayomi's downloads too, Mangarove can ask it to scan as soon as chapters are downloaded or deleted. Set it up on the server: { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = scans after the next downloads.
# $ago is a time such as "3 min ago".
automation-scan-last = last scan asked for { $ago }.
automation-scan-now = Scan now
automation-read-sync = Mark chapters read there too
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = nothing sent yet.
automation-read-sync-last = last sent { $ago }.
automation-read-sync-waiting = { $count ->
    [one] { $count } chapter waits.
   *[other] { $count } chapters wait.
}
automation-read-sync-help = A chapter you read in Mangarove is marked read in Komga and Kavita as well. They are found by their files, so only chapters downloaded as CBZ count. One that a server does not show yet waits for its next scan, a week at most, and nothing is lost while a server is away. Reading in Komga or Kavita does not change Mangarove.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = just now
automation-ago-minutes = { $count } min ago
automation-ago-hours = { $count } h ago
automation-ago-days = { $count } days ago

## New chapters: messages and notifications

automation-new-chapters = New chapters
automation-notify = Tell me about new chapters
automation-notify-help = As notifications on the devices switched on below, and in Telegram when it is connected. One message per check, once the chapters really open.
automation-categories = Only for these categories
automation-categories-help = Tick none to hear about the whole library.
automation-quiet = Do not disturb
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = From
automation-quiet-to = to
automation-quiet-help = Messages wait until then, and the chapters that came in the meantime arrive in one message. Times are the server's.
automation-private = Private categories
automation-private-count = Count only
automation-private-names = Name the titles
automation-private-help = Without names a message says "1 new chapter in private categories".
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = Language of messages
automation-language-default = Default (English)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (unfinished)
automation-language-help = For Telegram, notifications on devices and webhooks, which go out without a device to take the language from.

## Notifications on this device

automation-push = Notifications on this device
automation-push-no-key = The server could not make its key for notifications. Its log says why.
automation-push-looking = Looking…
automation-push-switch-on = Switch on
automation-push-test = Send a test notification
automation-push-help = New chapters, as set above, also when Mangarove is closed. On an iPhone or iPad, add Mangarove to the home screen first. Notifications go through the push service of your browser's maker (Google, Mozilla, Apple or Microsoft), but carry no titles: when one arrives, the app asks Mangarove what is new.
automation-push-devices = Devices
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , since { $day }
automation-push-some-time = some time
automation-push-remove = Remove
automation-push-remove-label = Remove { $device }
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $browser } on { $system }
automation-push-device-unknown = A browser
automation-push-unknown = This browser's push service is not one Mangarove knows
automation-push-not-on = This device is not switched on

## Telegram

automation-telegram-refused = Telegram refused the last message for good: { $why }. The bot may have been blocked, or its token replaced.
automation-telegram-test = Send a test message
automation-telegram-unset = Set TELEGRAM_BOT_TOKEN and TELEGRAM_CHAT_ID on the server to get messages about new chapters.
automation-telegram-server = Set on the server with TELEGRAM_BOT_TOKEN and TELEGRAM_CHAT_ID, so it cannot be changed here.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = Connected: { $bot } sends messages to { $chat }.
automation-telegram-token-end = Token ending in …{ $end }
automation-telegram-disconnect = Disconnect
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = Make a bot: in Telegram, open { $botfather }, send { $command }, and choose a name and a user name ending in bot. It answers with a token.
automation-telegram-step-token = Paste the token here. It stays on the server, and only its last four characters are shown.
automation-telegram-token-label = Bot token
automation-telegram-check = Check
# $open is a button that opens the bot.
automation-telegram-step-start = Open the bot and press Start: { $open }
automation-telegram-open = Open @{ $bot }
automation-telegram-group = For a group, add the bot to it and send { $code } there. The code works once, for ten minutes.
automation-telegram-waiting = Waiting for you to press Start…
automation-telegram-chat-example = Chat ID, such as 123456789
automation-telegram-chat-label = Chat ID
automation-telegram-connect = Connect
# Why a bot could not be connected.
automation-telegram-on-server = Telegram is set up on the server
automation-telegram-not-token = This does not look like a bot token. It has a colon in it, such as 123456:ABC-DEF…
automation-telegram-token-refused = Telegram did not accept this token. Copy it again from @BotFather.
automation-telegram-webhook = This bot hands its messages to another program (a webhook), so Mangarove cannot see the code. Type the chat ID instead.
automation-telegram-other-reader = Another program reads this bot's messages, so Mangarove cannot see the code. Type the chat ID instead.
automation-telegram-expired = The code expired. Start again.
automation-telegram-not-chat = A chat ID is a number, such as 123456789 or -1001234567890, or a channel name such as @mychannel
automation-telegram-token-first = Paste the bot's token first
# $why is Telegram's answer.
automation-telegram-no-welcome = The welcome message did not arrive: { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = your chat

## Webhooks

automation-webhooks = Webhooks
automation-webhooks-intro = Mangarove calls these addresses when something happens: for Home Assistant, ntfy, Discord, n8n and others. Each call is signed with the webhook's secret; docs/automation.md in Mangarove's repository shows how to check it. Titles of private categories are only counted, as in messages.
automation-webhook-test = Test
automation-webhook-copy-title = Copy the secret that signs its calls
automation-webhook-copy = Copy secret
automation-webhook-remove-label = Remove webhook
automation-webhook-remove = Remove
automation-webhook-local = On this machine or your own network: check that this is the address you mean.
automation-webhook-switch-on = Switch on
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = Failing since { $since }. It is tried again a few times, and switched off after three days.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $day } { $mon } { $time } UTC
automation-webhook-address = Address
# The kind of message a webhook gets.
automation-webhook-form = Form
automation-webhook-json = JSON (Home Assistant, n8n and others)
# Which events call the webhook.
automation-webhook-when = When
automation-webhook-categories = Only titles in
automation-webhook-categories-help = Tick none for the whole library.
automation-webhook-add = Add webhook
automation-webhook-choose-event = Choose at least one event
automation-webhook-most = At most { $count } webhooks
automation-webhook-none = No such webhook
automation-webhook-not-address = Use an address that starts with http:// or https://
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = Switched off after failing for three days: { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = no answer within 10 seconds
automation-webhook-redirect = { $status }: a redirect to another address was not followed
automation-webhook-status = the receiver answered { $status }

## Scripts on the Automation settings

js-automation-failed = That did not work. Please try again.
js-automation-saved = Saved
js-automation-sent-telegram = Sent. Check Telegram.
js-automation-push-ios = On an iPhone or iPad, add Mangarove to the home screen, then switch notifications on there.
js-automation-push-none = This browser cannot get notifications.
js-automation-push-blocked = Notifications are blocked for this site. Allow them in the browser's settings for this site, then come back.
js-automation-push-switch-off = Switch off
js-automation-push-switch-on = Switch on
js-automation-push-on = On for this device.
js-automation-push-off = Off for this device.
# $why is what went wrong.
js-automation-failed-because = That did not work: { $why }
js-automation-push-sent = Sent. It should show in a moment.
# On the button after copying a secret.
js-automation-copied = Copied
js-automation-webhook-remove = Remove this webhook?
js-automation-webhook-remove-yes = Remove
js-automation-webhook-sent = Sent. The receiver answered.
js-automation-webhook-failed = It did not arrive: { $why }
js-automation-telegram-stop = Stop sending messages to Telegram? The bot itself stays as it is.
js-automation-telegram-stop-yes = Stop

## Favourites

automation-favourites-heading = Favourites
automation-favourites = Favourites
automation-favourites-help = A star on titles you like most, a row and a filter for them in the library, and their own page. Titles stay in their categories.
automation-favourite-ahead = Chapters to keep downloaded for favourites
automation-favourite-ahead-same = As for others
automation-favourite-ahead-help = For favourites in place of the number above, so the titles you follow most are always ready.
automation-favourites-only = Only about favourites
automation-favourites-only-help = Messages and notifications tell only about new chapters of favourites, in the chosen categories.
