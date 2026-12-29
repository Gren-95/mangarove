# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = Обзор
# The label of the search buttons, for screen readers.
browse-search = Поиск
browse-back = Назад
# The button that opens the page of installed sources.
browse-manage = Управление источниками
browse-manage-hint = Добавить источники, включить и выключить их, изменить настройки или удалить
browse-search-all = Искать во всех источниках
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = Новые тайтлы
browse-latest-hint = Что ваши источники добавили или обновили последним
browse-latest-none = Ни один из ваших источников не показывает новые тайтлы, или ни один сейчас не отвечает.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = Скрыть для взрослых
browse-hide-mature-hint = Не показывать источники только для взрослых
browse-hide-source = Не показывать { $source } в новых тайтлах
browse-saved = Сохранённые поиски
browse-no-sources = Источников пока нет
browse-no-sources-text = Источники это сайты, откуда берутся тайтлы. Каждый входит в расширение, а расширения берутся из репозитория.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
    [one] { $count } источник не отвечает
    [few] { $count } источника не отвечают
    [many] { $count } источников не отвечают
   *[other] { $count } источника не отвечают
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = Каждый время от времени проверяется, отвечает ли он ещё.
browse-only-answering = Только отвечающие
browse-checking = Проверка…
browse-check-now = Проверить
# While a search through every source runs; the page counts up as they answer.
browse-searching = { $count ->
    [one] Поиск в { $count } источнике
    [few] Поиск в { $count } источниках
    [many] Поиск в { $count } источниках
   *[other] Поиск в { $count } источника
}

## Source updates, at the top of Browse

browse-up-to-date = Источники обновлены.
browse-updates = { $count ->
    [one] { $count } обновление источника
    [few] { $count } обновления источников
    [many] { $count } обновлений источников
   *[other] { $count } обновления источников
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = Проверено { $when }.
browse-not-looked = С запуска Mangarove обновления не проверялись.
browse-look-hint = Запросить новые версии в магазинах расширений
browse-look-now = Проверить
browse-update-all = Обновить все
# The state of one source update.
browse-update-waiting = В очереди
browse-update-running = Обновление…
browse-update-failed = Ошибка
browse-try-again = Повторить
browse-update-available = Есть обновление
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi был занят этим источником; попробуйте позже
browse-obsolete = { $count ->
    [one] { $count } расширение больше не обновляется
    [few] { $count } расширения больше не обновляются
    [many] { $count } расширений больше не обновляются
   *[other] { $count } расширения больше не обновляются
}
browse-obsolete-text = Когда их сайты меняются, они ломаются навсегда. Перенесите их тайтлы на другой источник.
browse-move-all = Перенести все
browse-move = Перенести
browse-obsolete-unused = Ни один тайтл в библиотеке его не использует.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = Совпадения
browse-exact = Точные совпадения
browse-all-results = Все результаты
browse-in-library = В библиотеке
browse-show = Показать
browse-show-all = Все
browse-show-owned = В библиотеке
browse-show-not-owned = Не в библиотеке
browse-elsewhere = В вашей библиотеке из другого источника
browse-hide = Скрыть в обзоре
browse-hide-title = Скрыть { $title } в обзоре
browse-hide-dupes = Скрыть дубликаты
browse-hide-dupes-hint = Не показывать тайтлы, которые у вас есть из другого источника
browse-show-hidden = Показать скрытые
# Under a title found under another of its names.
browse-other-name = Другое название, по данным AniList
browse-saved-remove = Удалить сохранённый поиск { $name }
browse-remove = Удалить

## One source

browse-check = Проверить
browse-check-hint = Проверить сейчас, отвечает ли этот источник
browse-move-source = Перенести все тайтлы
browse-move-source-hint = Перенести все тайтлы библиотеки с этого источника на другие
# For screen readers: the tabs Popular and Latest.
browse-lists = Списки
browse-popular = Популярное
browse-latest = Новое
browse-search-source = Поиск: { $source }
browse-filters = Фильтры
browse-filters-count = Фильтры ({ $count })
browse-save-search = Сохранить поиск
browse-save-search-hint = Сохранить этот поиск и его фильтры под названием, для всех устройств
# $filters are the names of the filters, as the source calls them.
browse-lost = У этого источника больше нет некоторых фильтров сохранённого поиска, поэтому они пропущены: { $filters }.
browse-asking = Запрос тайтлов у источника { $source }
browse-no-exact-page = На этой странице нет точного совпадения. Менее точные результаты ({ $count }) во вкладке «Все результаты».
browse-nothing = Ничего не найдено. Попробуйте меньше слов.
browse-nothing-here = Этому источнику здесь нечего показать.
# For screen readers: the links to other pages of results.
browse-pages = Страницы
browse-previous = Назад
browse-more = Ещё тайтлы
browse-next = Вперёд
browse-loading = Загрузка
browse-clear = Сбросить
browse-show-results = Показать результаты

## Sources: installed extensions, adding them, and repositories

sources-title = Источники
sources-tab-installed = Установленные
sources-add = Добавить источники
sources-repos = Репозитории
sources-browse = Обзор
sources-settings = Настройки
sources-remove = Удалить
sources-cancel = Отмена
sources-no-extensions = Расширения пока не установлены. Источники входят в расширения.
sources-installed-text = Каждое расширение содержит один источник или больше. Выключенный источник остаётся установленным, но пропадает из обзора.
sources-titles = { $count ->
    [0] Нет тайтлов в библиотеке
    [one] { $count } тайтл в библиотеке
    [few] { $count } тайтла в библиотеке
    [many] { $count } тайтлов в библиотеке
   *[other] { $count } тайтла в библиотеке
}
# $repo is the name or address of a repository.
sources-from = Из { $repo }
sources-obsolete = Больше не обновляется
# Opens the list of sources of one extension.
sources-own = { $count ->
    [1] Его источник
    [one] { $count } источник
    [few] { $count } источника
    [many] { $count } источников
   *[other] { $count } источника
}
sources-switch-on = Включить { $source }
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] Нет тайтлов
    [one] { $count } тайтл
    [few] { $count } тайтла
    [many] { $count } тайтлов
   *[other] { $count } тайтла
}
sources-remove-warning = Тайтлы в библиотеке ({ $titles }) используют { $extension }. Без него они не получат новых глав, а нескачанные главы не откроются. Сначала перенесите их на другой источник.
sources-move-first = Сначала перенести
sources-remove-anyway = Всё равно удалить
sources-in-use = { $count ->
    [one] Его использует { $count } тайтл в библиотеке. Сначала перенесите его или всё равно удалите расширение.
    [few] Его используют { $count } тайтла в библиотеке. Сначала перенесите их или всё равно удалите расширение.
    [many] Его используют { $count } тайтлов в библиотеке. Сначала перенесите их или всё равно удалите расширение.
   *[other] Его используют { $count } тайтла в библиотеке. Сначала перенесите их или всё равно удалите расширение.
}
sources-remove-failed = Не удалено. Ответ Suwayomi: { $cause }
sources-failed = Не получилось. Ответ Suwayomi: { $cause }

## Adding sources

sources-need-repo = Сначала нужен репозиторий
sources-need-repo-text = Источники входят в расширения, а расширения берутся из репозиториев: списков, которые ведут другие люди. Добавьте репозиторий, и его содержимое появится здесь.
sources-add-repo = Добавить репозиторий
sources-search = Поиск расширений
sources-language = Язык
sources-languages-in-use = Используемые языки
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = Используемые языки ({ $languages })
sources-all-languages = Все языки
sources-found = { $count ->
    [one] { $count } расширение
    [few] { $count } расширения
    [many] { $count } расширений
   *[other] { $count } расширения
}
sources-found-left-out = { $count ->
    [one] { $count } расширение
    [few] { $count } расширения
    [many] { $count } расширений
   *[other] { $count } расширения
}. С предупреждением о содержимом скрыто: { $left }.
sources-hide-warned = Скрывать предупреждения о содержимом
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = Репозитории сейчас не ответили, поэтому список может быть устаревшим. { $cause }
sources-look-timeout = нет ответа за 30 секунд
sources-nothing-offered = Репозитории пока ничего не предлагают. Проверьте позже или проверьте их адреса в разделе «Репозитории».
sources-nothing-fits = Ничего не подходит. Попробуйте меньше слов или «Все языки».
sources-page = Страница { $page } из { $pages }
sources-warning = Предупреждение о содержимом
sources-warning-adults = Его тайтлы только для взрослых
sources-warning-some-adults = Некоторые его тайтлы только для взрослых
# That an extension is installed.
sources-installed = Установлено
sources-install = Установить
sources-install-failed = Не установилось. Ответ Suwayomi: { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi его не установил. Возможно, в репозитории его больше нет: проверьте новые версии и попробуйте снова.
sources-install-unread = Установлено, но его источники не удалось прочитать: { $cause }
sources-languages-question = { $count ->
    [one] Установлено. В нём есть источники на { $count } языке. Какие нужны?
    [few] Установлено. В нём есть источники на { $count } языках. Какие нужны?
    [many] Установлено. В нём есть источники на { $count } языках. Какие нужны?
   *[other] Установлено. В нём есть источники на { $count } языка. Какие нужны?
}
sources-languages-others = Остальные останутся установленными, но выключенными. Это можно изменить позже во вкладке «Установленные».
sources-switch-on-chosen = Включить
sources-browse-popular = Смотреть популярное
sources-open = Открыть
sources-choose-language = Выберите хотя бы один язык.

## The settings of one source

sources-settings-text = Настройки этого источника, хранятся в Suwayomi. Каждое изменение сохраняется сразу.
sources-no-settings = У этого источника нет настроек.
sources-not-saved = Не сохранено. Ответ Suwayomi: { $cause }

## Repositories

sources-repo-warning = Источники входят в расширения, а расширения берутся из репозиториев. Расширение это код, написанный другими людьми, и он выполняется на сервере, где работает Suwayomi. Добавляйте только репозитории, которым доверяете.
sources-repo-no-suggestions = Mangarove не предлагает никаких. Адрес репозитория обычно заканчивается на index.min.json.
sources-repo-before = Перед добавлением
sources-repo-used = { $count ->
    [0] Ни одно из ваших расширений не из него
    [one] Из него { $count } ваше расширение
    [few] Из него { $count } ваших расширения
    [many] Из него { $count } ваших расширений
   *[other] Из него { $count } ваших расширения
}
sources-repo-remove-hint = Удалить этот репозиторий
sources-repo-what = Что такое репозиторий?
sources-repo-add-label = Добавить репозиторий по адресу
sources-repo-add = Добавить
sources-repo-understood = Понимаю, что расширения это код других людей, который выполняется на сервере.
sources-repo-not-address = Это не веб-адрес. Адрес репозитория начинается с https://
sources-repo-added-already = Этот репозиторий уже добавлен.
sources-repo-unreadable = Suwayomi не смог прочитать репозиторий по этому адресу. Ответ: { $cause }

## Names of the languages of extensions

sources-lang-many = Много языков
sources-lang-en = Английский
sources-lang-es = Испанский
sources-lang-es-419 = Испанский (Латинская Америка)
sources-lang-fr = Французский
sources-lang-de = Немецкий
sources-lang-it = Итальянский
sources-lang-pt = Португальский
sources-lang-pt-br = Португальский (Бразилия)
sources-lang-ru = Русский
sources-lang-uk = Украинский
sources-lang-pl = Польский
sources-lang-tr = Турецкий
sources-lang-ar = Арабский
sources-lang-ja = Японский
sources-lang-ko = Корейский
sources-lang-zh = Китайский
sources-lang-zh-hans = Китайский (упрощённый)
sources-lang-zh-hant = Китайский (традиционный)
sources-lang-id = Индонезийский
sources-lang-vi = Вьетнамский
sources-lang-th = Тайский

## Moving one title to another source

moving-title = Перенести на другой источник
# $title is the title being moved.
moving-heading = Перенос: { $title }
moving-text = Выберите тот же тайтл в другом источнике. Прочитанные главы, закладки и категории перенесутся.
moving-look-for = Какой тайтл искать
# $names are other names of the title, from AniList.
moving-other-names = Если по этому названию ничего не найдётся, будет искать и { $names }.
moving-to-itself = Тайтл нельзя перенести сам в себя
moving-no-chapters-short = У нового источника нет глав
moving-confirm = Перенести этот тайтл?
# Above the old and the new title.
moving-from = Откуда
moving-to = Куда
moving-not-installed = Источник не установлен
moving-chapters = { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
}
moving-plan-read = Главы, которые будут отмечены прочитанными: { $count }. Прочитано в старом источнике: { $read }.
moving-plan-started = Начатые главы, которые сохранят страницу: { $count }.
moving-plan-bookmarks = Закладки, которые перенесутся: { $count }.
moving-plan-leaves = Старый тайтл уйдёт из библиотеки. Уже скачанные из него главы останутся на сервере.
moving-no-chapters = У нового источника нет глав этого тайтла, поэтому перенести его туда нельзя.
moving-use-in-list = Использовать этот в списке переноса
moving-move = Перенести тайтл

## Moving many titles at once

moving-many-title = Перенос тайтлов
moving-many-heading = { $count ->
    [one] Перенести { $count } тайтл на другие источники
    [few] Перенести { $count } тайтла на другие источники
    [many] Перенести { $count } тайтлов на другие источники
   *[other] Перенести { $count } тайтла на другие источники
}
moving-many-none = Нет тайтлов для переноса.
# $titles are the first five titles.
moving-titles-and-more = { $titles } и ещё { $count }
moving-sources-order = Искать в этих источниках, в этом порядке
moving-sources-order-text = Каждый тайтл ищется в первом источнике; если его там нет, то в следующем. Ничего не переносится, пока не будет принято.
moving-source-up = Переместить { $source } выше
moving-source-down = Переместить { $source } ниже
moving-look = Искать
moving-list-title = Перенос тайтлов
moving-list-empty = Сейчас ничего не переносится. Выберите тайтлы в библиотеке и нажмите «Перенести».
moving-list-count = { $count ->
    [one] { $count } тайтл.
    [few] { $count } тайтла.
    [many] { $count } тайтлов.
   *[other] { $count } тайтла.
}
moving-list-looking = Ищется ещё: { $count }.
moving-list-summary = Перенесено: { $moved }, проверить: { $check }, не найдено: { $missing }, ошибок: { $failed }, пропущено: { $skipped }.
moving-accept-sure = Принять точные совпадения, сохраняющие все главы ({ $count })
moving-clear = Очистить список
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, глав: { $chapters }, прочитано: { $read }
moving-looking = Поиск…
moving-did-not-move = Не перенесено: { $why }
moving-skipped = Пропущено
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, глав: { $chapters }
moving-candidate-author = { $source }, глав: { $chapters }, { $author }
moving-similar = Похожее название
moving-missing = Не хватает глав: { $count }
moving-other-matches = { $count ->
    [one] ещё { $count } совпадение
    [few] ещё { $count } совпадения
    [many] ещё { $count } совпадений
   *[other] ещё { $count } совпадения
}
moving-moving = Перенос…
moving-moved = Перенесено
moving-no-match = Нет совпадения
moving-accept = Принять
moving-choose-another = Выбрать другой
moving-by-hand = Искать вручную
moving-skip = Пропустить
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = Не найдено. { $errors }
moving-not-in-sources = В выбранных источниках нет тайтла с таким названием
moving-gone = Тайтла больше нет в Suwayomi
moving-source-no-answer = { $source }: нет ответа

## Texts for scripts

js-browse-failed = Не получилось. Попробуйте ещё раз.
js-browse-loading = Загрузка тайтлов
js-browse-the-end = Больше тайтлов нет
js-browse-hidden = Скрыто в обзоре. При переносе тайтла он по-прежнему виден.
js-browse-source-hidden = Убран из новых тайтлов. Вернуть можно, показав скрытое.
js-browse-searched = Опрошено источников: { $done } из { $total }
js-browse-found-in = Найдено в источниках: { $count } из { $total }
js-browse-no-exact = Нет точного совпадения
js-browse-nothing = Ничего не найдено. Попробуйте меньше слов.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = Менее точные результаты ({ $count }) во вкладке «Все результаты»
js-browse-no-answer = Не ответили: { $count }
js-browse-no-filters = У этого источника нет фильтров.
js-browse-filters-failed = Фильтры не загрузились. Закройте это окно и попробуйте снова.
js-browse-checking = Проверка…
js-browse-save-as = Сохранить этот поиск как:
js-browse-save = Сохранить
js-browse-updating = Обновление…
js-browse-installing = Установка…
js-browse-installed = Установлено
js-browse-try-again = Повторить
js-browse-choose-language = Выберите хотя бы один язык.
js-browse-remove-extension = Удалить { $name }?
js-browse-remove = Удалить
js-browse-saving = Сохранение…
js-browse-saved = Сохранено
js-browse-adding = Добавление…
js-browse-add = Добавить
js-browse-remove-repo = Удалить этот репозиторий?
js-browse-remove-repo-used = { $count ->
    [one] Удалить этот репозиторий? { $count } расширение из него останется, но больше не будет обновляться.
    [few] Удалить этот репозиторий? { $count } расширения из него останутся, но больше не будут обновляться.
    [many] Удалить этот репозиторий? { $count } расширений из него останутся, но больше не будут обновляться.
   *[other] Удалить этот репозиторий? { $count } расширения из него останутся, но больше не будут обновляться.
}
js-browse-choose-source = Выберите хотя бы один источник.
