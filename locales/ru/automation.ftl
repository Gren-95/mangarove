# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = Автоматизация
automation-intro = Хранится на сервере, для всех устройств: что он делает сам.
# The two choices of many settings here.
automation-off = Выкл.
automation-on = Вкл.
# Opens the longer explanation under a setting.
automation-more = Подробнее

## Downloads

automation-downloads = Загрузки
automation-ahead = Во время чтения держать скачанными следующие главы
automation-ahead-help = Работает для тайтлов из библиотеки.
automation-clean = Удалять эти главы после прочтения
automation-keep = Оставлять
automation-delete = Удалять
automation-clean-help = Главы, скачанные вручную или добавленные в закладки, никогда не удаляются.
automation-download-new = Скачивать новые главы перед уведомлением о них
automation-download-new-help = Новые главы в категориях, выбранных в разделе «Новые главы», или во всей библиотеке. Сообщение ждёт их до получаса, затем сообщает, какие не сохранены. Очистка после прочтения касается и их.
automation-new-most = Не больше новых глав одного тайтла за проверку
automation-new-most-help = Чтобы только что перенесённый тайтл не скачал сотни глав.
automation-limit = Не больше глав, скачанных самим Mangarove
automation-no-limit = Без ограничения
automation-at-limit = Когда предел достигнут
automation-at-limit-stop = Остановиться и сообщить
automation-at-limit-oldest = Удалять самые старые прочитанные
automation-at-limit-help = Учитываются и удаляются только его собственные загрузки. Когда диск почти заполнен, он в любом случае останавливается, если видит диск (DOWNLOADS_DIR).

## Chapters

automation-chapters = Главы
automation-notes = Пропускать заметки между главами
automation-notes-only = Только заметки
automation-notes-all = Все
automation-notes-help = Главы вроде 45.5 и глава 0 часто всего лишь заметка: перерыв, задержка, тизер. Как только выходит более поздняя глава или тайтл завершён, они перестают считаться непрочитанными и пропускаются при чтении дальше. «Только заметки» пропускает короткие и названные так, а побочные истории оставляет. Ничего не отмечается прочитанным, и для каждого тайтла их можно оставить.

## Sources

automation-sources = Источники
automation-source-checks = Проверять, отвечает ли ещё каждый источник
# How often sources are asked.
automation-every-hours = { $count ->
    [1] Каждый час
    [one] Каждый { $count } час
    [few] Каждые { $count } часа
    [many] Каждые { $count } часов
   *[other] Каждые { $count } часа
}
automation-daily = Ежедневно
automation-source-checks-help = По одному источнику за раз, первая страница его списка популярного. Результат виден точкой рядом с каждым источником.

## Other sites

automation-other-sites = Другие сайты
automation-anilist = Больше о тайтлах с AniList
automation-anilist-help = Показывает оценку, рецензии и обсуждения на форуме AniList, а для связанного там тайтла его другие названия, подробности и связанные тайтлы. Другие названия также помогают находить тайтл в других источниках и замечать его дубликаты в библиотеке. При поиске тайтла его название отправляется на AniList, в другую компанию; после этого только его номер на AniList. Аккаунт не нужен.
automation-mangaupdates = Новые главы и группы с MangaUpdates
automation-mangaupdates-help = Показывает на странице тайтла самую новую главу, известную MangaUpdates, чтобы было видно, когда источник отстаёт, и какие группы его переводят. При поиске тайтла его название отправляется на MangaUpdates, в другую компанию; после этого только его номер на MangaUpdates, раз в несколько дней. Аккаунт не нужен.

## Komga and Kavita

automation-scanners = Komga и Kavita
automation-scan-after = Сканировать после загрузок
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = Если Komga или Kavita тоже читает загрузки Suwayomi, Mangarove может попросить их сканировать сразу после скачивания или удаления глав. Настраивается на сервере: { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = сканирование после следующих загрузок.
# $ago is a time such as "3 min ago".
automation-scan-last = последний запрос сканирования { $ago }.
automation-scan-now = Сканировать сейчас
automation-read-sync = Отмечать главы прочитанными и там
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = пока ничего не отправлено.
automation-read-sync-last = последняя отправка { $ago }.
automation-read-sync-waiting = { $count ->
    [one] { $count } глава ждёт.
    [few] { $count } главы ждут.
    [many] { $count } глав ждут.
   *[other] { $count } главы ждут.
}
automation-read-sync-help = Глава, прочитанная в Mangarove, отмечается прочитанной и в Komga и Kavita. Главы находятся по файлам, поэтому учитываются только скачанные как CBZ. Глава, которую сервер ещё не показывает, ждёт его следующего сканирования, не дольше недели, и пока сервер недоступен, ничего не теряется. Чтение в Komga или Kavita не меняет Mangarove.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = только что
automation-ago-minutes = { $count } мин назад
automation-ago-hours = { $count } ч назад
automation-ago-days = { $count ->
    [one] { $count } день назад
    [few] { $count } дня назад
    [many] { $count } дней назад
   *[other] { $count } дня назад
}

## New chapters: messages and notifications

automation-new-chapters = Новые главы
automation-notify = Сообщать о новых главах
automation-notify-help = Уведомлениями на устройствах, включённых ниже, и в Telegram, если он подключён. Одно сообщение за проверку, когда главы действительно открываются.
automation-categories = Только для этих категорий
automation-categories-help = Не отмечайте ни одной, чтобы получать сообщения обо всей библиотеке.
automation-quiet = Не беспокоить
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = С
automation-quiet-to = до
automation-quiet-help = Сообщения ждут до этого времени, а главы, пришедшие за это время, приходят одним сообщением. Время сервера.
automation-private = Приватные категории
automation-private-count = Только количество
automation-private-names = Называть тайтлы
automation-private-help = Без названий сообщение звучит как «1 новая глава в приватных категориях».
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = Язык сообщений
automation-language-default = По умолчанию (английский)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (не закончен)
automation-language-help = Для Telegram, уведомлений на устройствах и вебхуков: они отправляются без устройства, с которого можно взять язык.

## Notifications on this device

automation-push = Уведомления на этом устройстве
automation-push-no-key = Сервер не смог создать ключ для уведомлений. Причина в его журнале.
automation-push-looking = Проверка…
automation-push-switch-on = Включить
automation-push-test = Отправить тестовое уведомление
automation-push-help = О новых главах, как настроено выше, даже когда Mangarove закрыт. На iPhone или iPad сначала добавьте Mangarove на экран «Домой». Уведомления идут через push-сервис производителя браузера (Google, Mozilla, Apple или Microsoft), но не содержат названий: когда уведомление приходит, приложение спрашивает у Mangarove, что нового.
automation-push-devices = Устройства
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , с { $day }
automation-push-some-time = некоторого времени
automation-push-remove = Удалить
automation-push-remove-label = Удалить { $device }
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $browser } на { $system }
automation-push-device-unknown = Браузер
automation-push-unknown = Push-сервис этого браузера неизвестен Mangarove
automation-push-not-on = На этом устройстве уведомления не включены

## Telegram

automation-telegram-refused = Telegram окончательно отклонил последнее сообщение: { $why }. Возможно, бот заблокирован или его токен заменён.
automation-telegram-test = Отправить тестовое сообщение
automation-telegram-unset = Чтобы получать сообщения о новых главах, задайте на сервере TELEGRAM_BOT_TOKEN и TELEGRAM_CHAT_ID.
automation-telegram-server = Задано на сервере через TELEGRAM_BOT_TOKEN и TELEGRAM_CHAT_ID, поэтому здесь не меняется.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = Подключено: { $bot } отправляет сообщения в { $chat }.
automation-telegram-token-end = Токен, оканчивающийся на …{ $end }
automation-telegram-disconnect = Отключить
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = Создайте бота: в Telegram откройте { $botfather }, отправьте { $command } и выберите имя и имя пользователя, оканчивающееся на bot. В ответ придёт токен.
automation-telegram-step-token = Вставьте токен сюда. Он остаётся на сервере, видны только последние четыре символа.
automation-telegram-token-label = Токен бота
automation-telegram-check = Проверить
# $open is a button that opens the bot.
automation-telegram-step-start = Откройте бота и нажмите «Старт»: { $open }
automation-telegram-open = Открыть @{ $bot }
automation-telegram-group = Для группы добавьте в неё бота и отправьте туда { $code }. Код срабатывает один раз, в течение десяти минут.
automation-telegram-waiting = Ожидание нажатия «Старт»…
automation-telegram-chat-example = ID чата, например 123456789
automation-telegram-chat-label = ID чата
automation-telegram-connect = Подключить
# Why a bot could not be connected.
automation-telegram-on-server = Telegram настроен на сервере
automation-telegram-not-token = Это не похоже на токен бота. В нём есть двоеточие, например 123456:ABC-DEF…
automation-telegram-token-refused = Telegram не принял этот токен. Скопируйте его ещё раз из @BotFather.
automation-telegram-webhook = Этот бот передаёт свои сообщения другой программе (вебхуку), поэтому Mangarove не видит код. Введите вместо этого ID чата.
automation-telegram-other-reader = Сообщения этого бота читает другая программа, поэтому Mangarove не видит код. Введите вместо этого ID чата.
automation-telegram-expired = Срок кода истёк. Начните заново.
automation-telegram-not-chat = ID чата это число, например 123456789 или -1001234567890, или имя канала, например @mychannel
automation-telegram-token-first = Сначала вставьте токен бота
# $why is Telegram's answer.
automation-telegram-no-welcome = Приветственное сообщение не дошло: { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = личный чат

## Webhooks

automation-webhooks = Вебхуки
automation-webhooks-intro = Mangarove обращается к этим адресам, когда что-то происходит: для Home Assistant, ntfy, Discord, n8n и других. Каждый вызов подписан секретом вебхука; как его проверить, описано в docs/automation.md в репозитории Mangarove. Тайтлы приватных категорий только подсчитываются, как в сообщениях.
automation-webhook-test = Проверить
automation-webhook-copy-title = Скопировать секрет, которым подписываются вызовы
automation-webhook-copy = Копировать секрет
automation-webhook-remove-label = Удалить вебхук
automation-webhook-remove = Удалить
automation-webhook-local = На этом компьютере или в домашней сети: проверьте, что это нужный адрес.
automation-webhook-switch-on = Включить
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = Ошибки с { $since }. Будет ещё несколько попыток, через три дня вебхук отключится.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $day } { $mon } { $time } UTC
automation-webhook-address = Адрес
# The kind of message a webhook gets.
automation-webhook-form = Форма
automation-webhook-json = JSON (Home Assistant, n8n и другие)
# Which events call the webhook.
automation-webhook-when = Когда
automation-webhook-categories = Только тайтлы в
automation-webhook-categories-help = Не отмечайте ни одной для всей библиотеки.
automation-webhook-add = Добавить вебхук
automation-webhook-choose-event = Выберите хотя бы одно событие
automation-webhook-most = Не больше { $count } вебхуков
automation-webhook-none = Такого вебхука нет
automation-webhook-not-address = Нужен адрес, начинающийся с http:// или https://
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = Отключён после трёх дней ошибок: { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = нет ответа за 10 секунд
automation-webhook-redirect = { $status }: перенаправление на другой адрес не выполнено
automation-webhook-status = получатель ответил { $status }

## Scripts on the Automation settings

js-automation-failed = Не получилось. Попробуйте ещё раз.
js-automation-saved = Сохранено
js-automation-sent-telegram = Отправлено. Проверьте Telegram.
js-automation-push-ios = На iPhone или iPad добавьте Mangarove на экран «Домой», затем включите уведомления там.
js-automation-push-none = Этот браузер не умеет получать уведомления.
js-automation-push-blocked = Уведомления для этого сайта заблокированы. Разрешите их в настройках браузера для этого сайта, затем вернитесь.
js-automation-push-switch-off = Выключить
js-automation-push-switch-on = Включить
js-automation-push-on = Включено на этом устройстве.
js-automation-push-off = Выключено на этом устройстве.
# $why is what went wrong.
js-automation-failed-because = Не получилось: { $why }
js-automation-push-sent = Отправлено. Сейчас должно появиться.
# On the button after copying a secret.
js-automation-copied = Скопировано
js-automation-webhook-remove = Удалить этот вебхук?
js-automation-webhook-remove-yes = Удалить
js-automation-webhook-sent = Отправлено. Получатель ответил.
js-automation-webhook-failed = Не дошло: { $why }
js-automation-telegram-stop = Перестать отправлять сообщения в Telegram? Сам бот останется как есть.
js-automation-telegram-stop-yes = Остановить

## Favourites

automation-favourites-heading = Избранное
automation-favourites = Избранное
automation-favourites-help = Звёздочка для самых любимых тайтлов, отдельный ряд и фильтр для них в библиотеке и своя страница. Тайтлы остаются в своих категориях.
automation-favourite-ahead = Сколько глав держать скачанными для избранного
automation-favourite-ahead-same = Как для остальных
automation-favourite-ahead-help = Для избранного вместо числа выше, чтобы тайтлы, за которыми вы следите больше всего, всегда были готовы.
automation-favourites-only = Только об избранном
automation-favourites-only-help = Сообщения и уведомления приходят только о новых главах избранных тайтлов в выбранных категориях.
