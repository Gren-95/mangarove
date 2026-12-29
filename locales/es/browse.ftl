# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = Explorar
# The label of the search buttons, for screen readers.
browse-search = Buscar
browse-back = Atrás
# The button that opens the page of installed sources.
browse-manage = Gestionar fuentes
browse-manage-hint = Añade fuentes, actívalas y desactívalas, cambia sus ajustes o quítalas
browse-search-all = Buscar en todas las fuentes
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = Títulos recientes
browse-latest-hint = Lo último que tus fuentes añadieron o actualizaron
browse-latest-none = Ninguna de tus fuentes muestra sus títulos recientes, o ninguna responde ahora.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = Ocultar para adultos
browse-hide-mature-hint = Omitir las fuentes solo para adultos
browse-hide-source = Omitir { $source } en Títulos recientes
browse-saved = Búsquedas guardadas
browse-no-sources = Aún no hay fuentes
browse-no-sources-text = Las fuentes son los sitios de los que vienen los títulos. Cada una viene en una extensión, y las extensiones vienen de un repositorio.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
    [one] { $count } fuente no responde
   *[other] { $count } fuentes no responden
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = A cada una se le pregunta de vez en cuando si sigue respondiendo.
browse-only-answering = Solo las que responden
browse-checking = Comprobando…
browse-check-now = Comprobar ahora
# While a search through every source runs; the page counts up as they answer.
browse-searching = Buscando en { $count } fuentes

## Source updates, at the top of Browse

browse-up-to-date = Las fuentes están al día.
browse-updates = { $count ->
    [one] { $count } actualización de fuente
   *[other] { $count } actualizaciones de fuentes
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = Buscado { $when }.
browse-not-looked = No se han buscado actualizaciones desde que se inició Mangarove.
browse-look-hint = Pedir versiones nuevas a las tiendas de extensiones
browse-look-now = Buscar ahora
browse-update-all = Actualizar todo
# The state of one source update.
browse-update-waiting = En espera
browse-update-running = Actualizando…
browse-update-failed = Falló
browse-try-again = Reintentar
browse-update-available = Actualización disponible
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi siguió ocupado con esta fuente; vuelve a intentarlo más tarde
browse-obsolete = { $count ->
    [one] { $count } extensión ya no recibe actualizaciones
   *[other] { $count } extensiones ya no reciben actualizaciones
}
browse-obsolete-text = Cuando sus sitios cambien, dejarán de funcionar para siempre. Mueve sus títulos a otra fuente.
browse-move-all = Mover todo
browse-move = Mover
browse-obsolete-unused = Ningún título de tu biblioteca la usa.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = Coincidencias
browse-exact = Coincidencias exactas
browse-all-results = Todos los resultados
browse-in-library = En tu biblioteca
browse-show = Mostrar
browse-show-all = Todos
browse-show-owned = En la biblioteca
browse-show-not-owned = Fuera de la biblioteca
browse-elsewhere = En tu biblioteca desde otra fuente
browse-hide = Ocultar al explorar
browse-hide-title = Ocultar { $title } al explorar
browse-hide-dupes = Ocultar duplicados
browse-hide-dupes-hint = Dejar fuera los títulos que ya tienes de otra fuente
browse-show-hidden = Mostrar ocultos
# Under a title found under another of its names.
browse-other-name = Otro nombre, según AniList
browse-saved-remove = Quitar la búsqueda guardada { $name }
browse-remove = Quitar

## One source

browse-check = Comprobar
browse-check-hint = Preguntar ahora a esta fuente si responde
browse-move-source = Mover todos los títulos
browse-move-source-hint = Mover todos los títulos de tu biblioteca de esta fuente a otras
# For screen readers: the tabs Popular and Latest.
browse-lists = Listas
browse-popular = Populares
browse-latest = Recientes
browse-search-source = Buscar en { $source }
browse-filters = Filtros
browse-filters-count = Filtros ({ $count })
browse-save-search = Guardar búsqueda
browse-save-search-hint = Guardar esta búsqueda y sus filtros con un nombre, para todos los dispositivos
# $filters are the names of the filters, as the source calls them.
browse-lost = Esta fuente ya no tiene algunos filtros de la búsqueda guardada, así que se omitieron: { $filters }.
browse-asking = Pidiendo títulos a { $source }
browse-no-exact-page = No hay ninguna coincidencia exacta en esta página. Hay { $count } resultados más amplios en Todos los resultados.
browse-nothing = No se encontró nada. Prueba con menos palabras.
browse-nothing-here = Esta fuente no tiene nada que mostrar aquí.
# For screen readers: the links to other pages of results.
browse-pages = Páginas
browse-previous = Anterior
browse-more = Más títulos
browse-next = Siguiente
browse-loading = Cargando
browse-clear = Borrar
browse-show-results = Ver resultados

## Sources: installed extensions, adding them, and repositories

sources-title = Fuentes
sources-tab-installed = Instaladas
sources-add = Añadir fuentes
sources-repos = Repositorios
sources-browse = Explorar
sources-settings = Ajustes
sources-remove = Quitar
sources-cancel = Cancelar
sources-no-extensions = Aún no hay extensiones instaladas. Las fuentes vienen en extensiones.
sources-installed-text = Cada extensión contiene una o más fuentes. Una fuente desactivada sigue instalada, pero desaparece de Explorar.
sources-titles = { $count ->
    [0] Ningún título en tu biblioteca
    [one] { $count } título en tu biblioteca
   *[other] { $count } títulos en tu biblioteca
}
# $repo is the name or address of a repository.
sources-from = De { $repo }
sources-obsolete = Ya no recibe actualizaciones
# Opens the list of sources of one extension.
sources-own = { $count ->
    [one] Su fuente
   *[other] { $count } fuentes
}
sources-switch-on = Activar { $source }
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] Ningún título
    [one] { $count } título
   *[other] { $count } títulos
}
sources-remove-warning = { $titles } de tu biblioteca usan { $extension }. Sin ella no reciben capítulos nuevos, y los capítulos no descargados no se abren. Muévelos antes a otra fuente.
sources-move-first = Moverlos antes
sources-remove-anyway = Quitar de todos modos
sources-in-use = { $count ->
    [one] { $count } título de tu biblioteca la usa. Muévelo antes, o quítala de todos modos.
   *[other] { $count } títulos de tu biblioteca la usan. Muévelos antes, o quítala de todos modos.
}
sources-remove-failed = No se quitó. Suwayomi dijo: { $cause }
sources-failed = No funcionó. Suwayomi dijo: { $cause }

## Adding sources

sources-need-repo = Primero hace falta un repositorio
sources-need-repo-text = Las fuentes vienen en extensiones, y las extensiones vienen de repositorios: listas que mantienen otras personas. Añade uno y lo que ofrece aparecerá aquí.
sources-add-repo = Añadir un repositorio
sources-search = Buscar extensiones
sources-language = Idioma
sources-languages-in-use = Idiomas que usas
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = Idiomas que usas ({ $languages })
sources-all-languages = Todos los idiomas
sources-found = { $count ->
    [one] { $count } extensión
   *[other] { $count } extensiones
}
sources-found-left-out = { $count ->
    [one] { $count } extensión
   *[other] { $count } extensiones
}. Se omitieron { $left } con aviso de contenido.
sources-hide-warned = Ocultar avisos de contenido
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = Los repositorios no respondieron ahora mismo, así que puede que esta lista sea antigua. { $cause }
sources-look-timeout = sin respuesta en 30 segundos
sources-nothing-offered = Los repositorios aún no ofrecen nada. Vuelve a mirar más tarde, o revisa sus direcciones en Repositorios.
sources-nothing-fits = No hay resultados. Prueba con menos palabras, o con Todos los idiomas.
sources-page = Página { $page } de { $pages }
sources-warning = Aviso de contenido
sources-warning-adults = Sus títulos son solo para adultos
sources-warning-some-adults = Algunos de sus títulos son solo para adultos
# That an extension is installed.
sources-installed = Instalada
sources-install = Instalar
sources-install-failed = No se instaló. Suwayomi dijo: { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi no la instaló. Puede que su repositorio ya no la tenga: busca versiones nuevas y vuelve a intentarlo.
sources-install-unread = Se instaló, pero no se pudieron leer sus fuentes: { $cause }
sources-languages-question = Instalada. Tiene fuentes en { $count } idiomas. ¿Cuáles quieres?
sources-languages-others = Las demás siguen instaladas pero desactivadas. Puedes cambiarlo más tarde en Instaladas.
sources-switch-on-chosen = Activar
sources-browse-popular = Ver populares
sources-open = Abrir
sources-choose-language = Elige al menos un idioma.

## The settings of one source

sources-settings-text = Ajustes de esta fuente, guardados en Suwayomi. Cada cambio se guarda al momento.
sources-no-settings = Esta fuente no tiene ajustes.
sources-not-saved = No se guardó. Suwayomi dijo: { $cause }

## Repositories

sources-repo-warning = Las fuentes vienen en extensiones, y las extensiones vienen de repositorios. Una extensión es código escrito por otras personas, y se ejecuta en el servidor, donde está Suwayomi. Añade solo repositorios de confianza.
sources-repo-no-suggestions = Mangarove no sugiere ninguno. La dirección de un repositorio suele terminar en index.min.json.
sources-repo-before = Antes de añadir uno
sources-repo-used = { $count ->
    [0] Ninguna de tus extensiones viene de él
    [one] { $count } de tus extensiones viene de él
   *[other] { $count } de tus extensiones vienen de él
}
sources-repo-remove-hint = Quitar este repositorio
sources-repo-what = ¿Qué es un repositorio?
sources-repo-add-label = Añadir un repositorio por su dirección
sources-repo-add = Añadir
sources-repo-understood = Entiendo que las extensiones son código de otras personas que se ejecuta en el servidor.
sources-repo-not-address = Eso no es una dirección web. La dirección de un repositorio empieza por https://
sources-repo-added-already = Ese repositorio ya está añadido.
sources-repo-unreadable = Suwayomi no pudo leer un repositorio en esa dirección. Dijo: { $cause }

## Names of the languages of extensions

sources-lang-many = Varios idiomas
sources-lang-en = Inglés
sources-lang-es = Español
sources-lang-es-419 = Español (Latinoamérica)
sources-lang-fr = Francés
sources-lang-de = Alemán
sources-lang-it = Italiano
sources-lang-pt = Portugués
sources-lang-pt-br = Portugués (Brasil)
sources-lang-ru = Ruso
sources-lang-uk = Ucraniano
sources-lang-pl = Polaco
sources-lang-tr = Turco
sources-lang-ar = Árabe
sources-lang-ja = Japonés
sources-lang-ko = Coreano
sources-lang-zh = Chino
sources-lang-zh-hans = Chino (simplificado)
sources-lang-zh-hant = Chino (tradicional)
sources-lang-id = Indonesio
sources-lang-vi = Vietnamita
sources-lang-th = Tailandés

## Moving one title to another source

moving-title = Mover a otra fuente
# $title is the title being moved.
moving-heading = Mover { $title }
moving-text = Elige el mismo título en otra fuente. Los capítulos leídos, los marcadores y las categorías se conservan.
moving-look-for = Título que buscar
# $names are other names of the title, from AniList.
moving-other-names = Si este nombre no encuentra nada, también busca { $names }.
moving-to-itself = Un título no se puede mover a sí mismo
moving-no-chapters-short = La nueva fuente no tiene capítulos
moving-confirm = ¿Mover este título?
# Above the old and the new title.
moving-from = De
moving-to = A
moving-not-installed = Fuente no instalada
moving-chapters = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
moving-plan-read = Capítulos que marcar como leídos: { $count }. Leídos en la fuente antigua: { $read }.
moving-plan-started = Capítulos empezados que conservan su página: { $count }.
moving-plan-bookmarks = Marcadores que se conservan: { $count }.
moving-plan-leaves = El título antiguo sale de tu biblioteca. Los capítulos ya descargados de él se quedan en el servidor.
moving-no-chapters = La nueva fuente no tiene capítulos de este título, así que no se puede mover allí.
moving-use-in-list = Usar este en la lista de traslados
moving-move = Mover título

## Moving many titles at once

moving-many-title = Mover títulos
moving-many-heading = { $count ->
    [one] Mover { $count } título a otras fuentes
   *[other] Mover { $count } títulos a otras fuentes
}
moving-many-none = No hay títulos que mover.
# $titles are the first five titles.
moving-titles-and-more = { $titles } y { $count } más
moving-sources-order = Buscar en estas fuentes, en este orden
moving-sources-order-text = Cada título se busca en la primera fuente; si no está, en la siguiente. No se mueve nada antes de que lo aceptes.
moving-source-up = Subir { $source }
moving-source-down = Bajar { $source }
moving-look = Buscarlos
moving-list-title = Traslado de títulos
moving-list-empty = No se está moviendo nada. Elige títulos en la biblioteca y pulsa Mover.
moving-list-count = { $count ->
    [one] { $count } título.
   *[other] { $count } títulos.
}
moving-list-looking = Buscando { $count } más.
moving-list-summary = { $moved } movidos, { $check } por revisar, { $missing } no encontrados, { $failed } fallidos, { $skipped } omitidos.
moving-accept-sure = Aceptar { $count } coincidencias exactas que conservan todos los capítulos
moving-clear = Vaciar la lista
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, { $chapters } capítulos, { $read } leídos
moving-looking = Buscando…
moving-did-not-move = No se movió: { $why }
moving-skipped = Omitido
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, { $chapters } capítulos
moving-candidate-author = { $source }, { $chapters } capítulos, { $author }
moving-similar = Un nombre parecido
moving-missing = { $count ->
    [one] Falta { $count } capítulo
   *[other] Faltan { $count } capítulos
}
moving-other-matches = { $count ->
    [one] { $count } coincidencia más
   *[other] { $count } coincidencias más
}
moving-moving = Moviendo…
moving-moved = Movido
moving-no-match = Sin coincidencia
moving-accept = Aceptar
moving-choose-another = Elegir otro
moving-by-hand = Buscar a mano
moving-skip = Omitir
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = No encontrado. { $errors }
moving-not-in-sources = Ningún título con este nombre en las fuentes elegidas
moving-gone = El título ya no está en Suwayomi
moving-source-no-answer = { $source }: sin respuesta

## Texts for scripts

js-browse-failed = No funcionó. Vuelve a intentarlo.
js-browse-loading = Cargando más títulos
js-browse-the-end = No hay más títulos
js-browse-hidden = Oculto al explorar. Sigue apareciendo al mover un título.
js-browse-source-hidden = Omitida en Títulos recientes. Vuelve al mostrar lo oculto.
js-browse-searched = Buscado en { $done } de { $total } fuentes
js-browse-found-in = Encontrado en { $count } de { $total } fuentes
js-browse-no-exact = Ninguna coincidencia exacta
js-browse-nothing = No se encontró nada. Prueba con menos palabras.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
    [one] Hay { $count } resultado más amplio en Todos los resultados
   *[other] Hay { $count } resultados más amplios en Todos los resultados
}
js-browse-no-answer = { $count } no respondieron
js-browse-no-filters = Esta fuente no tiene filtros.
js-browse-filters-failed = Los filtros no se cargaron. Cierra esto y vuelve a intentarlo.
js-browse-checking = Comprobando…
js-browse-save-as = Guardar esta búsqueda como:
js-browse-save = Guardar
js-browse-updating = Actualizando…
js-browse-installing = Instalando…
js-browse-installed = Instalada
js-browse-try-again = Reintentar
js-browse-choose-language = Elige al menos un idioma.
js-browse-remove-extension = ¿Quitar { $name }?
js-browse-remove = Quitar
js-browse-saving = Guardando…
js-browse-saved = Guardado
js-browse-adding = Añadiendo…
js-browse-add = Añadir
js-browse-remove-repo = ¿Quitar este repositorio?
js-browse-remove-repo-used = { $count ->
    [one] ¿Quitar este repositorio? La extensión que vino de él se queda, pero ya no recibe actualizaciones.
   *[other] ¿Quitar este repositorio? Las { $count } extensiones que vinieron de él se quedan, pero ya no reciben actualizaciones.
}
js-browse-choose-source = Elige al menos una fuente.
