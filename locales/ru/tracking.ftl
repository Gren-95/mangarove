# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = Вход
tracking-signing-in = Вход…
tracking-trackers = Трекеры
tracking-settings-intro = Списки чтения на этих сайтах обновляются сами по мере чтения. Связать тайтл с ними можно на его странице, в разделе «Прочее».
tracking-no-tracker-list = Suwayomi не сообщил, какие у него есть трекеры. Попробуйте позже.
tracking-none = В этом Suwayomi нет трекеров.
tracking-expired = Срок входа истёк. Войдите снова.
tracking-signed-in = Вход выполнен
tracking-not-signed-in = Вход не выполнен
tracking-sign-out = Выйти
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = Войти на { $tracker }
# The name to sign in with, as a hint in the field.
tracking-name = Имя
tracking-name-on = Имя на { $tracker }
tracking-password = Пароль
tracking-password-on = Пароль на { $tracker }
tracking-sign-in = Войти
tracking-kept-by-suwayomi = Имена, пароли и входы передаются в Suwayomi и хранятся там. Mangarove их не хранит.
tracking-sign-in-refused = Трекер не принял вход
tracking-password-refused = Трекер не принял имя или пароль

## A title's links, on its page under Other

tracking-heading = Трекинг
tracking-not-reached = До трекера не достучаться. Попробуйте позже.
tracking-no-records = Suwayomi не сообщил, что отслеживается. Попробуйте позже.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = Список чтения на AniList и других сайтах может обновляться сам: войдите в них в разделе { $link }.
tracking-sign-in-first-link = Настройки, Трекеры
tracking-find-on = Найти на { $tracker }
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, глава { $chapter }
tracking-summary-of = { $status }, глава { $chapter } из { $total }
tracking-summary-score = { $status }, глава { $chapter }, оценка { $score }
tracking-summary-of-score = { $status }, глава { $chapter } из { $total }, оценка { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = Срок входа в { $tracker } истёк, поэтому прогресс ждёт. { $link }.
tracking-sign-in-again = Войти снова
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = Вход в { $tracker } не выполнен, поэтому прогресс ждёт. { $link }.
tracking-behind = Здесь прочитано до главы { $chapter }, но { $tracker } ещё не получил это.
tracking-send-now = Отправить сейчас
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker } впереди: глава { $chapter }.
tracking-take-over = Отметить прочитанными здесь
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [1] Глава { $first } будет отмечена здесь прочитанной.
    [one] Здесь будет отмечена прочитанной { $count } глава, с { $first } по { $last }.
    [few] Здесь будут отмечены прочитанными { $count } главы, с { $first } по { $last }.
    [many] Здесь будут отмечены прочитанными { $count } глав, с { $first } по { $last }.
   *[other] Здесь будут отмечены прочитанными { $count } главы, с { $first } по { $last }.
}
tracking-change = Изменить
tracking-status = Статус
tracking-last-chapter = Последняя прочитанная глава
tracking-score = Оценка
# No score given.
tracking-score-none = Нет
# Dates of reading.
tracking-started = Начато
tracking-finished = Закончено
tracking-private-on = Скрыто на { $tracker }
tracking-save = Сохранить
tracking-read-again = Перечитать с данных { $tracker }
tracking-unlink = Отвязать

## Finding a title on a tracker

tracking-find = Найти
tracking-keep-private = Скрыть на { $tracker }
tracking-no-answer = { $tracker } не ответил. Попробуйте позже.
tracking-nothing-found = Ничего не найдено. Попробуйте другое название.
tracking-pick = Выберите именно этот тайтл. Пока выбора нет, ничего не связано.
tracking-best-match = Лучшее совпадение
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
    [one] { $count } глава
    [few] { $count } главы
    [many] { $count } глав
   *[other] { $count } главы
}
tracking-see-on = Открыть на { $tracker }
tracking-link = Связать

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = Сиквел
anilist-relation-prequel = Приквел
anilist-relation-parent = Основная история
anilist-relation-side-story = Побочная история
anilist-relation-spin-off = Спин-офф
anilist-relation-alternative = Другая версия
anilist-relation-character = Те же персонажи
anilist-relation-summary = Краткий пересказ
anilist-relation-compilation = Сборник
anilist-relation-contains = Часть этого
anilist-relation-source = Основано на
anilist-relation-adaptation = Адаптация
anilist-relation-other = Связано
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = выпуск завершён
anilist-status-releasing = ещё выходит
anilist-status-not-yet-released = выпуск ещё не начат
anilist-status-cancelled = выпуск отменён
anilist-status-hiatus = на перерыве
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = Выпуск завершён
anilist-status-releasing-alone = Ещё выходит
anilist-status-not-yet-released-alone = Выпуск ещё не начат
anilist-status-cancelled-alone = Выпуск отменён
anilist-status-hiatus-alone = На перерыве
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = Новелла
anilist-kind-one-shot = Ваншот
anilist-kind-manhwa = Манхва
anilist-kind-manhua = Маньхуа
anilist-kind-manga = Манга
