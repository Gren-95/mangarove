# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = Atrás
# The cover; it opens a larger view.
title-larger-cover = Portada ampliada
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = Empezar { $chapter }
title-continue = Continuar { $chapter }
# Every chapter is read: from the last one again.
title-reread = Releer { $chapter }
title-in-library = En la biblioteca
title-remove = Quitar
title-remove-question = ¿Quitar este título de tu biblioteca?
title-add = Añadir a la biblioteca
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = Parece que ya está en tu biblioteca:
# After a title in that list: the source it is read from.
title-already-from = de { $source }
title-source-not-installed = fuente no instalada
title-compare = Comparar
title-refresh = Actualizar
title-refresh-hint = Pedir capítulos nuevos a la fuente
title-share = Compartir
title-share-hint = Compartir o copiar el enlace
title-source-gone = La fuente de este título ya no está instalada, así que no recibe capítulos nuevos. Usa Mover para elegir otra.

## Tabs: About, Comments, Other

title-tabs = Más sobre este título
title-tab-about = Información
title-tab-comments = Comentarios
title-tab-other = Otros
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status } en { $source }
title-no-tags = Aún sin etiquetas.
title-tag-in-library = Títulos de tu biblioteca con la etiqueta { $tag }
# A small search button after a tag.
title-tag-in-source = { $tag } en esta fuente
title-tag-in-source-hint = Buscarla en esta fuente
# Unfolds the tags; $count is how many there are.
title-show-all = Mostrar las { $count }
title-show-fewer = Mostrar menos
# Unfold and fold a long text.
title-more = Más
title-less = Menos
title-no-description = La fuente no da ninguna descripción.
title-loading = Cargando…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = Las puntuaciones, reseñas e hilos del foro pueden venir de AniList. Actívalo en { $link }.
title-comments-off-link = Ajustes, en Automatización
title-move = Mover a otra fuente
title-open-at-source = Abrir en el sitio de la fuente
title-new-cover = Nueva portada
title-new-cover-hint = Obtener la portada que tiene ahora la fuente
title-categories = Categorías
title-note = Nota
title-note-hint = Una nota tuya sobre este título
title-edit-note = Editar
title-add-note = Añadir una nota
title-note-example = Por ejemplo: me quedé en el torneo
title-note-kept = Se guarda en Suwayomi, así que todos los dispositivos la muestran. La búsqueda de la biblioteca también busca en las notas.
title-cancel = Cancelar
title-save = Guardar
title-done = Listo
# The larger cover.
title-cover-of = Portada de { $title }
# The name of the file when the cover is saved.
title-cover-file = { $title } portada

## Where the text comes from, such as "From AniList"

title-from = De { $source }

## AniList: names and facts in the About tab

title-also-called = También llamado
title-all-names = Todos los nombres
title-fewer-names = Menos nombres
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $kind } de { $year }, { $status }
    [ky] { $kind } de { $year }
    [ks] { $kind }, { $status }
    [ys] De { $year }, { $status }
    [y] De { $year }
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = Historia y dibujo de { $names }
title-facts-story-and-art = Historia de { $story }, dibujo de { $art }
title-facts-story = Historia de { $names }
title-facts-art = Dibujo de { $names }
title-more-from-anilist = Más de AniList
title-description = Descripción
title-tags = Etiquetas
title-related = Títulos relacionados
title-similar = Títulos similares
title-search-sources = Buscar en tus fuentes
title-name-opens-search = Un nombre abre una búsqueda en tus fuentes.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = Puntuaciones, reseñas e hilos del foro sobre este título. Al buscarlo, su nombre se envía a AniList.
title-find-on-anilist = Buscar en AniList
title-mu-ask = El último capítulo publicado en cualquier sitio, y qué grupos traducen este título. Al buscarlo, su nombre se envía a MangaUpdates.
title-find-on-mu = Buscar en MangaUpdates
# $name is the name that was looked for.
title-anilist-none = AniList no conoce ningún título llamado { $name }.
title-mu-none = MangaUpdates no conoce ningún título llamado { $name }.
title-which = ¿Cuál de estos es?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# After a title found: other names it has.
title-candidate-also = también { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $kind } de { $year }
title-this-one = Este
title-another-name = Otro nombre que buscar
title-another-name-mu = Otro nombre que buscar en MangaUpdates
title-look-for-name = Buscar este nombre
title-not-on-anilist = No está en AniList
title-not-on-mu = No está en MangaUpdates
title-open-on-anilist = Abrir en AniList
title-open-on-mu = Abrir en MangaUpdates
title-not-this = ¿No es este título?
title-marked-not-on-anilist = Marcado como que no está en AniList.
title-marked-not-on-mu = Marcado como que no está en MangaUpdates.
title-look-again = Volver a buscar
title-anilist-down = AniList no respondió. El resto de Mangarove funciona como siempre; vuelve a intentarlo más tarde.
title-mu-down = MangaUpdates no respondió. El resto de Mangarove funciona como siempre; vuelve a intentarlo más tarde.
title-try-again = Reintentar

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = { $score } de puntuación media
title-readers = { $count } lectores
title-reviews = Reseñas
title-review = { $score }/100 de { $user }
title-review-helpful = { $score }/100 de { $user }, a { $helpful } de { $rated } les resultó útil
title-forum = Foro
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
    [one] { $replies } respuesta, la última { $when }
   *[other] { $replies } respuestas, la última { $when }
}
title-ago-today = hoy
title-ago-yesterday = ayer
title-ago-days = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
}
title-ago-months = { $count ->
    [one] hace { $count } mes
   *[other] hace { $count } meses
}
title-no-discussion = Aún no hay reseñas ni hilos.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = Último capítulo publicado: { $number }.
title-mu-newest-complete = Último capítulo publicado: { $number }, completo.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, en el { $newest }.
title-mu-behind-by = Tu fuente va { $count } por detrás
title-mu-has-it = Tu fuente lo tiene.
title-mu-no-number = MangaUpdates aún no conoce ningún número de capítulo.
# $groups is the list of groups.
title-mu-translated-by = Traducido por { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (ya no)
title-mu-releases = Últimas publicaciones
title-mu-release = Capítulo { $chapter }
title-mu-release-by = Capítulo { $chapter } de { $groups }

## A chapter with no web page

title-not-on-web = No está en la web
title-no-web-page = Este capítulo no tiene página web
title-no-web-address = Su fuente no da ninguna dirección web.
title-back-to-chapter = Volver al capítulo

## The chapter list

title-chapter-count = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count } mostrados
title-newest-first = Más recientes primero
title-oldest-first = Más antiguos primero
title-groups = Grupos
title-groups-hint = Elige y ordena los grupos que traducen este título
title-next-5 = Siguientes 5
title-next-5-hint = Descargar los 5 siguientes capítulos sin leer
title-all-unread = Todos sin leer
title-all-unread-hint = Descargar todos los capítulos sin leer
title-no-chapters = La fuente no devolvió ningún capítulo. Usa Actualizar para volver a pedirlos.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
    [one] { $count } capítulo de grupos ocultos no aparece.
   *[other] { $count } capítulos de grupos ocultos no aparecen.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
    [one] { $count } copia de otro grupo no aparece.
   *[other] { $count } copias de otros grupos no aparecen.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
    [one] Se omitió { $count } nota entre capítulos.
   *[other] Se omitieron { $count } notas entre capítulos.
}
title-show-notes = Mostrarlas
title-keep-notes = Mostrarlas siempre aquí
title-notes-kept = Las notas entre capítulos siempre aparecen para este título.
title-leave-notes-out = Omitirlas según los ajustes
title-all-read = Has leído todos los capítulos.
title-none-match = Ningún capítulo coincide con estos filtros.
# Where a chapter is missing.
title-look-elsewhere = Buscar en otras fuentes

## Order and filters of the chapter list

title-order = Orden
title-order-by = Ordenar por
title-by-source = Por orden de la fuente
title-by-number = Por número
title-by-date = Por fecha de subida
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = Sin leer
title-filter-bookmarked = Con marcador
title-filter-downloaded = Descargados
title-filter-device = En este dispositivo
title-select = Seleccionar
title-select-hint = Elige varios capítulos para cambiarlos a la vez
title-where-stopped = Donde me quedé
title-where-stopped-hint = Ir al capítulo que toca leer
# Short for chapter, in the field for a chapter number.
title-chapter-short = Cap.
title-go-to-number = Ir al número de capítulo
title-go-to = Ir al capítulo

## A chapter in the list

title-stopped-at-page = Te quedaste en la página { $page }
title-bookmarked = Con marcador
title-on-device = En este dispositivo
title-on-server = En el servidor
# A button that marks the chapter read or unread.
title-read-chapter = Leído: { $chapter }
title-read-or-unread = Leído o no leído
title-more-for = Más para { $chapter }

## Choosing several chapters

title-selected = Capítulos seleccionados
title-all-shown = Todos los mostrados
title-all-shown-hint = Seleccionar todos los capítulos mostrados
title-read = Leído
title-mark-read = Marcar como leído
title-unread = No leído
title-mark-unread = Marcar como no leído
title-bookmark = Marcador
title-unbookmark = Quitar marcador
title-remove-bookmarks = Quitar marcadores
title-download = Descargar
title-download-to-server = Descargar en el servidor
title-keep-here = Guardar aquí
title-keep-on-device = Guardar en este dispositivo
title-delete = Borrar
title-delete-from-server = Borrar del servidor

## The groups of a title

title-groups-about = Cuando un capítulo viene de varios grupos, la lectura sigue con el último grupo leído. Si no tiene copia, se elige el primer grupo de esta lista. Los grupos ocultos no aparecen en la lista, la lectura ni los recuentos.
# Chapters with no group named by the source.
title-no-group = Grupo sin nombre
title-group-up = Subir { $group }
title-group-down = Bajar { $group }
title-reset = Restablecer

## The menu of a chapter

title-chapter = Capítulo
title-remove-bookmark = Quitar marcador
title-keep-next-5 = Guardar este y los 4 siguientes en este dispositivo
title-drop-from-device = Quitar de este dispositivo
title-read-before = Marcar como leídos todos los capítulos anteriores

## In scripts

js-title-show-notes = Mostrarlas
js-title-hide-notes = Ocultarlas
js-title-failed = No funcionó. Vuelve a intentarlo.
js-title-added = Añadido a tu biblioteca.
js-title-removed = Quitado de tu biblioteca.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }: marcado como leído
js-title-done-unread = { $name }: marcado como no leído
js-title-done-bookmark = { $name }: marcador añadido
js-title-done-unbookmark = { $name }: marcador quitado
js-title-done-delete = { $name }: borrado del servidor
js-title-done-download = { $name }: en cola para descargar
js-title-marked-read = { $n ->
    [one] { $n } capítulo marcado como leído
   *[other] { $n } capítulos marcados como leídos
}
js-title-no-such-chapter = Aquí no hay ningún capítulo así.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
    [one] { $n } capítulo
   *[other] { $n } capítulos
}
js-title-delete-question = { $n ->
    [one] ¿Borrar { $n } capítulo del servidor?
   *[other] ¿Borrar { $n } capítulos del servidor?
}
js-title-delete = Borrar
js-title-download-question = { $n ->
    [one] ¿Descargar { $n } capítulo en el servidor?
   *[other] ¿Descargar { $n } capítulos en el servidor?
}
js-title-download = Descargar
js-title-edit-note = Editar
js-title-add-note = Añadir una nota
js-title-note-saved = Nota guardada
js-title-note-removed = Nota quitada
js-title-link-copied = Enlace copiado
js-title-copy-link = Copia el enlace:
js-title-done = Listo
js-title-new-cover = La portada es nueva
js-title-discussion-failed = No se cargó la discusión.
js-title-mu-failed = No se cargó lo que sabe MangaUpdates.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = Marcarlos como leídos
js-title-unlink-question = ¿Desvincular este título de { $name }? El progreso ya no se enviará allí.
js-title-unlink = Desvincular
js-title-remove-there-question = ¿Quitarlo también de tu lista en { $name }?
js-title-remove-there = Quitarlo allí también
js-title-keep-there = Dejarlo allí

## Favourites

title-favourite = Favorito
title-favourite-hint = Marcar o desmarcar este título como favorito. Sigue en sus categorías.
