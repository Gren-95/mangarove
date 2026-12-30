# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = Библиотека
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
    [one] Поиск среди { $count } тайтла
    [few] Поиск среди { $count } тайтлов
    [many] Поиск среди { $count } тайтлов
   *[other] Поиск среди { $count } тайтла
}
library-search-label = Поиск тайтлов
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = Все
library-categories = Категории
library-edit-categories = Изменить категории
library-select = Выбрать
library-select-hint = Выбрать несколько тайтлов, чтобы изменить их разом
library-favourites = Избранное
library-other-titles = Остальные тайтлы
library-favourite = В избранное
library-favourite-hint = Отметить все выбранные тайтлы как избранные
library-unfavourite = Из избранного
library-unfavourite-hint = Снять отметку избранного со всех выбранных тайтлов
library-unread = Не прочитано
library-not-started = Не начато
library-downloaded = Скачано
# Name of the filter menu of publishing status.
library-status = Статус
# Name of the filter menu of sources.
library-source = Источник
library-tags = Теги
library-sort-by = Сортировка
library-sort-recent = Недавно читанные
library-sort-unread = Больше непрочитанных
library-sort-added = Дата добавления
library-sort-title = Название

## The covers

library-duplicates = { $count ->
    [1] Один тайтл, возможно, есть в библиотеке дважды
    [one] { $count } тайтл, возможно, есть в библиотеке дважды
    [few] { $count } тайтла, возможно, есть в библиотеке дважды
    [many] { $count } тайтлов, возможно, есть в библиотеке дважды
   *[other] { $count } тайтла, возможно, есть в библиотеке дважды
}
# Under a cover: chapters downloaded to the server.
library-download-count = Скачано: { $count }
library-tags-hint = Одно нажатие: тайтлы с тегом, второе: тайтлы без него.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = Выбранные тайтлы
library-select-all = Выбрать все показанные тайтлы
library-all-shown = Все показанные
library-mark-read-hint = Отметить все главы прочитанными
library-mark-read = Прочитано
library-mark-unread-hint = Отметить все главы непрочитанными
library-mark-unread = Не прочитано
library-download-hint = Скачать непрочитанные главы
library-download = Скачать
library-delete-downloads-hint = Удалить скачанные главы
library-delete-downloads = Удалить загрузки
library-refresh-hint = Запросить у источников новые главы
library-refresh = Обновить
library-move-hint = Перенести на другие источники
library-move = Перенести
library-compare-hint = Сравнить от двух до шести тайтлов рядом
library-compare = Сравнить
library-remove-hint = Убрать из библиотеки
library-remove = Убрать
library-done = Готово
library-categories-hint = Для каждого выбранного тайтла. Наполовину отмеченный флажок: есть только у некоторых.
library-download-text = Следующие непрочитанные главы каждого выбранного тайтла.
library-next-5 = Следующие 5
library-next-10 = Следующие 10
library-all-unread = Все непрочитанные

## An empty library, and searches that find nothing

library-empty = Библиотека пуста
library-empty-text = Найдите тайтлы в источниках и добавьте их или восстановите прежнюю библиотеку.
library-find = Найти тайтлы в обзоре
library-restore = Была библиотека раньше? Восстановите резервную копию Suwayomi на странице самого Suwayomi: Настройки, Резервная копия.
library-none-filtered = Нет тайтлов под эти фильтры.
library-none = Ничего не найдено. Попробуйте меньше слов или другую категорию.

## Publishing status of a title, from its source

status-ongoing = Выходит
status-completed = Завершён
status-hiatus = Перерыв
status-cancelled = Отменён
status-licensed = Лицензирован
status-unknown = Статус неизвестен

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = Не прочитано
library-chapters-bookmarked = В закладках
library-chapters-downloaded = Скачано
library-chapters-device = На этом устройстве
library-chapters-by-source = Как у источника
library-chapters-by-number = По номеру
library-chapters-by-date = По дате выхода

## Texts the library's script fills in

js-library-selected = Выбрано: { $n }
js-library-undo = Отменить
js-library-undo-failed = Отменить не получилось.
js-library-failed = Не получилось. Попробуйте ещё раз.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
    [one] Не удалось изменить { $count } тайтл: { $reason }
    [few] Не удалось изменить { $count } тайтла: { $reason }
    [many] Не удалось изменить { $count } тайтлов: { $reason }
   *[other] Не удалось изменить { $count } тайтла: { $reason }
}
js-library-not-refreshed = { $count ->
    [one] Не удалось обновить { $count } тайтл: { $reason }
    [few] Не удалось обновить { $count } тайтла: { $reason }
    [many] Не удалось обновить { $count } тайтлов: { $reason }
   *[other] Не удалось обновить { $count } тайтла: { $reason }
}
js-library-not-removed = { $count ->
    [one] Не удалось убрать { $count } тайтл: { $reason }
    [few] Не удалось убрать { $count } тайтла: { $reason }
    [many] Не удалось убрать { $count } тайтлов: { $reason }
   *[other] Не удалось убрать { $count } тайтла: { $reason }
}
js-library-not-queued = { $count ->
    [one] Не удалось поставить в очередь { $count } тайтл: { $reason }
    [few] Не удалось поставить в очередь { $count } тайтла: { $reason }
    [many] Не удалось поставить в очередь { $count } тайтлов: { $reason }
   *[other] Не удалось поставить в очередь { $count } тайтла: { $reason }
}
js-library-mark-read-question = { $count ->
    [one] Отметить все главы { $count } тайтла прочитанными?
    [few] Отметить все главы { $count } тайтлов прочитанными?
    [many] Отметить все главы { $count } тайтлов прочитанными?
   *[other] Отметить все главы { $count } тайтла прочитанными?
}
js-library-mark-read = Отметить прочитанными
js-library-mark-unread-question = { $count ->
    [one] Отметить все главы { $count } тайтла непрочитанными?
    [few] Отметить все главы { $count } тайтлов непрочитанными?
    [many] Отметить все главы { $count } тайтлов непрочитанными?
   *[other] Отметить все главы { $count } тайтла непрочитанными?
}
js-library-mark-unread = Отметить непрочитанными
js-library-delete-question = { $count ->
    [one] Удалить с сервера скачанные главы { $count } тайтла?
    [few] Удалить с сервера скачанные главы { $count } тайтлов?
    [many] Удалить с сервера скачанные главы { $count } тайтлов?
   *[other] Удалить с сервера скачанные главы { $count } тайтла?
}
js-library-delete = Удалить
js-library-compare-count = Выберите от двух до шести тайтлов для сравнения.
js-library-refreshing = { $count ->
    [one] В фоне обновляется { $count } тайтл. Прогресс виден в меню.
    [few] В фоне обновляются { $count } тайтла. Прогресс виден в меню.
    [many] В фоне обновляются { $count } тайтлов. Прогресс виден в меню.
   *[other] В фоне обновляются { $count } тайтла. Прогресс виден в меню.
}
js-library-removed = { $count ->
    [one] Из библиотеки убран { $count } тайтл.
    [few] Из библиотеки убрано { $count } тайтла.
    [many] Из библиотеки убрано { $count } тайтлов.
   *[other] Из библиотеки убрано { $count } тайтла.
}
# $name is the category.
js-library-added-to = { $count ->
    [one] В «{ $name }» добавлен { $count } тайтл.
    [few] В «{ $name }» добавлено { $count } тайтла.
    [many] В «{ $name }» добавлено { $count } тайтлов.
   *[other] В «{ $name }» добавлено { $count } тайтла.
}
js-library-removed-from = { $count ->
    [one] Из «{ $name }» убран { $count } тайтл.
    [few] Из «{ $name }» убрано { $count } тайтла.
    [many] Из «{ $name }» убрано { $count } тайтлов.
   *[other] Из «{ $name }» убрано { $count } тайтла.
}
js-library-downloading = { $count ->
    [one] Загрузка для { $count } тайтла. Подробности в разделе «Загрузки».
    [few] Загрузка для { $count } тайтлов. Подробности в разделе «Загрузки».
    [many] Загрузка для { $count } тайтлов. Подробности в разделе «Загрузки».
   *[other] Загрузка для { $count } тайтла. Подробности в разделе «Загрузки».
}
library-continue-reading = Продолжить чтение
library-resume-unread = { $count ->
    [one] { $count } непрочитанная глава
    [few] { $count } непрочитанные главы
   *[many] { $count } непрочитанных глав
}

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = Прочитано
finished-title = Прочитанные тайтлы
finished-count = { $count ->
    [one] { $count } прочитанный тайтл можно перенести в { $shelf }
    [few] { $count } прочитанных тайтла можно перенести в { $shelf }
   *[other] { $count } прочитанных тайтлов можно перенести в { $shelf }
}
finished-explain = Вы прочитали их целиком, и они завершены. Из нынешних категорий они уйдут.
finished-why = Вы прочитали всё, и тайтл завершён.
# A hint on the button that moves one title.
finished-leaves = Он уйдёт из нынешних категорий
finished-move = Перенести в { $shelf }
finished-moved = Перенесено в { $shelf }.
finished-stay = Оставить здесь
finished-stay-all = Оставить все на своих местах
