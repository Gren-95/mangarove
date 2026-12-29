# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [one] Falta el capítulo { $first }
   *[other] Faltan los capítulos { $first } a { $last }
}

## Saved searches, under Browse

other-search-needs-name = Una búsqueda guardada necesita un nombre
other-searches-at-most = Se pueden guardar como máximo { $most } búsquedas

## Favourites

favourites-title = Favoritos
favourites-shown-as = Mostrar favoritos
favourites-by-category = Por categoría
favourites-together = Todos juntos
favourites-none = Aún no hay favoritos. Marca un título con la estrella de su página, o elige varios en la biblioteca con Seleccionar.
favourites-suwayomi-note = Mangarove guarda los favoritos. Suwayomi y sus otras apps no los muestran.

## The setup walkthrough, on a first start

setup-title = Configurar Mangarove
setup-step = Paso { $step } de { $steps }
setup-welcome = Te damos la bienvenida a Mangarove
setup-welcome-text = Unas pocas elecciones antes de empezar. Cada una ya tiene una opción elegida, y todas se pueden cambiar más tarde en Ajustes.
setup-device-note = El idioma y el tema se guardan en este dispositivo, así cada teléfono u ordenador puede tener los suyos.
setup-favourites = Favoritos
setup-favourites-text = Marca con una estrella los títulos que más te gustan. Tienen su propia fila en cada categoría, un filtro y una página que los reúne de todas las categorías, con los capítulos nuevos primero. Un título sigue en sus categorías.
setup-other-sites = Datos de otros sitios
setup-other-sites-text = La página de un título puede mostrar hilos del foro, otros nombres y datos de AniList, y el último capítulo y los grupos de MangaUpdates. Para encontrarlos, Mangarove envía los nombres de tus títulos a estos sitios.
setup-ready = Listo
setup-ready-text = Eso es todo. Añade fuentes en Explorar para encontrar títulos, y mira en Ajustes las descargas por adelantado, los mensajes sobre capítulos nuevos y más.
setup-back = Atrás
setup-next = Siguiente
setup-finish = Empezar a leer

## Background work: a line in the menu, and pages that wait for it

work-dismiss = Ocultar este mensaje
work-refreshing-one = Actualizando { $title }
work-refreshing = Actualizando títulos: { $done } de { $total }
work-refreshed = { $count ->
    [one] Se actualizó un título
   *[other] Se actualizaron { $count } títulos
}
work-refresh-failed = { $count ->
    [one] Uno de { $total } sin actualizar: { $reason }
   *[other] { $count } de { $total } sin actualizar: { $reason }
}
work-refresh-failed-one = Sin actualizar: { $reason }
work-refresh-failed-named = Sin actualizar: { $title }. { $reason }
work-moving = Moviendo { $title }
work-moving-a-title = Moviendo un título
work-moved = Movido a la nueva fuente
work-move-failed = No se movió: { $reason }
work-looking = Pidiendo fuentes nuevas a los repositorios
work-looked = La lista de fuentes está al día
work-look-failed = Los repositorios no respondieron: { $reason }
work-downloading = Descargando capítulos: { $done } de { $total }
work-downloaded = Descargas terminadas
work-wait-details = Obteniendo detalles y capítulos de { $source }
work-wait-chapters = Obteniendo los capítulos de { $source }
work-wait-note = Esto sigue aunque salgas de la página, y el menú muestra el progreso.
