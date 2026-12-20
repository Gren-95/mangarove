# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = Назад
reader-chapters = Главы
reader-auto = Автопрокрутка
# Tooltip; (s) is the key for it.
reader-auto-key = Автопрокрутка (s)
reader-bookmark = Добавить главу в закладки
# Tooltip of the bookmark button.
reader-bookmark-short = В закладки
reader-keep = Сохранить на этом устройстве
reader-full = Во весь экран
# Tooltip; (f) is the key for it.
reader-full-key = Во весь экран (f)
reader-settings = Настройки
reader-previous = Предыдущая глава
reader-next = Следующая глава
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = Главы и страницы
# Tooltip of the page count; (c) is the key for it.
reader-count-key = Главы (c)

## At the end of the last chapter

reader-end-finished = Тайтл дочитан.
reader-end-latest = Это была последняя глава.

## Pages and chapters that did not load

reader-failed-page = Страница не загрузилась
reader-try-again = Повторить
reader-try-all-again = Повторить все
reader-stuck = Следующая глава не загрузилась.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = Автопрокрутка
reader-auto-stop = Остановить прокрутку
# Tooltips; the key is in brackets.
reader-auto-stop-key = Стоп (s)
reader-slower = Медленнее
reader-slower-key = Медленнее (-)
reader-faster = Быстрее
reader-faster-key = Быстрее (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = Как читать
reader-hint-bars = Нажмите на страницу, чтобы показать или скрыть панели.
reader-hint-count = Нажмите на счётчик страниц, чтобы открыть главы.
reader-hint-gear = Под шестерёнкой настройки и сохранение глав на этом устройстве.
reader-hints-done = Понятно

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = Перейти к странице, сохранить её или поделиться (g)
reader-page = Страница
reader-close = Закрыть
reader-go-to-page = Перейти к странице
reader-go = Перейти
reader-save-page = Сохранить страницу
reader-share-page = Поделиться страницей
reader-page-error = Не удалось получить страницу. Попробуйте ещё раз.

## Keyboard shortcuts, the list opened with ?

reader-keys = Сочетания клавиш
reader-key-next = Следующая глава
reader-key-previous = Предыдущая глава
reader-key-turn = В постраничном режиме: перелистнуть
reader-key-down = Прокрутить вниз
reader-key-zoom = Увеличить, уменьшить, сбросить
reader-key-auto = Автопрокрутка или стоп
reader-key-speed = При автопрокрутке: быстрее, медленнее
reader-key-chapters = Главы
reader-key-page = Перейти к странице
reader-key-full = Во весь экран
reader-key-bookmark = Добавить главу в закладки
reader-key-back = Назад к тайтлу
reader-key-list = Этот список
reader-zoom-note = Масштаб меняется и двумя пальцами, двойным нажатием или колёсиком мыши с Ctrl.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = Группа не указана
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = Также от
# Description of a page picture for screen readers.
reader-page-alt = Страница { $page } из { $total }
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = У этого источника нет главы { $first }.
reader-gap-many = У этого источника нет глав с { $first } по { $last }.
reader-other-sources = Поискать в других источниках

## A chapter that did not open

reader-source-said = Ответ источника: { $cause }
reader-update-offer = Для этого источника есть обновление. Часто оно это исправляет.
reader-update = Обновить
reader-refresh = Обновить список глав
reader-open-title = Открыть тайтл
reader-move = Перенести на другой источник
# Back to the title's page.
reader-title = Тайтл
reader-library = В библиотеку
reader-skip = Перейти к следующей главе
reader-refresh-on-title = Обновить список глав на странице тайтла

## Texts the reader's script fills in

js-reader-page-retrying = Страница { $n } не загрузилась. Повтор…
js-reader-page-failed = Страница { $n } не загрузилась
js-reader-page-loading = Загрузка страницы { $n }…
js-reader-not-on-device = Следующей главы нет на этом устройстве.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }: страница { $page } из { $total }, главы
js-reader-count-pair = { $shown }: страницы { $first } и { $second } из { $total }, главы
js-reader-bookmarked = Добавлено в закладки
js-reader-bookmark-removed = Закладка удалена
js-reader-failed = Не получилось. Попробуйте ещё раз.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/мин
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, страница { $page } из { $total }
js-reader-go-to-page = Перейти к странице (от 1 до { $total })
