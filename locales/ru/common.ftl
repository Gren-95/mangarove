# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $day } { $month }
# 1 Dec
date-day-mon = { $day } { $mon }
# 1 Dec, 14:05
date-day-mon-time = { $day } { $mon }, { $time }
# Tue 1 Dec
date-wd-day-mon = { $wd }, { $day } { $mon }
# 1 December 2026
date-day-month-year = { $day } { $month } { $year } г.
# 1 Dec 2026
date-day-mon-year = { $day } { $mon } { $year } г.
# December 2026. $month_alone is the month's name standing alone (month-alone-N), for languages
# where it differs from the name after a day.
date-month-year = { $month_alone } { $year } г.
# Tuesday, 1 December
date-weekday-day-month = { $weekday }, { $day } { $month }

month-1 = января
month-2 = февраля
month-3 = марта
month-4 = апреля
month-5 = мая
month-6 = июня
month-7 = июля
month-8 = августа
month-9 = сентября
month-10 = октября
month-11 = ноября
month-12 = декабря
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = Январь
month-alone-2 = Февраль
month-alone-3 = Март
month-alone-4 = Апрель
month-alone-5 = Май
month-alone-6 = Июнь
month-alone-7 = Июль
month-alone-8 = Август
month-alone-9 = Сентябрь
month-alone-10 = Октябрь
month-alone-11 = Ноябрь
month-alone-12 = Декабрь
month-short-1 = янв.
month-short-2 = февр.
month-short-3 = мар.
month-short-4 = апр.
month-short-5 = мая
month-short-6 = июн.
month-short-7 = июл.
month-short-8 = авг.
month-short-9 = сент.
month-short-10 = окт.
month-short-11 = нояб.
month-short-12 = дек.

# Monday is 1.
weekday-1 = понедельник
weekday-2 = вторник
weekday-3 = среда
weekday-4 = четверг
weekday-5 = пятница
weekday-6 = суббота
weekday-7 = воскресенье
weekday-short-1 = пн
weekday-short-2 = вт
weekday-short-3 = ср
weekday-short-4 = чт
weekday-short-5 = пт
weekday-short-6 = сб
weekday-short-7 = вс

## Words shared by many pages

common-library = Библиотека
common-settings = Настройки
common-to-top = Наверх
common-about = О программе
common-signed-in = Вход выполнен: { $user }.
common-sign-out = Выйти
common-cancel = Отмена
common-ok = ОК
common-show = Показать
common-close = Закрыть
common-try-again = Повторить
common-go-to-library = В библиотеку
common-titles = { $count ->
    [one] { $count } тайтл
    [few] { $count } тайтла
    [many] { $count } тайтлов
   *[other] { $count } тайтла
}
common-minutes = { $count ->
    [one] { $count } минута
    [few] { $count } минуты
    [many] { $count } минут
   *[other] { $count } минуты
}
common-hours = { $count ->
    [one] { $count } час
    [few] { $count } часа
    [many] { $count } часов
   *[other] { $count } часа
}
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
# Short, to fit the band on a small cover.
common-unread = { $count } непрочит.

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = К содержимому
# Names the menu for screen readers.
common-nav-main = Главное меню
common-show-categories = Показать категории
common-show-categories-title = Показать или скрыть категории
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = В очереди: { $waiting }, с ошибкой: { $failed }
common-downloads-failed = С ошибкой: { $count }
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = Ещё

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = Обзор
place-updates = Обновления
place-history = История
place-bookmarks = Закладки
place-downloads = Загрузки
place-device = На этом устройстве
place-device-short = Устройство
place-calendar = Календарь
place-stats = Статистика
place-favourites = Избранное

## Private categories and blurred covers, switched in the menu

common-hide-private = Скрыть приватные
common-hide-private-title = Снова убрать приватные категории с глаз
common-show-private = Показать приватные
common-show-private-title = Показать приватные категории
common-blur-switch = Размыть обложки
common-blur-switch-title = Размыть все обложки или снова показать их
# The dialog that shows private categories: for how long.
common-show-private-for = На время
common-show-private-visit = До конца визита
# A title from a private category, opened while those are out of sight.
common-out-of-sight = Скрыто
common-out-of-sight-text = Этот тайтл в приватной категории. Чтобы открыть его, покажите приватные категории.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = Mangarove может пользоваться любой, кто откроет этот адрес.
common-open-warning = { $first } Для собственного входа задайте AUTH_USER и AUTH_PASSWORD_HASH или поставьте перед ним прокси, который спрашивает логин. Как это сделать, описано в docs/reverse-proxy.md в репозитории Mangarove.
common-open-warning-ok = Понятно

## Filter menus. $menu is the name of the menu.

common-filters = Фильтры
common-filters-clear = Сбросить фильтры
common-filter-any = Все
common-filter-only = Только
common-filter-hide = Скрыть
common-filter-show = Показать
common-filter-hidden = { $name }: скрыто
common-filter-remove = Убрать фильтр: { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = По умолчанию
common-filter-descending = { $name }, по убыванию
common-filter-ascending = { $name }, по возрастанию

## Keys, as About and the reader list them

common-key-right = Стрелка вправо
common-key-left = Стрелка влево
common-key-down = Стрелка вниз
common-key-up = Стрелка вверх
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } или { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - и +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = Поиск по библиотеке
common-shortcut-next = Следующая глава
common-shortcut-previous = Предыдущая глава
common-shortcut-scroll = Автопрокрутка или стоп
common-shortcut-speed = Медленнее и быстрее во время прокрутки
common-shortcut-leave = Выйти из читалки
common-letters-off = Клавиши с одной буквой или знаком отключены в настройках. Стрелки, Пробел, Page Up, Page Down и Esc по-прежнему работают.

## About, in Settings

common-about-text = Быстрая веб-читалка для библиотеки Suwayomi.
common-about-keyboard = Клавиатура
common-about-website = Сайт
# What changed in this version.
common-about-new = Что нового
common-about-source = Исходный код
common-about-report = Сообщить о проблеме
common-about-donate = Поддержать Mangarove
common-about-license = Свободная программа под лицензией GPL-3.0.
# In place of Suwayomi's version.
common-about-not-answering = Не отвечает
common-about-untested = Mangarove проверен со сборками Suwayomi от { $oldest } до { $newest }, но не с { $version }. Почти всё должно работать; если что-то не так, сообщите, пожалуйста.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi не понял: { $fields }. Его API изменился; сообщите об этом, пожалуйста.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = Ещё не проверялся
common-dot-answering = Отвечает
common-dot-slow = Отвечает медленно
common-dot-unsure = Один раз не ответил
common-dot-failing = Не отвечает
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, за { $seconds } с
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }: { $error }
common-dot-checked = { $state }. Проверено { $date }

## Pages that did not load

common-failure-title = Страница не загрузилась
common-failure-unreachable = Mangarove не может связаться с Suwayomi
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove получает всё через Suwayomi, но по адресу { $address } ответа нет. Обычно причина такая:
common-failure-down-starting = Suwayomi не запущен или ещё запускается: это может занять минуту.
common-failure-down-address = SUWAYOMI_URL указывает не туда. Внутри контейнера localhost означает сам контейнер: нужно имя или адрес контейнера Suwayomi.
common-failure-down-login = Suwayomi требует логин: задайте SUWAYOMI_AUTH, SUWAYOMI_USER и SUWAYOMI_PASSWORD.

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi не ответил
common-why-down-advice = Mangarove получает всё через Suwayomi, а он, возможно, перезапускается. Повторите через минуту.
common-why-login = Suwayomi отклонил вход
common-why-login-advice = Suwayomi требует логин и не принял тот, что есть у Mangarove. Проверьте SUWAYOMI_AUTH, SUWAYOMI_USER и SUWAYOMI_PASSWORD на сервере, затем перезапустите Mangarove.
common-why-unknown = Этой главы больше нет
common-why-unknown-advice = Список глав этого тайтла изменился с тех пор, как появилась эта ссылка. Откройте тайтл, чтобы снова найти главу.
common-why-gone = Глава пропала у источника
common-why-gone-advice = Источник удалил её или изменил номер. Обычно после обновления списка глав она находится снова, под новым номером.
common-why-source = У источника неполадка
common-why-source-advice = Попробуйте позже или перенесите тайтл в другой источник.
common-said-uninstalled = Его расширение больше не установлено. Установите его снова или перенесите тайтл в другой источник.
common-said-slow = Сайт слишком долго не отвечал.
common-said-busy = Сайт просит подождать: слишком много обращений за короткое время.
common-said-blocked = Сайт отклонил обращение, часто это проверка на робота.
common-said-login = Сайт просит войти. Это делается в настройках источника.
common-said-gone = На сайте этого больше нет.
common-said-broken = На самом сайте сейчас сбой.
common-said-unreachable = Сайт не найден или недоступен. Возможно, он не работает или переехал.
common-said-empty = У источника нет глав этого тайтла.
common-said-changed = Сайт изменился, и расширение не может его прочитать. Обычно помогает обновление расширения.
common-said-unclear = В источнике что-то пошло не так.
common-said-details = Технические подробности

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = Новые главы

## Texts for scripts

js-common-ok = ОК
js-common-cancel = Отмена
js-common-failed = Не получилось. Попробуйте ещё раз.
js-common-pin-wrong = Неверный PIN.
js-common-pin-too-many = Слишком много неверных попыток. Подождите несколько минут.
# Under a search field: the searches made before on this device.
js-common-recent = Недавние запросы
js-common-recent-clear = Очистить
js-common-recent-remove = Удалить { $search } из недавних запросов

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = Библиотека манги

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = Вход
common-login-user = Имя
common-login-password = Пароль
common-login-button = Войти
common-login-wrong = Имя и пароль не совпадают.
common-login-resting = { $minutes ->
    [one] Слишком много попыток. Повторите через { $minutes } минуту.
    [few] Слишком много попыток. Повторите через { $minutes } минуты.
    [many] Слишком много попыток. Повторите через { $minutes } минут.
   *[other] Слишком много попыток. Повторите через { $minutes } минуты.
}
# The form was sent from another site.
common-login-elsewhere = Войдите со страницы самого Mangarove.
common-login-failed = Вход не удался: сервер не смог сохранить сессию. Подробности в его журнале.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = Сначала войдите.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = Войти через { $provider }
common-login-oidc-down = { $provider } не отвечает, поэтому вход через него сейчас не работает. Повторите позже.
common-login-oidc-refused = { $provider } не пустил вас, или вход был прерван.
common-login-oidc-stale = Этот вход начат в другом месте или слишком давно. Начните его заново здесь.
common-login-oidc-token = { $provider } ответил, но его ответ не прошёл проверку. Причина в журнале сервера.
common-login-oidc-group = Вход там выполнен, но вы не состоите в группе, которой разрешён Mangarove.
# On the login page after signing out.
common-login-signed-out = Вы вышли.
common-updates-fresh = { $count ->
    [one] Новые главы у { $count } произведения
   *[many] Новые главы у { $count } произведений
}
common-find = Искать везде
common-find-what = Произведения, страницы и настройки
js-common-find-sources = Искать «{ $text }» во всех источниках
