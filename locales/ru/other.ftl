# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [1] Нет главы { $first }
   *[other] Нет глав с { $first } по { $last }
}

## Saved searches, under Browse

other-search-needs-name = У сохранённого поиска должно быть название
other-searches-at-most = Можно сохранить не больше { $most } поисков

## Favourites

favourites-title = Избранное
favourites-shown-as = Показывать избранное
favourites-by-category = По категориям
favourites-together = Все вместе
favourites-none = Избранного пока нет. Отметьте тайтл звёздочкой на его странице или выберите несколько в библиотеке через «Выбрать».
favourites-suwayomi-note = Избранное хранит Mangarove. Suwayomi и другие приложения для него избранное не показывают.

## The setup walkthrough, on a first start

setup-title = Настройка Mangarove
setup-step = Шаг { $step } из { $steps }
setup-welcome = Добро пожаловать в Mangarove
setup-welcome-text = Несколько вопросов перед началом. В каждом уже выбран вариант, и всё можно изменить позже в настройках.
setup-device-note = Язык и тема хранятся на этом устройстве, так что у каждого телефона или компьютера могут быть свои.
setup-favourites = Избранное
setup-favourites-text = Отмечайте самые любимые тайтлы звёздочкой. У них появится свой ряд в каждой категории, фильтр и страница, которая собирает их из всех категорий, с новыми главами в начале. Тайтл остаётся в своих категориях.
setup-other-sites = Подробности с других сайтов
setup-other-sites-text = На странице тайтла могут быть обсуждения, другие названия и подробности с AniList, а также самая новая глава и группы с MangaUpdates. Чтобы их найти, Mangarove отправляет этим сайтам названия ваших тайтлов.
setup-ready = Готово
setup-ready-text = Вот и всё. Добавьте источники в разделе «Обзор», чтобы находить тайтлы, а в настройках есть загрузка глав заранее, сообщения о новых главах и многое другое.
setup-back = Назад
setup-next = Далее
setup-finish = Начать чтение

## Background work: a line in the menu, and pages that wait for it

work-dismiss = Скрыть это сообщение
work-refreshing-one = Обновление: { $title }
work-refreshing = Обновление тайтлов: { $done } из { $total }
work-refreshed = { $count ->
    [one] Обновлён { $count } тайтл
    [few] Обновлено { $count } тайтла
    [many] Обновлено { $count } тайтлов
   *[other] Обновлено { $count } тайтла
}
work-refresh-failed = { $count ->
    [one] { $count } из { $total } не обновлён: { $reason }
    [few] { $count } из { $total } не обновлены: { $reason }
    [many] { $count } из { $total } не обновлены: { $reason }
   *[other] { $count } из { $total } не обновлены: { $reason }
}
work-refresh-failed-one = Не обновлено: { $reason }
work-refresh-failed-named = Не обновлено: { $title }. { $reason }
work-moving = Перенос: { $title }
work-moving-a-title = Перенос тайтла
work-moved = Перенесено на новый источник
work-move-failed = Не перенесено: { $reason }
work-looking = Запрос новых источников у репозиториев
work-looked = Список источников актуален
work-look-failed = Репозитории не ответили: { $reason }
work-downloading = Скачивание глав: { $done } из { $total }
work-downloaded = Загрузки завершены
work-wait-details = Получение данных и глав из { $source }
work-wait-chapters = Получение глав из { $source }
work-wait-note = Работа продолжится, даже если вы уйдёте со страницы, а прогресс виден в меню.
