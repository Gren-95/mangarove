# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = Atrás
reader-chapters = Capítulos
reader-auto = Desplazamiento automático
# Tooltip; (s) is the key for it.
reader-auto-key = Desplazamiento automático (s)
reader-bookmark = Marcar este capítulo
# Tooltip of the bookmark button.
reader-bookmark-short = Marcar capítulo
reader-keep = Guardar en este dispositivo
reader-full = Pantalla completa
# Tooltip; (f) is the key for it.
reader-full-key = Pantalla completa (f)
reader-settings = Ajustes
reader-previous = Capítulo anterior
reader-next = Capítulo siguiente
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = Capítulos y páginas
# Tooltip of the page count; (c) is the key for it.
reader-count-key = Capítulos (c)

## At the end of the last chapter

reader-end-finished = Terminaste este título.
reader-end-latest = Ese era el último capítulo.

## Pages and chapters that did not load

reader-failed-page = Página que no se cargó
reader-try-again = Reintentar
reader-try-all-again = Reintentar todas
reader-stuck = El siguiente capítulo no se cargó.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = Desplazamiento automático
reader-auto-stop = Parar el desplazamiento
# Tooltips; the key is in brackets.
reader-auto-stop-key = Parar (s)
reader-slower = Más lento
reader-slower-key = Más lento (-)
reader-faster = Más rápido
reader-faster-key = Más rápido (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = Cómo leer aquí
reader-hint-bars = Toca la página para mostrar u ocultar las barras.
reader-hint-count = Toca el contador de páginas para ver los capítulos.
reader-hint-gear = El engranaje tiene los ajustes y la opción de guardar capítulos en este dispositivo.
reader-hints-done = Entendido

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = Ir a una página, guardarla o compartirla (g)
reader-page = Página
reader-close = Cerrar
reader-go-to-page = Ir a la página
reader-go = Ir
reader-save-page = Guardar esta página
reader-share-page = Compartir esta página
reader-page-error = No se pudo obtener la página. Vuelve a intentarlo.

## Keyboard shortcuts, the list opened with ?

reader-keys = Atajos de teclado
reader-key-next = Capítulo siguiente
reader-key-previous = Capítulo anterior
reader-key-turn = En modo páginas: pasar página
reader-key-down = Desplazar hacia abajo
reader-key-zoom = Acercar, alejar, restablecer
reader-key-auto = Desplazamiento automático, o parar
reader-key-speed = Durante el desplazamiento automático: más rápido, más lento
reader-key-chapters = Capítulos
reader-key-page = Ir a una página
reader-key-full = Pantalla completa
reader-key-bookmark = Marcar el capítulo
reader-key-back = Volver al título
reader-key-list = Esta lista
reader-zoom-note = También puedes hacer zoom con dos dedos, con un doble toque o con Ctrl y la rueda del ratón.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = Grupo sin nombre
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = También de
# Description of a page picture for screen readers.
reader-page-alt = Página { $page } de { $total }
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = Falta el capítulo { $first } en esta fuente.
reader-gap-many = Faltan los capítulos { $first } a { $last } en esta fuente.
reader-other-sources = Buscar en otras fuentes

## A chapter that did not open

reader-source-said = La fuente dijo: { $cause }
reader-update-offer = Hay una actualización para esta fuente. Suele arreglar esto.
reader-update = Actualizar
reader-refresh = Actualizar la lista de capítulos
reader-open-title = Abrir el título
reader-move = Mover a otra fuente
# Back to the title's page.
reader-title = Título
reader-library = Ir a la biblioteca
reader-skip = Saltar al capítulo siguiente
reader-refresh-on-title = Actualiza la lista de capítulos en la página del título

## Texts the reader's script fills in

js-reader-page-retrying = La página { $n } no se cargó. Reintentando…
js-reader-page-failed = La página { $n } no se cargó
js-reader-page-loading = Cargando la página { $n }…
js-reader-not-on-device = El siguiente capítulo no está en este dispositivo.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }: página { $page } de { $total }, capítulos
js-reader-count-pair = { $shown }: páginas { $first } y { $second } de { $total }, capítulos
js-reader-bookmarked = Marcado
js-reader-bookmark-removed = Marcador quitado
js-reader-failed = No funcionó. Vuelve a intentarlo.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/min
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, página { $page } de { $total }
js-reader-go-to-page = Ir a la página (1 a { $total })
