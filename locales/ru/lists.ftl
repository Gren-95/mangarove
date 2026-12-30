# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = Обновления
lists-updates-none-unread = Здесь нет непрочитанных глав.
lists-updates-none = Новых глав пока нет. Нажмите «Проверить», чтобы поискать.
lists-show-older = Показать старые
lists-unread-only = Только непрочитанные
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (прочитано)
# After the chapters shown of a title: how many more there are.
lists-more = ещё { $count }
lists-titles = { $count ->
    [one] { $count } тайтл
    [few] { $count } тайтла
    [many] { $count } тайтлов
   *[other] { $count } тайтла
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first } … { $last }
lists-all-chapters = { $count ->
    [one] Все { $count } глава
    [few] Все { $count } главы
    [many] Все { $count } глав
   *[other] Все { $count } главы
}
lists-read = Читать
lists-read-again = Перечитать
# Headings of the days in Updates and History.
lists-today = Сегодня
lists-yesterday = Вчера

## Checking for new chapters, at the top of Updates

lists-checking = Проверка: { $finished } из { $total }
lists-stuck = Нет прогресса уже { $time }: ждём { $title } ({ $source }).
lists-stuck-unknown = Нет прогресса уже { $time }.
lists-stuck-hint = Источник, который не отвечает, задерживает остальные свои тайтлы, а Suwayomi не сдаётся. Остановите проверку; если повторится, перезапустите Suwayomi.
# $date is like "1 Dec, 14:05".
lists-last-checked = Последняя проверка: { $date }
lists-not-checked = Ещё не проверялось
lists-check-now = Проверить
lists-check-stop = Стоп
lists-failed = { $count ->
    [one] Не удалось проверить { $count } тайтл
    [few] Не удалось проверить { $count } тайтла
    [many] Не удалось проверить { $count } тайтлов
   *[other] Не удалось проверить { $count } тайтла
}
lists-failed-move-all = Перенести все
lists-failed-move = Перенести

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = Что проверяется и как часто
# Next to the heading above, after a dot.
lists-checked-never = само не проверяется
lists-checked-every = { $hours ->
    [one] каждый { $hours } час
    [few] каждые { $hours } часа
    [many] каждые { $hours } часов
   *[other] каждые { $hours } часа
}
# $date is like "1 Dec, 14:05".
lists-checked-every-next = { $hours ->
    [one] каждый { $hours } час, следующая проверка около { $date }
    [few] каждые { $hours } часа, следующая проверка около { $date }
    [many] каждые { $hours } часов, следующая проверка около { $date }
   *[other] каждые { $hours } часа, следующая проверка около { $date }
}
lists-checked-in-suwayomi = Это настройки Suwayomi, поэтому они действуют и там.
lists-check-by-itself = Проверять автоматически
# Choices for how often Suwayomi checks.
lists-check-never = Никогда
lists-check-daily = Ежедневно
lists-check-weekly = Еженедельно
lists-check-every = { $hours ->
    [one] Каждый { $hours } час
    [few] Каждые { $hours } часа
    [many] Каждые { $hours } часов
   *[other] Каждые { $hours } часа
}
lists-leave-out = Пропускать тайтлы, которые
lists-leave-out-completed = Завершены
lists-leave-out-not-started = Не начаты
lists-leave-out-unread = Ещё с непрочитанными главами
lists-categories = Категории
# A button next to each category.
lists-check-category = Проверить
lists-check-only = Проверить сейчас только «{ $category }»
lists-skipped = Пропущены при последней проверке
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = в категории «{ $category }», которая не проверяется
lists-skipped-completed = завершён
lists-skipped-not-started = не начат
lists-skipped-unread = есть непрочитанные главы
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = Не в библиотеке
lists-skipped-by-suwayomi = Пропущен Suwayomi

## History and Bookmarks

lists-history = История
lists-history-none = Здесь появятся прочитанные главы.
lists-continue = Продолжить: { $title }
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, страница { $page }
lists-bookmarks = Закладки
lists-bookmarks-none = Добавьте главу в закладки из её меню или из читалки, и она появится здесь.

## Scripts on these pages

js-lists-failed = Не получилось. Попробуйте ещё раз.

## Statistics

stats-title = Статистика
# Under the big numbers at the top; $count is that number.
stats-this-week = { $count ->
    [one] глава за неделю
    [few] главы за неделю
    [many] глав за неделю
   *[other] главы за неделю
}
stats-this-month = за месяц
stats-last-week = { $count } на прошлой неделе
stats-last-month = { $count } в прошлом месяце
stats-total = прочитано всего
stats-finished = { $count ->
    [one] тайтл дочитан
    [few] тайтла дочитано
    [many] тайтлов дочитано
   *[other] тайтла дочитано
}
stats-streak = { $count ->
    [one] Чтение { $count } день подряд.
    [few] Чтение { $count } дня подряд.
    [many] Чтение { $count } дней подряд.
   *[other] Чтение { $count } дня подряд.
}
stats-chart-days = { $days ->
    [one] Главы по дням, последний { $days } день
    [few] Главы по дням, последние { $days } дня
    [many] Главы по дням, последние { $days } дней
   *[other] Главы по дням, последние { $days } дня
}
stats-chart-weeks = { $weeks ->
    [one] Главы по неделям, последняя { $weeks } неделя
    [few] Главы по неделям, последние { $weeks } недели
    [many] Главы по неделям, последние { $weeks } недель
   *[other] Главы по неделям, последние { $weeks } недели
}
stats-chart-months = { $months ->
    [one] Главы по месяцам, последний { $months } месяц
    [few] Главы по месяцам, последние { $months } месяца
    [many] Главы по месяцам, последние { $months } месяцев
   *[other] Главы по месяцам, последние { $months } месяца
}
stats-group-by = Группировать
stats-by-day = День
stats-by-week = Неделя
stats-by-month = Месяц
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }: { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = Неделя с { $date }: { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
}
# $from and $to are like "14:00".
stats-bar-hour = С { $from } до { $to }: { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
}
stats-today = Сегодня
stats-nothing-in-time = За это время пока ничего не прочитано.
stats-as-table = Показать таблицей
# Column headings of the tables under the charts.
stats-column-chapters = Главы
stats-column-hour = Час
stats-by-hour = По времени суток
stats-by-weekday = По дням недели
stats-top-titles = Читаю больше всего
stats-top-sources = Самые читаемые источники
stats-top-tags = Самые читаемые теги
stats-nothing-yet = Пока ничего не прочитано.
stats-only-last-reading = Suwayomi хранит только последнее прочтение каждой главы. Перечитанная глава засчитывается в тот более поздний день, а прежние прочтения не учитываются.
stats-marked-together = Главы, отмеченные прочитанными разом, входят в итоги и списки, но не в графики: неизвестно, когда их читали.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = Календарь
calendar-which-titles = Какие тайтлы
calendar-whole-library = Вся библиотека
calendar-estimated = Источники не публикуют даты, поэтому будущие главы оцениваются по прошлым.
# $time is like "14:05".
calendar-worked-out = Рассчитано в { $time }.
calendar-legend = Как читать обложки
calendar-legend-sure = выходит в свой день
calendar-legend-rough = примерно тогда
calendar-legend-out = вышла
calendar-this-week = Эта неделя
calendar-earlier-this-week = Ранее на этой неделе
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = Недели
calendar-previous-week = Предыдущая неделя
calendar-next-week = Следующая неделя
calendar-week-range = С { $from } по { $to }
calendar-week-empty = На этой неделе ничего не вышло и не ожидается.
# Over today's column, in place of the weekday.
calendar-today-heading = Сегодня
calendar-nothing-due = Ничего не ожидается
calendar-nothing = Пока ни один тайтл не выходит достаточно регулярно для оценки. Сначала нужно несколько релизов.
calendar-late = Ожидалось раньше
calendar-days-late = { $count ->
    [one] опоздание на { $count } день
    [few] опоздание на { $count } дня
    [many] опоздание на { $count } дней
   *[other] опоздание на { $count } дня
}
# What is expected of a title.
calendar-chapter = Глава { $number }
calendar-next-chapter = Следующая глава
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
}
# A chapter that came out, for screen readers.
calendar-out = вышла

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = примерно тогда
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = { $day ->
    [1] каждый понедельник
    [2] каждый вторник
    [3] каждую среду
    [4] каждый четверг
    [5] каждую пятницу
    [6] каждую субботу
    [7] каждое воскресенье
   *[other] каждый { $weekday }
}
calendar-every-weeks = { $count ->
    [one] каждую { $count } неделю
    [few] каждые { $count } недели
    [many] каждые { $count } недель
   *[other] каждые { $count } недели
}
calendar-every-days = { $count ->
    [one] каждый { $count } день
    [few] каждые { $count } дня
    [many] каждые { $count } дней
   *[other] каждые { $count } дня
}
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $count ->
    [one] { $day }, каждый { $count } день
    [few] { $day }, каждые { $count } дня
    [many] { $day }, каждые { $count } дней
   *[other] { $day }, каждые { $count } дня
}
calendar-around-day = примерно { $day }
calendar-today = сегодня
calendar-tomorrow = завтра
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = Следующая глава: { $when }
calendar-next-late = Следующая глава: ожидалась раньше, { $day }

## On this device

offline-title = На этом устройстве
# After the reason there is no connection, such as "This device has no network."
offline-still-works = То, что хранится здесь, можно читать; прогресс отправится позже.
offline-try-again = Повторить
offline-lost-title = Нет соединения
offline-lost-waiting = Страница откроется сама, когда сервер ответит. Уже открытые страницы доступны из меню в последнем виде.
offline-empty = Здесь пока пусто. Откройте меню главы и выберите «Сохранить на этом устройстве».
offline-remove-read = Удалить прочитанные главы
offline-remove = Удалить с этого устройства
offline-space = Место на этом устройстве
offline-limit = Хранить не больше
offline-no-limit = Без ограничения
offline-when-full = Когда предел достигнут
offline-full-stop = Остановиться и сообщить
offline-full-oldest = Удалять самые старые прочитанные
offline-drop-read = Удалять главу с этого устройства после прочтения

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove переехал
offline-moved-heading = У Mangarove новый адрес
offline-moved-text = Сейчас откроется новый адрес. Главы, сохранённые на этом устройстве, остаются на старом адресе; сохраните их там заново.
offline-moved-go = Перейти сейчас

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = На этом устройстве не осталось места, чтобы это сохранить. Удалите часть сохранённых на нём глав.
js-lists-device-full = На этом устройстве не осталось места.
# While a chapter is saved: $done of $total pages.
js-lists-saving = Сохранение { $name }: { $done } из { $total }
js-lists-cannot-keep = Этот браузер не умеет хранить главы.
js-lists-limit-reached = Достигнут предел для этого устройства. Изменить его можно в разделе «На этом устройстве».
js-lists-limit-reached-some = Достигнут предел для этого устройства: сохранено глав: { $kept } из { $count }. Изменить его можно в разделе «На этом устройстве».
js-lists-saved = { $n ->
    [1] Сохранено на этом устройстве
    [one] { $n } глава сохранена на этом устройстве
    [few] { $n } главы сохранены на этом устройстве
    [many] { $n } глав сохранено на этом устройстве
   *[other] { $n } главы сохранено на этом устройстве
}
js-lists-saving-stopped = Сохранение остановлено. Сохранено глав: { $kept } из { $count }.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
    [one] { $count } глава, { $size }
    [few] { $count } главы, { $size }
    [many] { $count } глав, { $size }
   *[other] { $count } главы, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = Занято: { $kept }.
js-lists-space-limit = Занято: { $kept } из { $limit } допустимых.
js-lists-space-left = Занято: { $kept }, для этого сайта осталось { $left }.
js-lists-space-limit-left = Занято: { $kept } из { $limit } допустимых, для этого сайта осталось { $left }.
# Why the page asked for could not be loaded.
js-lists-offline-network = На этом устройстве нет сети.
js-lists-offline-unreachable = Сервер недоступен. Вне дома, возможно, выключен VPN.
js-lists-offline-down = Сервер отвечает, но Mangarove не запущен.
js-lists-offline-slow = Сервер отвечает слишком долго.
js-lists-copy = Так страница выглядела: { $when }.
js-lists-try-again = Повторить
js-lists-lost-kept = Читать сохранённое здесь ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = Нет сети. Главы, сохранённые на этом устройстве, по-прежнему открываются.
js-lists-connection-unreachable = Сервер недоступен. Главы, сохранённые на этом устройстве, по-прежнему открываются.
js-lists-connection-suwayomi = Suwayomi не отвечает. Уже открытые страницы работают.
js-lists-connection-signin = Сессия входа закончилась.
js-lists-sign-in = Войти
js-lists-connection-ok = Mangarove и Suwayomi отвечают.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = Соединение, проверено в { $time }: { $state }

## Categories, a section of Settings

categories-title = Категории
categories-kept-in-suwayomi = Хранятся в Suwayomi, для всех устройств.
categories-new = Новая категория
categories-add = Добавить
categories-none = Добавьте категорию, чтобы упорядочить библиотеку.
categories-choose-icon = Выбрать значок
categories-is-private = Приватная: её тайтлы скрыты, пока их не покажут
categories-make-private = Сделать приватной
categories-order = Порядок: { $category }
categories-order-hint = Перетащите или используйте стрелки вверх и вниз
categories-more = Ещё: { $category }
categories-not-private = Больше не приватная
categories-use-finished = Использовать для прочитанных
categories-not-finished = Не использовать для прочитанных
categories-is-finished = Для прочитанных тайтлов
categories-rename = Переименовать
categories-delete = Удалить
# The dialog for choosing the icon of a category.
categories-icon = Значок
categories-icon-where = Показывается рядом с категорией в меню.
categories-no-icon = Без значка
js-lists-category-new-name = Новое название для «{ $name }»
js-lists-category-rename = Переименовать
js-lists-category-delete-sure = Удалить «{ $name }»? Её тайтлы останутся в библиотеке.
js-lists-category-delete = Удалить
js-lists-category-icon-for = Значок для «{ $name }»

## Private categories, a section of Settings

privacy-title = Приватные категории
privacy-about = Тайтлы из приватной категории не видны в библиотеке, обновлениях, истории, закладках, загрузках, лентах и сообщениях, пока в меню не выбрано «Показать приватные». Сделать категорию приватной можно замком рядом с ней в разделе «Категории».
privacy-no-protection = Это прячет тайтлы от глаз на общем экране, но не защищает их: после показа они передаются как обычно, а сам Suwayomi показывает всё.
privacy-change-pin = Изменить PIN
privacy-ask-pin = Спрашивать PIN перед показом
privacy-new-pin = Новый PIN
privacy-pin = PIN
privacy-save = Сохранить
privacy-no-pin = Без PIN
privacy-show-first = Чтобы изменить это, сначала покажите приватные категории.
js-lists-category-moved = { $name }: теперь на месте { $place }
