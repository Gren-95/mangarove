# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = Novedades
lists-updates-none-unread = No hay capítulos sin leer aquí.
lists-updates-none = Aún no hay capítulos nuevos. Usa Buscar ahora para buscarlos.
lists-show-older = Mostrar anteriores
lists-unread-only = Solo sin leer
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (leído)
# After the chapters shown of a title: how many more there are.
lists-more = { $count } más
lists-titles = { $count ->
    [one] { $count } título
   *[other] { $count } títulos
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first } a { $last }
lists-all-chapters = { $count ->
    [one] { $count } capítulo
   *[other] Los { $count } capítulos
}
lists-read = Leer
lists-read-again = Releer
# Headings of the days in Updates and History.
lists-today = Hoy
lists-yesterday = Ayer

## Checking for new chapters, at the top of Updates

lists-checking = Buscando { $finished } de { $total }
lists-stuck = Sin avance desde hace { $time }: esperando a { $title } ({ $source }).
lists-stuck-unknown = Sin avance desde hace { $time }.
lists-stuck-hint = Una fuente que nunca responde retiene sus otros títulos, y Suwayomi no se rinde con ella. Detén la comprobación; si vuelve a pasar, reinicia Suwayomi.
# $date is like "1 Dec, 14:05".
lists-last-checked = Última búsqueda: { $date }
lists-not-checked = Aún sin buscar
lists-check-now = Buscar ahora
lists-check-stop = Parar
lists-failed = { $count ->
    [one] No se pudo comprobar { $count } título
   *[other] No se pudieron comprobar { $count } títulos
}
lists-failed-move-all = Moverlos todos
lists-failed-move = Mover

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = Qué se comprueba y cada cuánto
# Next to the heading above, after a dot.
lists-checked-never = nunca por sí solo
lists-checked-every = cada { $hours } horas
# $date is like "1 Dec, 14:05".
lists-checked-every-next = cada { $hours } horas, la próxima hacia el { $date }
lists-checked-in-suwayomi = Son ajustes de Suwayomi, así que también cuentan allí.
lists-check-by-itself = Buscar por sí solo
# Choices for how often Suwayomi checks.
lists-check-never = Nunca
lists-check-daily = A diario
lists-check-weekly = Semanalmente
lists-check-every = Cada { $hours } horas
lists-leave-out = Omitir los títulos que estén
lists-leave-out-completed = Finalizados
lists-leave-out-not-started = Sin empezar
lists-leave-out-unread = Aún con capítulos sin leer
lists-categories = Categorías
# A button next to each category.
lists-check-category = Buscar
lists-check-only = Buscar ahora solo en { $category }
lists-skipped = Omitidos en la última búsqueda
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = en { $category }, que nunca se comprueba
lists-skipped-completed = finalizado
lists-skipped-not-started = sin empezar
lists-skipped-unread = tiene capítulos sin leer
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = No está en la biblioteca
lists-skipped-by-suwayomi = Omitido por Suwayomi

## History and Bookmarks

lists-history = Historial
lists-history-none = Aquí aparecen los capítulos que lees.
lists-continue = Continuar { $title }
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, página { $page }
lists-bookmarks = Marcadores
lists-bookmarks-none = Marca un capítulo desde su menú o desde el lector para encontrarlo aquí.

## Scripts on these pages

js-lists-failed = No funcionó. Vuelve a intentarlo.

## Statistics

stats-title = Estadísticas
# Under the big numbers at the top; $count is that number.
stats-this-week = capítulos esta semana
stats-this-month = este mes
stats-last-week = { $count } la semana pasada
stats-last-month = { $count } el mes pasado
stats-total = leídos en total
stats-finished = { $count ->
    [one] título terminado
   *[other] títulos terminados
}
stats-streak = { $count ->
    [one] Leíste algo { $count } día seguido.
   *[other] Leíste algo { $count } días seguidos.
}
stats-chart-days = Capítulos leídos cada día, últimos { $days } días
stats-chart-weeks = Capítulos leídos cada semana, últimas { $weeks } semanas
stats-chart-months = Capítulos leídos cada mes, últimos { $months } meses
stats-group-by = Agrupar por
stats-by-day = Día
stats-by-week = Semana
stats-by-month = Mes
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }: { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = Semana del { $date }: { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# $from and $to are like "14:00".
stats-bar-hour = De { $from } a { $to }: { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
stats-today = Hoy
stats-nothing-in-time = Aún no se ha leído nada en este periodo.
stats-as-table = Mostrar como tabla
# Column headings of the tables under the charts.
stats-column-chapters = Capítulos
stats-column-hour = Hora
stats-by-hour = Por hora del día
stats-by-weekday = Por día de la semana
stats-top-titles = Más leídos
stats-top-sources = Fuentes más leídas
stats-top-tags = Etiquetas más leídas
stats-nothing-yet = Aún no has leído nada.
stats-only-last-reading = Suwayomi solo guarda la última vez que se leyó cada capítulo. Un capítulo releído cuenta en ese día posterior, y las lecturas anteriores no se cuentan.
stats-marked-together = Los capítulos marcados como leídos de una vez cuentan en los totales y las listas, pero no en los gráficos, porque no se sabe cuándo se leyeron.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = Calendario
calendar-which-titles = Qué títulos
calendar-whole-library = Toda la biblioteca
calendar-estimated = Las fuentes no publican fechas, así que los próximos capítulos se estiman a partir de los anteriores.
# $time is like "14:05".
calendar-worked-out = Calculado a las { $time }.
calendar-legend = Cómo leer las portadas
calendar-legend-sure = cumple su día
calendar-legend-rough = más o menos entonces
calendar-legend-out = publicado
calendar-this-week = Esta semana
calendar-earlier-this-week = Antes esta semana
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = Semanas
calendar-previous-week = Semana anterior
calendar-next-week = Semana siguiente
calendar-week-range = Del { $from } al { $to }
calendar-week-empty = Esta semana no salió nada ni se espera nada.
# Over today's column, in place of the weekday.
calendar-today-heading = Hoy
calendar-nothing-due = Nada previsto
calendar-nothing = Aún ningún título sale con la regularidad suficiente para estimarlo. Los títulos necesitan antes unas cuantas publicaciones.
calendar-late = Se esperaba antes
calendar-days-late = { $count ->
    [one] { $count } día de retraso
   *[other] { $count } días de retraso
}
# What is expected of a title.
calendar-chapter = Capítulo { $number }
calendar-next-chapter = Próximo capítulo
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# A chapter that came out, for screen readers.
calendar-out = publicado

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = más o menos entonces
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = cada { $weekday }
calendar-every-weeks = cada { $count } semanas
calendar-every-days = cada { $count } días
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }, cada { $count } días
calendar-around-day = aprox. { $day }
calendar-today = hoy
calendar-tomorrow = mañana
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = Próximo capítulo: { $when }
calendar-next-late = Próximo capítulo: se esperaba antes, { $day }

## On this device

offline-title = En este dispositivo
# After the reason there is no connection, such as "This device has no network."
offline-still-works = Puedes leer lo que tienes guardado aquí; tu progreso se envía más tarde.
offline-try-again = Reintentar
offline-lost-title = Sin conexión
offline-lost-waiting = La página se abrirá sola cuando el servidor responda. Las páginas que ya abriste siguen en el menú, tal como estaban.
offline-empty = Aún no hay nada aquí. Abre el menú de un capítulo y elige Guardar en este dispositivo.
offline-remove-read = Quitar capítulos leídos
offline-remove = Quitar de este dispositivo
offline-space = Espacio en este dispositivo
offline-limit = Guardar como máximo
offline-no-limit = Sin límite
offline-when-full = Al llegar a ese límite
offline-full-stop = Parar y avisar
offline-full-oldest = Quitar los leídos más antiguos
offline-drop-read = Quitar un capítulo de este dispositivo cuando se haya leído

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove se ha mudado
offline-moved-heading = Mangarove tiene una dirección nueva
offline-moved-text = Te llevamos allí ahora. Los capítulos guardados en este dispositivo se quedan en la dirección antigua; vuelve a guardarlos allí.
offline-moved-go = Ir ahora

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = Este dispositivo no tiene espacio para guardar eso. Quita algunos capítulos guardados en él.
js-lists-device-full = No queda espacio en este dispositivo.
# While a chapter is saved: $done of $total pages.
js-lists-saving = Guardando { $name }: { $done } de { $total }
js-lists-cannot-keep = Este navegador no puede guardar capítulos.
js-lists-limit-reached = Se alcanzó el límite de este dispositivo. Cámbialo en En este dispositivo.
js-lists-limit-reached-some = Se alcanzó el límite de este dispositivo: se guardaron { $kept } de { $count } capítulos. Cámbialo en En este dispositivo.
js-lists-saved = { $n ->
    [one] Guardado en este dispositivo
   *[other] { $n } capítulos guardados en este dispositivo
}
js-lists-saving-stopped = Se detuvo el guardado. Se guardaron { $kept } de { $count } capítulos.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
    [one] { $count } capítulo, { $size }
   *[other] { $count } capítulos, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = { $kept } guardados.
js-lists-space-limit = { $kept } guardados de { $limit } como máximo.
js-lists-space-left = { $kept } guardados, quedan { $left } para este sitio.
js-lists-space-limit-left = { $kept } guardados de { $limit } como máximo, quedan { $left } para este sitio.
# Why the page asked for could not be loaded.
js-lists-offline-network = Este dispositivo no tiene red.
js-lists-offline-unreachable = No se puede llegar al servidor. Fuera de casa, puede que la VPN esté desactivada.
js-lists-offline-down = El servidor responde, pero Mangarove no está en marcha.
js-lists-offline-slow = El servidor tarda demasiado.
js-lists-copy = Así estaba la página: { $when }.
js-lists-try-again = Reintentar
js-lists-lost-kept = Leer lo guardado aquí ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = Sin red. Los capítulos guardados en este dispositivo siguen abriéndose.
js-lists-connection-unreachable = No se puede llegar al servidor. Los capítulos guardados en este dispositivo siguen abriéndose.
js-lists-connection-suwayomi = Suwayomi no responde. Las páginas ya abiertas siguen funcionando.
js-lists-connection-signin = Tu sesión ha terminado.
js-lists-sign-in = Iniciar sesión
js-lists-connection-ok = Mangarove y Suwayomi responden.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = Conexión, comprobada a las { $time }: { $state }

## Categories, a section of Settings

categories-title = Categorías
categories-kept-in-suwayomi = Se guardan en Suwayomi, para todos los dispositivos.
categories-new = Nueva categoría
categories-add = Añadir
categories-none = Añade una categoría para ordenar tu biblioteca.
categories-choose-icon = Elegir un icono
categories-is-private = Privada: sus títulos quedan ocultos hasta que se muestren
categories-make-private = Hacer privada
categories-order = Orden de { $category }
categories-order-hint = Arrastra o usa las flechas arriba y abajo
categories-more = Más de { $category }
categories-not-private = Dejar de ser privada
categories-use-finished = Usar para títulos terminados
categories-not-finished = Dejar de usar para títulos terminados
categories-is-finished = Para títulos terminados
categories-rename = Renombrar
categories-delete = Borrar
# The dialog for choosing the icon of a category.
categories-icon = Icono
categories-icon-where = Se muestra junto a la categoría en el menú.
categories-no-icon = Sin icono
js-lists-category-new-name = Nuevo nombre para { $name }
js-lists-category-rename = Renombrar
js-lists-category-delete-sure = ¿Borrar "{ $name }"? Sus títulos se quedan en tu biblioteca.
js-lists-category-delete = Borrar
js-lists-category-icon-for = Icono para { $name }

## Private categories, a section of Settings

privacy-title = Categorías privadas
privacy-about = Los títulos de una categoría privada no aparecen en la biblioteca, Novedades, Historial, Marcadores, Descargas, feeds ni mensajes hasta que elijas Mostrar privadas en el menú. Marca una categoría como privada con el candado que tiene al lado en Categorías.
privacy-no-protection = Esto oculta cosas en una pantalla compartida. No es una protección: una vez mostrados, los títulos se envían como siempre, y Suwayomi lo muestra todo.
privacy-change-pin = Cambiar el PIN
privacy-ask-pin = Pedir un PIN antes de mostrarlas
privacy-new-pin = PIN nuevo
privacy-pin = PIN
privacy-save = Guardar
privacy-no-pin = Sin PIN
privacy-show-first = Muestra primero las categorías privadas para cambiar esto.
js-lists-category-moved = { $name } es ahora la número { $place }
