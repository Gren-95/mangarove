# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $day } de { $month }
# 1 Dec
date-day-mon = { $day } { $mon }
# 1 Dec, 14:05
date-day-mon-time = { $day } { $mon }, { $time }
# Tue 1 Dec
date-wd-day-mon = { $wd } { $day } { $mon }
# 1 December 2026
date-day-month-year = { $day } de { $month } de { $year }
# 1 Dec 2026
date-day-mon-year = { $day } { $mon } { $year }
# December 2026
date-month-year = { $month } de { $year }
# Tuesday, 1 December
date-weekday-day-month = { $weekday }, { $day } de { $month }

month-1 = enero
month-2 = febrero
month-3 = marzo
month-4 = abril
month-5 = mayo
month-6 = junio
month-7 = julio
month-8 = agosto
month-9 = septiembre
month-10 = octubre
month-11 = noviembre
month-12 = diciembre
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = enero
month-alone-2 = febrero
month-alone-3 = marzo
month-alone-4 = abril
month-alone-5 = mayo
month-alone-6 = junio
month-alone-7 = julio
month-alone-8 = agosto
month-alone-9 = septiembre
month-alone-10 = octubre
month-alone-11 = noviembre
month-alone-12 = diciembre
month-short-1 = ene
month-short-2 = feb
month-short-3 = mar
month-short-4 = abr
month-short-5 = may
month-short-6 = jun
month-short-7 = jul
month-short-8 = ago
month-short-9 = sept
month-short-10 = oct
month-short-11 = nov
month-short-12 = dic

# Monday is 1.
weekday-1 = lunes
weekday-2 = martes
weekday-3 = miércoles
weekday-4 = jueves
weekday-5 = viernes
weekday-6 = sábado
weekday-7 = domingo
weekday-short-1 = lun
weekday-short-2 = mar
weekday-short-3 = mié
weekday-short-4 = jue
weekday-short-5 = vie
weekday-short-6 = sáb
weekday-short-7 = dom

## Words shared by many pages

common-library = Biblioteca
common-settings = Ajustes
common-to-top = Volver arriba
common-about = Acerca de
common-signed-in = Sesión iniciada como { $user }.
common-sign-out = Cerrar sesión
common-cancel = Cancelar
common-ok = Aceptar
common-show = Mostrar
common-close = Cerrar
common-try-again = Reintentar
common-go-to-library = Ir a la biblioteca
common-titles = { $count ->
    [one] { $count } título
   *[other] { $count } títulos
}
common-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
common-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = { $count } sin leer

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = Saltar al contenido
# Names the menu for screen readers.
common-nav-main = Principal
common-show-categories = Mostrar categorías
common-show-categories-title = Mostrar u ocultar las categorías
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = { $waiting } en espera, { $failed } fallidas
common-downloads-failed = { $count ->
    [one] { $count } fallida
   *[other] { $count } fallidas
}
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = Más

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = Explorar
place-updates = Novedades
place-history = Historial
place-bookmarks = Marcadores
place-downloads = Descargas
place-device = En este dispositivo
place-device-short = Dispositivo
place-calendar = Calendario
place-stats = Estadísticas
place-favourites = Favoritos

## Private categories and blurred covers, switched in the menu

common-hide-private = Ocultar privadas
common-hide-private-title = Volver a ocultar las categorías privadas
common-show-private = Mostrar privadas
common-show-private-title = Mostrar las categorías privadas
common-blur-switch = Difuminar portadas
common-blur-switch-title = Difuminar todas las portadas, o volver a mostrarlas
# The dialog that shows private categories: for how long.
common-show-private-for = Durante
common-show-private-visit = Esta visita
# A title from a private category, opened while those are out of sight.
common-out-of-sight = Oculto
common-out-of-sight-text = Está en una categoría privada. Muestra las categorías privadas para abrirlo.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = Cualquiera que llegue a esta dirección puede usar Mangarove.
common-open-warning = { $first } Configura AUTH_USER y AUTH_PASSWORD_HASH para que tenga su propio inicio de sesión, o pon delante un proxy que lo pida. docs/reverse-proxy.md, en el repositorio de Mangarove, explica cómo.
common-open-warning-ok = Entendido

## Filter menus. $menu is the name of the menu.

common-filters = Filtros
common-filters-clear = Quitar filtros
common-filter-any = Todos
common-filter-only = Solo
common-filter-hide = Ocultar
common-filter-show = Mostrar
common-filter-hidden = { $name }: ocultos
common-filter-remove = Quitar filtro: { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = Predeterminado
common-filter-descending = { $name }, descendente
common-filter-ascending = { $name }, ascendente

## Keys, as About and the reader list them

common-key-right = Flecha derecha
common-key-left = Flecha izquierda
common-key-down = Flecha abajo
common-key-up = Flecha arriba
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } o { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - y +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = Buscar en la biblioteca
common-shortcut-next = Capítulo siguiente
common-shortcut-previous = Capítulo anterior
common-shortcut-scroll = Desplazar solo, o parar
common-shortcut-speed = Más lento y más rápido mientras se desplaza
common-shortcut-leave = Salir del lector
common-letters-off = Las teclas de una letra o signo están desactivadas en los ajustes. Las flechas, Espacio, Re Pág, Av Pág y Esc siguen funcionando.

## About, in Settings

common-about-text = Un lector web rápido para tu biblioteca de Suwayomi.
common-about-keyboard = Teclado
common-about-website = Sitio web
# What changed in this version.
common-about-new = Novedades de la versión
common-about-source = Código fuente
common-about-report = Informar de un problema
common-about-donate = Apoya a Mangarove
common-about-license = Software libre bajo la licencia GPL-3.0.
# In place of Suwayomi's version.
common-about-not-answering = No responde
common-about-untested = Mangarove se probó con las versiones de Suwayomi { $oldest } a { $newest }, no con { $version }. Casi todo debería funcionar; si algo falla, infórmalo.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi no entendió: { $fields }. Su API cambió; infórmalo, por favor.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = Aún sin comprobar
common-dot-answering = Responde
common-dot-slow = Responde lento
common-dot-unsure = No respondió una vez
common-dot-failing = No responde
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, en { $seconds } s
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }: { $error }
common-dot-checked = { $state }. Comprobado { $date }

## Pages that did not load

common-failure-title = Esta página no se cargó
common-failure-unreachable = Mangarove no puede conectar con Suwayomi
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove lo lee todo a través de Suwayomi, y lo consultó en { $address } sin respuesta. Normalmente:
common-failure-down-starting = Suwayomi no está en marcha, o aún está arrancando: puede tardar un minuto.
common-failure-down-address = SUWAYOMI_URL apunta a otro sitio. Dentro de un contenedor, localhost es el propio contenedor: usa el nombre o la dirección del de Suwayomi.
common-failure-down-login = Suwayomi pide iniciar sesión: configura SUWAYOMI_AUTH, SUWAYOMI_USER y SUWAYOMI_PASSWORD.

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi no respondió
common-why-down-advice = Mangarove lo lee todo a través de Suwayomi, que puede estar reiniciándose. Vuelve a intentarlo en un momento.
common-why-login = Suwayomi rechazó el inicio de sesión
common-why-login-advice = Suwayomi pide iniciar sesión y no aceptó los datos que tiene Mangarove. Revisa SUWAYOMI_AUTH, SUWAYOMI_USER y SUWAYOMI_PASSWORD en el servidor y reinicia Mangarove.
common-why-unknown = Este capítulo ya no existe
common-why-unknown-advice = La lista de capítulos de este título cambió desde que se creó este enlace. Abre el título para volver a encontrar el capítulo.
common-why-gone = Este capítulo ya no está en la fuente
common-why-gone-advice = La fuente lo eliminó o lo renumeró. Actualizar la lista de capítulos suele volver a encontrarlo, con un número nuevo.
common-why-source = La fuente tiene un problema
common-why-source-advice = Inténtalo más tarde o mueve el título a otra fuente.
common-said-uninstalled = Su extensión ya no está instalada. Instálala de nuevo en Explorar o mueve el título a otra fuente.
common-said-slow = El sitio tardó demasiado en responder.
common-said-busy = El sitio pide una pausa: demasiadas visitas en poco tiempo.
common-said-blocked = El sitio rechazó la visita, a menudo para comprobar si es un robot.
common-said-login = El sitio pide iniciar sesión. Se hace en los ajustes de la fuente.
common-said-gone = El sitio ya no tiene esto.
common-said-broken = El propio sitio tiene un fallo ahora mismo.
common-said-unreachable = No se puede encontrar o alcanzar el sitio. Puede estar caído o haberse mudado.
common-said-empty = La fuente no tiene capítulos de este título.
common-said-changed = El sitio cambió y la extensión no puede leerlo. Suele arreglarse con una actualización de la extensión.
common-said-unclear = Algo salió mal en la fuente.
common-said-details = Detalles técnicos

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = Capítulos nuevos

## Texts for scripts

js-common-ok = Aceptar
js-common-cancel = Cancelar
js-common-failed = No funcionó. Vuelve a intentarlo.
js-common-pin-wrong = Ese PIN no es correcto.
js-common-pin-too-many = Demasiados intentos fallidos. Espera unos minutos.
# Under a search field: the searches made before on this device.
js-common-recent = Búsquedas recientes
js-common-recent-clear = Borrar
js-common-recent-remove = Quitar { $search } de las búsquedas recientes

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = Tu biblioteca de manga

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = Iniciar sesión
common-login-user = Nombre
common-login-password = Contraseña
common-login-button = Entrar
common-login-wrong = El nombre y la contraseña no coinciden.
common-login-resting = { $minutes ->
    [one] Demasiados intentos. Vuelve a intentarlo en { $minutes } minuto.
   *[other] Demasiados intentos. Vuelve a intentarlo en { $minutes } minutos.
}
# The form was sent from another site.
common-login-elsewhere = Inicia sesión desde la propia página de Mangarove.
common-login-failed = No se pudo iniciar sesión: el servidor no pudo guardar la sesión. Consulta su registro.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = Inicia sesión primero.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = Iniciar sesión con { $provider }
common-login-oidc-down = { $provider } no respondió, así que ahora no se puede iniciar sesión a través de él. Vuelve a intentarlo más tarde.
common-login-oidc-refused = { $provider } no te dejó entrar, o se detuvo el inicio de sesión.
common-login-oidc-stale = Ese inicio de sesión se empezó en otro sitio o hace demasiado tiempo. Vuelve a empezarlo aquí.
common-login-oidc-token = { $provider } respondió, pero su respuesta no era válida. El registro del servidor dice por qué.
common-login-oidc-group = Has iniciado sesión allí, pero no estás en un grupo que pueda usar Mangarove.
# On the login page after signing out.
common-login-signed-out = Has cerrado sesión.
common-updates-fresh = { $count ->
    [one] Un título tiene capítulos nuevos
   *[other] { $count } títulos tienen capítulos nuevos
}
common-find = Buscar en todo
common-find-what = Títulos, páginas y ajustes
js-common-find-sources = Buscar «{ $text }» en todas las fuentes
