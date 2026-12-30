# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = Назад
# The cover; it opens a larger view.
title-larger-cover = Увеличить обложку
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = Начать: { $chapter }
title-continue = Продолжить: { $chapter }
# Every chapter is read: from the last one again.
title-reread = Перечитать: { $chapter }
title-in-library = В библиотеке
title-remove = Убрать
title-remove-question = Убрать этот тайтл из библиотеки?
title-add = В библиотеку
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = Похоже, он уже есть в библиотеке:
# After a title in that list: the source it is read from.
title-already-from = из { $source }
title-source-not-installed = источник не установлен
title-compare = Сравнить
title-refresh = Обновить
title-refresh-hint = Запросить у источника новые главы
title-share = Поделиться
title-share-hint = Поделиться ссылкой или скопировать её
title-source-gone = Источник этого тайтла больше не установлен, поэтому новых глав не будет. Через «Перенести» можно выбрать другой.

## Tabs: About, Comments, Other

title-tabs = Ещё об этом тайтле
title-tab-about = Описание
title-tab-comments = Отзывы
title-tab-other = Прочее
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status }, { $source }
title-no-tags = Тегов пока нет.
title-tag-in-library = Тайтлы в библиотеке с тегом { $tag }
# A small search button after a tag.
title-tag-in-source = { $tag } в этом источнике
title-tag-in-source-hint = Поискать в этом источнике
# Unfolds the tags; $count is how many there are.
title-show-all = Показать все ({ $count })
title-show-fewer = Свернуть
# Unfold and fold a long text.
title-more = Ещё
title-less = Свернуть
title-no-description = Источник не даёт описания.
title-loading = Загрузка…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = Оценки, рецензии и обсуждения на форуме можно брать с AniList. Это включается в разделе { $link }.
title-comments-off-link = Настройки, Автоматизация
title-move = Перенести на другой источник
title-open-at-source = Открыть на сайте источника
title-new-cover = Новая обложка
title-new-cover-hint = Взять текущую обложку источника
title-categories = Категории
title-note = Заметка
title-note-hint = Своя заметка об этом тайтле
title-edit-note = Изменить
title-add-note = Добавить заметку
title-note-example = Например: дочитано до турнира
title-note-kept = Хранится в Suwayomi, поэтому видна на всех устройствах. Поиск по библиотеке ищет и в заметках.
title-cancel = Отмена
title-save = Сохранить
title-done = Готово
# The larger cover.
title-cover-of = Обложка: { $title }
# The name of the file when the cover is saved.
title-cover-file = { $title }, обложка

## Where the text comes from, such as "From AniList"

title-from = Из { $source }

## AniList: names and facts in the About tab

title-also-called = Другие названия
title-all-names = Все названия
title-fewer-names = Меньше названий
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $kind } с { $year } года, { $status }
    [ky] { $kind } с { $year } года
    [ks] { $kind }, { $status }
    [ys] С { $year } года, { $status }
    [y] С { $year } года
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = Сюжет и рисунок: { $names }
title-facts-story-and-art = Сюжет: { $story }, рисунок: { $art }
title-facts-story = Сюжет: { $names }
title-facts-art = Рисунок: { $names }
title-more-from-anilist = Ещё с AniList
title-description = Описание
title-tags = Теги
title-related = Связанные тайтлы
title-similar = Похожие тайтлы
title-search-sources = Искать в источниках
title-name-opens-search = Нажатие на название запускает поиск в источниках.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = Оценки, рецензии и обсуждения этого тайтла на форуме. Для поиска его название отправляется на AniList.
title-find-on-anilist = Найти на AniList
title-mu-ask = Самая новая глава, вышедшая где угодно, и какие группы переводят этот тайтл. Для поиска его название отправляется на MangaUpdates.
title-find-on-mu = Найти на MangaUpdates
# $name is the name that was looked for.
title-anilist-none = На AniList нет тайтла с названием { $name }.
title-mu-none = На MangaUpdates нет тайтла с названием { $name }.
title-which = Какой из них нужный?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
}
# After a title found: other names it has.
title-candidate-also = также { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $kind }, { $year }
title-this-one = Этот
title-another-name = Искать под другим названием
title-another-name-mu = Искать на MangaUpdates под другим названием
title-look-for-name = Искать это название
title-not-on-anilist = Его нет на AniList
title-not-on-mu = Его нет на MangaUpdates
title-open-on-anilist = Открыть на AniList
title-open-on-mu = Открыть на MangaUpdates
title-not-this = Не тот тайтл?
title-marked-not-on-anilist = Отмечено: нет на AniList.
title-marked-not-on-mu = Отмечено: нет на MangaUpdates.
title-look-again = Искать снова
title-anilist-down = AniList не ответил. Остальной Mangarove работает как обычно; попробуйте позже.
title-mu-down = MangaUpdates не ответил. Остальной Mangarove работает как обычно; попробуйте позже.
title-try-again = Повторить

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = Средняя оценка { $score }
title-readers = { $count ->
    [one] { $count } читатель
    [few] { $count } читателя
    [many] { $count } читателей
   *[other] { $count } читателя
}
title-reviews = Рецензии
title-review = { $score }/100, автор { $user }
title-review-helpful = { $score }/100, автор { $user }, полезно для { $helpful } из { $rated }
title-forum = Форум
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
    [one] { $replies } ответ, последний { $when }
    [few] { $replies } ответа, последний { $when }
    [many] { $replies } ответов, последний { $when }
   *[other] { $replies } ответа, последний { $when }
}
title-ago-today = сегодня
title-ago-yesterday = вчера
title-ago-days = { $count ->
    [one] { $count } день назад
    [few] { $count } дня назад
    [many] { $count } дней назад
   *[other] { $count } дня назад
}
title-ago-months = { $count ->
    [one] { $count } месяц назад
    [few] { $count } месяца назад
    [many] { $count } месяцев назад
   *[other] { $count } месяца назад
}
title-no-discussion = Рецензий и обсуждений пока нет.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = Самая новая глава: { $number }.
title-mu-newest-complete = Самая новая глава: { $number }, выпуск завершён.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, у него { $newest }.
title-mu-behind-by = { $count ->
    [one] Источник отстаёт на { $count } главу
    [few] Источник отстаёт на { $count } главы
    [many] Источник отстаёт на { $count } глав
   *[other] Источник отстаёт на { $count } главы
}
title-mu-has-it = У источника она есть.
title-mu-no-number = MangaUpdates пока не знает номера главы.
# $groups is the list of groups.
title-mu-translated-by = Переводят: { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (больше нет)
title-mu-releases = Последние релизы
title-mu-release = Глава { $chapter }
title-mu-release-by = Глава { $chapter }, { $groups }

## A chapter with no web page

title-not-on-web = Нет в сети
title-no-web-page = У этой главы нет веб-страницы
title-no-web-address = Источник не даёт её адреса в сети.
title-back-to-chapter = Назад к главе

## The chapter list

title-chapter-count = { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = показано: { $count }
title-newest-first = Сначала новые
title-oldest-first = Сначала старые
title-groups = Группы
title-groups-hint = Выбрать группы, которые переводят этот тайтл, и их порядок
title-next-5 = Следующие 5
title-next-5-hint = Скачать следующие 5 непрочитанных глав
title-all-unread = Все непрочитанные
title-all-unread-hint = Скачать все непрочитанные главы
title-no-chapters = Источник не вернул ни одной главы. Нажмите «Обновить», чтобы запросить снова.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
    [one] { $count } глава скрытых групп не показана.
    [few] { $count } главы скрытых групп не показаны.
    [many] { $count } глав скрытых групп не показано.
   *[other] { $count } главы скрытых групп не показано.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
    [one] { $count } копия другой группы не показана.
    [few] { $count } копии других групп не показаны.
    [many] { $count } копий других групп не показано.
   *[other] { $count } копии других групп не показано.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
    [one] { $count } заметка между главами скрыта.
    [few] { $count } заметки между главами скрыты.
    [many] { $count } заметок между главами скрыто.
   *[other] { $count } заметки между главами скрыто.
}
title-show-notes = Показать
title-keep-notes = Всегда показывать здесь
title-notes-kept = Заметки между главами всегда показываются для этого тайтла.
title-leave-notes-out = Скрывать, как настроено
title-all-read = Все главы прочитаны.
title-none-match = Нет глав под эти фильтры.
# Where a chapter is missing.
title-look-elsewhere = Поискать в других источниках

## Order and filters of the chapter list

title-order = Порядок
title-order-by = Сортировка
title-by-source = Как у источника
title-by-number = По номеру
title-by-date = По дате выхода
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = Не прочитано
title-filter-bookmarked = В закладках
title-filter-downloaded = Скачано
title-filter-device = На этом устройстве
title-select = Выбрать
title-select-hint = Выбрать несколько глав, чтобы изменить их разом
title-where-stopped = Где остановились
title-where-stopped-hint = Прокрутить к главе, которую читать следующей
# Short for chapter, in the field for a chapter number.
title-chapter-short = Гл.
title-go-to-number = Перейти к главе по номеру
title-go-to = Перейти к главе

## A chapter in the list

title-stopped-at-page = Остановка на странице { $page }
title-bookmarked = В закладках
title-on-device = На этом устройстве
title-on-server = На сервере
# A button that marks the chapter read or unread.
title-read-chapter = Прочитано: { $chapter }
title-read-or-unread = Прочитано или нет
title-more-for = Ещё для: { $chapter }

## Choosing several chapters

title-selected = Выбранные главы
title-all-shown = Все показанные
title-all-shown-hint = Выбрать все показанные главы
title-read = Прочитано
title-mark-read = Отметить прочитанными
title-unread = Не прочитано
title-mark-unread = Отметить непрочитанными
title-bookmark = В закладки
title-unbookmark = Из закладок
title-remove-bookmarks = Удалить закладки
title-download = Скачать
title-download-to-server = Скачать на сервер
title-keep-here = Хранить здесь
title-keep-on-device = Сохранить на этом устройстве
title-delete = Удалить
title-delete-from-server = Удалить с сервера

## The groups of a title

title-groups-about = Если глава есть от нескольких групп, чтение продолжается с группой, которую читали последней. Если у неё нет этой главы, берётся первая группа из этого списка. Скрытые группы не попадают в список, чтение и подсчёты.
# Chapters with no group named by the source.
title-no-group = Группа не указана
title-group-up = Переместить { $group } выше
title-group-down = Переместить { $group } ниже
title-reset = Сбросить

## The menu of a chapter

title-chapter = Глава
title-remove-bookmark = Удалить закладку
title-keep-next-5 = Сохранить эту и 4 следующие на этом устройстве
title-drop-from-device = Удалить с этого устройства
title-read-before = Отметить все предыдущие главы прочитанными

## In scripts

js-title-show-notes = Показать
js-title-hide-notes = Скрыть
js-title-failed = Не получилось. Попробуйте ещё раз.
js-title-added = Добавлено в библиотеку.
js-title-removed = Убрано из библиотеки.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }: прочитано
js-title-done-unread = { $name }: не прочитано
js-title-done-bookmark = { $name }: в закладках
js-title-done-unbookmark = { $name }: закладка удалена
js-title-done-delete = { $name }: удалено с сервера
js-title-done-download = { $name }: в очереди на загрузку
js-title-marked-read = { $n ->
    [one] { $n } глава отмечена прочитанной
    [few] { $n } главы отмечены прочитанными
    [many] { $n } глав отмечено прочитанными
   *[other] { $n } главы отмечено прочитанными
}
js-title-no-such-chapter = Такой главы здесь нет.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
    [one] { $n } глава
    [few] { $n } главы
    [many] { $n } глав
   *[other] { $n } главы
}
js-title-delete-question = { $n ->
    [one] Удалить { $n } главу с сервера?
    [few] Удалить { $n } главы с сервера?
    [many] Удалить { $n } глав с сервера?
   *[other] Удалить { $n } главы с сервера?
}
js-title-delete = Удалить
js-title-download-question = { $n ->
    [one] Скачать { $n } главу на сервер?
    [few] Скачать { $n } главы на сервер?
    [many] Скачать { $n } глав на сервер?
   *[other] Скачать { $n } главы на сервер?
}
js-title-download = Скачать
js-title-edit-note = Изменить
js-title-add-note = Добавить заметку
js-title-note-saved = Заметка сохранена
js-title-note-removed = Заметка удалена
js-title-link-copied = Ссылка скопирована
js-title-copy-link = Скопируйте ссылку:
js-title-done = Готово
js-title-new-cover = Обложка обновлена
js-title-discussion-failed = Обсуждение не загрузилось.
js-title-mu-failed = Данные MangaUpdates не загрузились.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = Отметить прочитанными
js-title-unlink-question = Отвязать этот тайтл от { $name }? Прогресс туда больше не будет отправляться.
js-title-unlink = Отвязать
js-title-remove-there-question = Убрать его и из списка на { $name }?
js-title-remove-there = Убрать и там
js-title-keep-there = Оставить там

## Favourites

title-favourite = Избранное
title-favourite-hint = Добавить этот тайтл в избранное или убрать из него. Он остаётся в своих категориях.
