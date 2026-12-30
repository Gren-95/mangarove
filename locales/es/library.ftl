# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = Biblioteca
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
    [one] Buscar en { $count } título
   *[other] Buscar en { $count } títulos
}
library-search-label = Buscar títulos
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = Todo
library-categories = Categorías
library-edit-categories = Editar categorías
library-select = Seleccionar
library-select-hint = Elige varios títulos para cambiarlos a la vez
library-favourites = Favoritos
library-other-titles = Otros títulos
library-favourite = Favorito
library-favourite-hint = Marcar todos los títulos seleccionados como favoritos
library-unfavourite = No favorito
library-unfavourite-hint = Quitar la marca de favorito de todos los títulos seleccionados
library-unread = Sin leer
library-not-started = Sin empezar
library-downloaded = Descargados
# Name of the filter menu of publishing status.
library-status = Estado
# Name of the filter menu of sources.
library-source = Fuente
library-tags = Etiquetas
library-sort-by = Ordenar por
library-sort-recent = Última lectura
library-sort-unread = Más sin leer
library-sort-added = Añadidos
library-sort-title = Título

## The covers

library-duplicates = { $count ->
    [one] Puede que un título esté dos veces en tu biblioteca
   *[other] Puede que { $count } títulos estén dos veces en tu biblioteca
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count ->
    [one] { $count } descargado
   *[other] { $count } descargados
}
library-tags-hint = Toca una vez para títulos con una etiqueta, otra vez para títulos sin ella.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = Títulos seleccionados
library-select-all = Seleccionar todos los títulos mostrados
library-all-shown = Todos los mostrados
library-mark-read-hint = Marcar todos los capítulos como leídos
library-mark-read = Leído
library-mark-unread-hint = Marcar todos los capítulos como no leídos
library-mark-unread = No leído
library-download-hint = Descargar capítulos sin leer
library-download = Descargar
library-delete-downloads-hint = Borrar capítulos descargados
library-delete-downloads = Borrar descargas
library-refresh-hint = Pedir capítulos nuevos a las fuentes
library-refresh = Actualizar
library-move-hint = Mover a otras fuentes
library-move = Mover
library-compare-hint = Comparar de dos a seis títulos lado a lado
library-compare = Comparar
library-remove-hint = Quitar de la biblioteca
library-remove = Quitar
library-done = Listo
library-categories-hint = Para cada título seleccionado. Una casilla a medio marcar: solo algunos la tienen.
library-download-text = Los siguientes capítulos sin leer de cada título seleccionado.
library-next-5 = Siguientes 5
library-next-10 = Siguientes 10
library-all-unread = Todos sin leer

## An empty library, and searches that find nothing

library-empty = Tu biblioteca está vacía
library-empty-text = Busca títulos en tus fuentes y añádelos, o recupera una biblioteca que tenías.
library-find = Buscar títulos en Explorar
library-restore = ¿Ya tenías una biblioteca? Restaura una copia de seguridad de Suwayomi en la propia página de Suwayomi, en Settings, Backup.
library-none-filtered = Ningún título coincide con estos filtros.
library-none = Ningún título coincide. Prueba con menos palabras u otra categoría.

## Publishing status of a title, from its source

status-ongoing = En curso
status-completed = Finalizado
status-hiatus = En pausa
status-cancelled = Cancelado
status-licensed = Licenciado
status-unknown = Estado desconocido

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = Sin leer
library-chapters-bookmarked = Con marcador
library-chapters-downloaded = Descargados
library-chapters-device = En este dispositivo
library-chapters-by-source = Orden de la fuente
library-chapters-by-number = Número
library-chapters-by-date = Fecha de subida

## Texts the library's script fills in

js-library-selected = { $n } seleccionados
js-library-undo = Deshacer
js-library-undo-failed = No se pudo deshacer.
js-library-failed = No funcionó. Vuelve a intentarlo.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
    [one] No se pudo cambiar { $count } título: { $reason }
   *[other] No se pudieron cambiar { $count } títulos: { $reason }
}
js-library-not-refreshed = { $count ->
    [one] No se pudo actualizar { $count } título: { $reason }
   *[other] No se pudieron actualizar { $count } títulos: { $reason }
}
js-library-not-removed = { $count ->
    [one] No se pudo quitar { $count } título: { $reason }
   *[other] No se pudieron quitar { $count } títulos: { $reason }
}
js-library-not-queued = { $count ->
    [one] No se pudo poner en cola { $count } título: { $reason }
   *[other] No se pudieron poner en cola { $count } títulos: { $reason }
}
js-library-mark-read-question = { $count ->
    [one] ¿Marcar como leídos todos los capítulos de { $count } título?
   *[other] ¿Marcar como leídos todos los capítulos de { $count } títulos?
}
js-library-mark-read = Marcar como leído
js-library-mark-unread-question = { $count ->
    [one] ¿Marcar como no leídos todos los capítulos de { $count } título?
   *[other] ¿Marcar como no leídos todos los capítulos de { $count } títulos?
}
js-library-mark-unread = Marcar como no leído
js-library-delete-question = { $count ->
    [one] ¿Borrar del servidor los capítulos descargados de { $count } título?
   *[other] ¿Borrar del servidor los capítulos descargados de { $count } títulos?
}
js-library-delete = Borrar
js-library-compare-count = Elige de dos a seis títulos para comparar.
js-library-refreshing = { $count ->
    [one] Actualizando un título en segundo plano. El menú muestra el progreso.
   *[other] Actualizando { $count } títulos en segundo plano. El menú muestra el progreso.
}
js-library-removed = { $count ->
    [one] Se quitó { $count } título de la biblioteca.
   *[other] Se quitaron { $count } títulos de la biblioteca.
}
# $name is the category.
js-library-added-to = { $count ->
    [one] Se añadió { $count } título a { $name }.
   *[other] Se añadieron { $count } títulos a { $name }.
}
js-library-removed-from = { $count ->
    [one] Se quitó { $count } título de { $name }.
   *[other] Se quitaron { $count } títulos de { $name }.
}
js-library-downloading = { $count ->
    [one] Descargando para { $count } título. Mira Descargas.
   *[other] Descargando para { $count } títulos. Mira Descargas.
}
library-continue-reading = Seguir leyendo
library-resume-unread = { $count ->
    [one] Un capítulo sin leer
   *[other] { $count } capítulos sin leer
}

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = Terminados
finished-title = Títulos terminados
finished-count = { $count ->
    [one] { $count } título terminado puede pasar a { $shelf }
   *[other] { $count } títulos terminados pueden pasar a { $shelf }
}
finished-explain = Los has leído enteros y están completos. Salen de las categorías en las que están ahora.
finished-why = Lo has leído entero y está completo.
# A hint on the button that moves one title.
finished-leaves = Sale de las categorías en las que está ahora
finished-move = Mover a { $shelf }
finished-moved = Movido a { $shelf }.
finished-stay = Dejarlo aquí
finished-stay-all = Dejarlos donde están
