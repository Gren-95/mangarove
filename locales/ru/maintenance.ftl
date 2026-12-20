# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = Обслуживание
# Link back to the Settings page.
maintenance-back = Настройки
maintenance-intro = Обслуживание Suwayomi и Mangarove. Большая часть нужна редко.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = Разделы
# The row of links to the parts of the page.
maintenance-nav-backups = Резервные копии
maintenance-nav-clearing = Очистка
maintenance-nav-version = Версия
maintenance-nav-covers = Обложки
maintenance-nav-attention = Требует внимания
maintenance-nav-errors = Ошибки

## Maintenance: backups

maintenance-backup-heading = Резервные копии Suwayomi
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = В резервной копии хранятся библиотека, категории, прочитанное и настройки. { $warning } Она скачивается прямо на это устройство и больше нигде не хранится.
maintenance-backup-intro-warning = В ней также могут быть входы в трекеры, поэтому храните её в надёжном месте и никому не передавайте.
# Opens the list of what goes into a backup.
maintenance-backup-choose = Выбрать содержимое
maintenance-backup-manga = Тайтлы в библиотеке
maintenance-backup-categories = Категории
maintenance-backup-chapters = Главы и прочитанное
maintenance-backup-history = История чтения
maintenance-backup-tracking = Трекеры
maintenance-backup-tracking-hint = Могут содержать входы на сайты трекеров.
maintenance-backup-client-data = Данные приложений, например Mangarove
maintenance-backup-client-data-hint = Заметки, скрытые группы и другие настройки, хранящиеся в Suwayomi.
maintenance-backup-server-settings = Настройки Suwayomi
maintenance-backup-make = Создать резервную копию
maintenance-backup-unreadable = Suwayomi не может прочитать этот файл как резервную копию. Возможно, он повреждён, обрезан или из другого приложения.
maintenance-restore-heading = Проверить или восстановить резервную копию
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = Выберите файл резервной копии. Сначала он проверяется; ничего не меняется до восстановления. До { $most } МБ.
maintenance-restore-choose = Выбрать файл резервной копии
maintenance-restore-start = Восстановить эту копию
maintenance-restore-dialog-title = Восстановить эту копию?
maintenance-restore-dialog-adds = Тайтлы, категории и прочитанное из копии добавляются к тому, что сейчас есть в Suwayomi.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }, как и данные приложений вроде Mangarove: заметки, скрытые группы и тому подобное.
maintenance-restore-dialog-replace = Настройки из копии заменяют текущие настройки Suwayomi
maintenance-restore-dialog-undo = Это нельзя отменить. Если может понадобиться вернуть всё как сейчас, сначала создайте резервную копию.
maintenance-restore-cancel = Отмена
maintenance-restore-confirm = Восстановить

## Maintenance: clearing

maintenance-clearing-heading = Очистка
maintenance-clear-images-heading = Кэшированные изображения
maintenance-clear-images-hint = Помогает, когда страницы или обложки выглядят сломанными или устаревшими, или чтобы освободить место на сервере.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = Очистить
maintenance-clear-images-confirm = Очистить кэшированные изображения? Страницы и обложки, сохранённые при просмотре, удаляются и при необходимости снова загружаются из источников. Скачанные главы и обложки библиотеки остаются.
maintenance-clear-images = Очистить кэш изображений
maintenance-clear-browser-heading = Cookie и кэш встроенного браузера
maintenance-clear-browser-hint = Некоторые сайты Suwayomi открывает в собственном браузере. Очистка помогает, когда источник постоянно не проходит проверку сайта или снова и снова просит войти.
maintenance-clear-browser-confirm = Очистить cookie и кэш встроенного браузера? Входы в источниках и пройденные проверки сайтов будут забыты.
maintenance-clear-browser = Очистить cookie и кэш

## Maintenance: the version of Suwayomi

maintenance-version-heading = Версия Suwayomi
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = Проверить новую версию
maintenance-version-install = Установка новой версии на совести того, кто управляет сервером.
maintenance-version-unknown = Suwayomi не отвечает, поэтому его версия неизвестна.

## Maintenance: covers

maintenance-covers-heading = Обложки
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
    [one] Хранится { $count } обложка, { $size }.
    [few] Хранится { $count } обложки, { $size }.
    [many] Хранится { $count } обложек, { $size }.
   *[other] Хранится { $count } обложки, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = Скачанные главы: { $size }. { $link }
maintenance-downloads-see = Открыть загрузки
maintenance-covers-explain = Mangarove навсегда хранит маленькую копию каждой обложки, поэтому новая обложка у источника сама не появится. Чтобы получить новую обложку тайтла, нажмите «Новая обложка» на его странице, в разделе «Прочее».
# The button that confirms, in the question before it.
maintenance-covers-again-yes = Пересоздать
maintenance-covers-again-confirm = Пересоздать все обложки? Они будут заново созданы из Suwayomi по мере просмотра, поэтому какое-то время всё будет медленнее.
maintenance-covers-again = Пересоздать все обложки

## Maintenance: titles that need attention

maintenance-attention-heading = Тайтлы, требующие внимания
# $cause is an error, often in English.
maintenance-attention-unread = Не удалось прочитать результат последней проверки: { $cause }
maintenance-attention-none = Ничто не требует внимания.
maintenance-attention-hint = Перенесите тайтл на другой источник или обновите его, чтобы снова запросить источник.
maintenance-attention-move = Перенести
maintenance-attention-refresh = Обновить
# Under a title, why it needs attention.
maintenance-trouble-no-source = Его источник не установлен
maintenance-trouble-no-chapters = У него нет глав
maintenance-trouble-failed-check = Ошибка при последней проверке новых глав

## Maintenance: the last errors

maintenance-errors-heading = Последние ошибки
maintenance-errors-none = С запуска Mangarove ошибок не было.
maintenance-errors-count = { $count ->
    [one] { $count } ошибка с запуска Mangarove
    [few] { $count } ошибки с запуска Mangarove
    [many] { $count } ошибок с запуска Mangarove
   *[other] { $count } ошибки с запуска Mangarove
}
maintenance-errors-hint = Адреса, ключи и токены убраны, поэтому ими можно поделиться в отчёте.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $times ->
    [one] { $when }, { $place }, { $times } раз
    [few] { $when }, { $place }, { $times } раза
    [many] { $when }, { $place }, { $times } раз
   *[other] { $when }, { $place }, { $times } раза
}
# When the time of an error is not known.
maintenance-some-time = когда-то
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = приватный тайтл

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file } записан более новой версией Mangarove (формат { $found }, эта знает { $known }). Используется то, что понимает эта версия; исходный файл сохранён как { $copy }.
# $cause is an error in English.
maintenance-file-damaged = Не удалось прочитать { $file } ({ $cause }), поэтому Mangarove запущен без него.
maintenance-file-damaged-kept = Не удалось прочитать { $file } ({ $cause }), поэтому Mangarove запущен без него. Файл сохранён как { $copy }.

## Maintenance: texts for the page's script

js-maintenance-backup-making = Создание резервной копии. С большой библиотекой это может занять минуту.
js-maintenance-backup-failed = Не удалось создать резервную копию. Возможно, Suwayomi занят или недоступен. Попробуйте ещё раз.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = Резервная копия создана: { $name }, { $size }. Храните её в надёжном месте.
js-maintenance-file-too-big = { $name } весит { $size }, больше, чем может быть резервная копия.
js-maintenance-checking = Проверка { $name }…
js-maintenance-not-sent = Не удалось отправить файл. Попробуйте ещё раз.
js-maintenance-too-large = Этот файл слишком большой для резервной копии.
js-maintenance-no-answer = Suwayomi не ответил. Попробуйте ещё раз.
js-maintenance-readable = { $name } это резервная копия, которую Suwayomi может прочитать.
# $list is a list of names.
js-maintenance-missing-sources = Используемые в ней источники, которые не установлены: { $list }. Их тайтлы вернутся, но не будут получать новых глав, пока источник не установлен.
js-maintenance-missing-trackers = Используемые в ней трекеры без входа: { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = Ожидание запуска
js-maintenance-step-categories = Восстановление категорий
js-maintenance-step-manga = Восстановление тайтлов
js-maintenance-step-meta = Восстановление данных приложений
js-maintenance-step-settings = Восстановление настроек
js-maintenance-step-other = Восстановление
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }: { $done } из { $total }…
js-maintenance-restored = Резервная копия восстановлена.
js-maintenance-restore-failed = Восстановление прервалось на полпути. То, что уже восстановлено, остаётся.
js-maintenance-sending = Отправка резервной копии…
js-maintenance-restore-not-started = Не удалось начать восстановление. Попробуйте ещё раз.
js-maintenance-cleared-images = Кэш изображений очищен.
js-maintenance-cleared-browser = Cookie и кэш встроенного браузера очищены.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = Проверка…
js-maintenance-version-failed = Не удалось проверить новую версию. Возможно, у Suwayomi нет подключения к интернету.
js-maintenance-newest = Это самая новая версия.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = Вышла новая версия: { $tag }.{ " " }
js-maintenance-what-is-new = Что нового
js-maintenance-covers-again = Обложки будут пересозданы по мере просмотра.

## Downloads: the page

downloads-title = Загрузки
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = Автоматизация
downloads-stored-heading = На сервере
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove перестал скачивать сам. { $why } Предел можно изменить в разделе { $link }.
downloads-own = { $count ->
    [one] Из них Mangarove сам скачал { $count } главу.
    [few] Из них Mangarove сам скачал { $count } главы.
    [many] Из них Mangarove сам скачал { $count } глав.
   *[other] Из них Mangarove сам скачал { $count } главы.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
    [one] Из них Mangarove сам скачал { $count } главу, из допустимых { $limit }.
    [few] Из них Mangarove сам скачал { $count } главы, из допустимых { $limit }.
    [many] Из них Mangarove сам скачал { $count } глав, из допустимых { $limit }.
   *[other] Из них Mangarove сам скачал { $count } главы, из допустимых { $limit }.
}
# $free and $total are sizes such as 120 GB.
downloads-disk = На диске свободно { $free } из { $total }.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = На диске свободно { $free } из { $total }, { $warning }.
downloads-disk-nearly-full = почти заполнен
downloads-stored-none = Скачанных глав нет.
downloads-stored-summary = { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
} в { $titles ->
    [one] { $titles } тайтле
    [few] { $titles } тайтлах
    [many] { $titles } тайтлах
   *[other] { $titles } тайтла
}, из них прочитано: { $read }.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = Удалить
downloads-delete-read-confirm = { $count ->
    [one] Удалить { $count } прочитанную главу? Главы в закладках останутся.
    [few] Удалить { $count } прочитанные главы? Главы в закладках останутся.
    [many] Удалить { $count } прочитанных глав? Главы в закладках останутся.
   *[other] Удалить { $count } прочитанной главы? Главы в закладках останутся.
}
downloads-delete-read-title = Удалить прочитанные главы
downloads-delete-read = Удалить прочитанные
downloads-delete-all-confirm = { $count ->
    [one] Удалить { $count } главу с сервера?
    [few] Удалить все { $count } главы с сервера?
    [many] Удалить все { $count } глав с сервера?
   *[other] Удалить все { $count } главы с сервера?
}
downloads-delete-all-title = Удалить все загрузки
downloads-delete-all = Удалить все
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count ->
        [one] { $count } глава
        [few] { $count } главы
        [many] { $count } глав
       *[other] { $count } главы
    }
   *[other] { $count ->
        [one] { $count } глава, прочитано: { $read }
        [few] { $count } главы, прочитано: { $read }
        [many] { $count } глав, прочитано: { $read }
       *[other] { $count } главы, прочитано: { $read }
    }
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = Удалить прочитанные главы { $title }?
downloads-title-delete-read-label = Удалить прочитанные главы { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-read = Прочит.
downloads-title-delete-all-confirm = Удалить все скачанные главы { $title }?
downloads-title-delete-all-label = Удалить все загрузки { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-all = Все

## Downloads: new chapters

downloads-new-heading = Новые главы
downloads-new-who = Кто скачивает новые главы сам
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] Главы скачиваются сами двумя способами. { $suwayomi } может скачивать новые главы, как только проверка их находит, для выбранных здесь категорий. Это настройки Suwayomi, поэтому они действуют и там. { $mangarove } может держать скачанными следующие главы во время чтения, в разделе { $link } (сейчас выключено).
    [one] Главы скачиваются сами двумя способами. { $suwayomi } может скачивать новые главы, как только проверка их находит, для выбранных здесь категорий. Это настройки Suwayomi, поэтому они действуют и там. { $mangarove } держит скачанной следующую { $ahead } главу во время чтения, в разделе { $link }.
    [few] Главы скачиваются сами двумя способами. { $suwayomi } может скачивать новые главы, как только проверка их находит, для выбранных здесь категорий. Это настройки Suwayomi, поэтому они действуют и там. { $mangarove } держит скачанными следующие { $ahead } главы во время чтения, в разделе { $link }.
    [many] Главы скачиваются сами двумя способами. { $suwayomi } может скачивать новые главы, как только проверка их находит, для выбранных здесь категорий. Это настройки Suwayomi, поэтому они действуют и там. { $mangarove } держит скачанными следующие { $ahead } глав во время чтения, в разделе { $link }.
   *[other] Главы скачиваются сами двумя способами. { $suwayomi } может скачивать новые главы, как только проверка их находит, для выбранных здесь категорий. Это настройки Suwayomi, поэтому они действуют и там. { $mangarove } держит скачанными следующие { $ahead } главы во время чтения, в разделе { $link }.
}
downloads-new-suwayomi = Suwayomi скачивает новые главы
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = Как обычно
downloads-include-always = Всегда
downloads-include-never = Никогда

## Downloads: the queue

downloads-queue-empty = Очередь пуста.
downloads-queue-waiting = В очереди: { $count }
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = В очереди: { $count }, { $failed }
downloads-queue-failed = с ошибкой: { $count }
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. Пауза.
downloads-queue-pause = Пауза
# Starts the paused queue again.
downloads-queue-resume = Продолжить
downloads-queue-retry-all = Повторить все
# The button that confirms, in the question before it.
downloads-queue-clear-yes = Очистить
downloads-queue-clear-confirm = { $count ->
    [one] Убрать { $count } главу из очереди?
    [few] Убрать все { $count } главы из очереди?
    [many] Убрать все { $count } глав из очереди?
   *[other] Убрать все { $count } главы из очереди?
}
downloads-queue-clear = Очистить
downloads-queue-hint = Откройте тайтл, чтобы сохранить главы на сервер.
downloads-queue-first-title = Скачать это первым
downloads-queue-first = Первым
downloads-queue-cancel-title = Отменить всё для этого тайтла
downloads-queue-cancel-label = Отменить всё для { $title }
# After the name of a chapter that failed to download.
downloads-item-failed = · ошибка
downloads-item-failed-after = { $tries ->
    [one] · ошибка после { $tries } попытки
    [few] · ошибка после { $tries } попыток
    [many] · ошибка после { $tries } попыток
   *[other] · ошибка после { $tries } попытки
}
downloads-item-retry = Повторить
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = Раньше: { $chapter }
downloads-item-later = Позже: { $chapter }
downloads-item-cancel = Отменить { $chapter }

## Downloads: texts for the page's script

js-downloads-not-done = Не получилось. Попробуйте ещё раз.

## Duplicates: the list

duplicates-title = Дубликаты
duplicates-intro = Тайтлы, которые, вероятно, есть в библиотеке дважды, обычно из двух источников. Тогда прогресс разделяется, и оба проверяются на новые главы. Сравните их и оставьте один: прочитанное перенесётся.
duplicates-none = Похоже, ни одного тайтла в библиотеке нет дважды.
# Why titles are thought to be the same.
duplicates-same-name = Одинаковое название
duplicates-by-anilist = Другие названия совпадают, по данным AniList
duplicates-similar = Похожие названия, менее надёжно
duplicates-no-source = Источник не установлен
duplicates-unread = Не прочитано: { $count }
duplicates-compare = Сравнить
# Marks a group as not being the same title.
duplicates-dismiss = Это разные

## Duplicates: comparing

duplicates-compare-title = Сравнение
duplicates-nothing-to-compare = Нечего сравнивать
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = Выберите от двух до шести тайтлов библиотеки на странице { $link }.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = Открыть главу
duplicates-open-from-each = из каждого
# Labels of the facts about each title.
duplicates-fact-source = Источник
duplicates-fact-status = Статус
duplicates-fact-author = Автор
duplicates-fact-chapters = Главы
duplicates-fact-newest = Новейшая
duplicates-fact-missing = Пропущено
duplicates-fact-read = Прочитано
duplicates-fact-bookmarked = В закладках
duplicates-fact-downloaded = Скачано
# The source of a title is not installed.
duplicates-not-installed = Не установлен
duplicates-author-unknown = Неизвестен
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = Нет
duplicates-more-gaps = { $count ->
    [one] и ещё { $count } пропуск
    [few] и ещё { $count } пропуска
    [many] и ещё { $count } пропусков
   *[other] и ещё { $count } пропуска
}
duplicates-date-unknown = дата неизвестна
duplicates-today = сегодня
duplicates-yesterday = вчера
duplicates-days-ago = { $count ->
    [one] { $count } день назад
    [few] { $count } дня назад
    [many] { $count } дней назад
   *[other] { $count } дня назад
}
duplicates-months-ago = { $count ->
    [one] { $count } месяц назад
    [few] { $count } месяца назад
    [many] { $count } месяцев назад
   *[other] { $count } месяца назад
}
duplicates-years-ago = { $count ->
    [one] { $count } год назад
    [few] { $count } года назад
    [many] { $count } лет назад
   *[other] { $count } года назад
}
duplicates-open = Открыть { $chapter }
duplicates-no-chapter = Здесь нет главы { $number }
duplicates-keep-this = Оставить этот

## Duplicates: keeping one

duplicates-keep-title = Оставить один
duplicates-keep-heading = Оставить этот?
duplicates-keep-counts = { $count ->
    [one] { $count } глава, прочитано: { $read }
    [few] { $count } главы, прочитано: { $read }
    [many] { $count } глав, прочитано: { $read }
   *[other] { $count } главы, прочитано: { $read }
}
# A title merged into the one kept, and its source.
duplicates-from = Из { $title } ({ $source })
duplicates-from-no-source = Из { $title } (источник не установлен)
duplicates-plan-read = Главы, которые будут отмечены прочитанными: { $count }.
duplicates-plan-started = Начатые главы, которые сохранят страницу: { $count }.
duplicates-plan-bookmarked = Закладки, которые перенесутся: { $count }.
duplicates-plan-leaves = Его категории перенесутся, а сам он уйдёт из библиотеки.
duplicates-plan-nothing-unread = Ничего прочитанного не станет непрочитанным.
duplicates-keep-no-chapters = У этого тайтла нет глав, поэтому в него нечего объединить. Оставьте другой.
duplicates-delete-downloads = { $count ->
    [one] Также удалить { $count } главу, скачанную из остальных. Иначе она останется на сервере.
    [few] Также удалить { $count } главы, скачанные из остальных. Иначе они останутся на сервере.
    [many] Также удалить { $count } глав, скачанных из остальных. Иначе они останутся на сервере.
   *[other] Также удалить { $count } главы, скачанной из остальных. Иначе они останутся на сервере.
}

## Duplicates: texts for the page's script

js-duplicates-none = Похоже, ни одного тайтла в библиотеке нет дважды.
