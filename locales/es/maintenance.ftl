# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = Mantenimiento
# Link back to the Settings page.
maintenance-back = Ajustes
maintenance-intro = Mantenimiento de Suwayomi y de Mangarove. Casi nunca hace falta.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = Secciones
# The row of links to the parts of the page.
maintenance-nav-backups = Copias
maintenance-nav-clearing = Limpieza
maintenance-nav-version = Versión
maintenance-nav-covers = Portadas
maintenance-nav-attention = Requiere atención
maintenance-nav-errors = Errores

## Maintenance: backups

maintenance-backup-heading = Copias de seguridad de Suwayomi
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = Una copia de seguridad contiene tu biblioteca, categorías, lo leído y los ajustes. { $warning } Se descarga directamente en este dispositivo y no se guarda en ningún otro sitio.
maintenance-backup-intro-warning = También puede contener inicios de sesión en servicios de seguimiento, así que guárdala en un lugar seguro y no la compartas.
# Opens the list of what goes into a backup.
maintenance-backup-choose = Elegir qué incluir
maintenance-backup-manga = Títulos de la biblioteca
maintenance-backup-categories = Categorías
maintenance-backup-chapters = Capítulos y lo leído
maintenance-backup-history = Historial de lectura
maintenance-backup-tracking = Servicios de seguimiento
maintenance-backup-tracking-hint = Puede contener inicios de sesión en sitios de seguimiento.
maintenance-backup-client-data = Datos de apps como Mangarove
maintenance-backup-client-data-hint = Notas, grupos ocultos y otros ajustes guardados en Suwayomi.
maintenance-backup-server-settings = Ajustes de Suwayomi
maintenance-backup-make = Crear una copia de seguridad
maintenance-backup-unreadable = Este archivo no es una copia de seguridad que Suwayomi pueda leer. Puede estar dañado, cortado o ser de otra app.
maintenance-restore-heading = Comprobar o restaurar una copia de seguridad
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = Elige un archivo de copia de seguridad. Primero se comprueba; no cambia nada hasta que lo restauras. Hasta { $most } MB.
maintenance-restore-choose = Elegir un archivo de copia de seguridad
maintenance-restore-start = Restaurar esta copia
maintenance-restore-dialog-title = ¿Restaurar esta copia?
maintenance-restore-dialog-adds = Los títulos, las categorías y lo leído de la copia se añaden a lo que Suwayomi tiene ahora.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }, y lo mismo pasa con los datos de apps como Mangarove: notas, grupos ocultos y similares.
maintenance-restore-dialog-replace = Los ajustes de la copia reemplazan a los que Suwayomi tiene ahora
maintenance-restore-dialog-undo = Esto no se puede deshacer. Crea antes una copia de seguridad si quieres poder volver a como está todo ahora.
maintenance-restore-cancel = Cancelar
maintenance-restore-confirm = Restaurar

## Maintenance: clearing

maintenance-clearing-heading = Limpieza
maintenance-clear-images-heading = Imágenes en caché
maintenance-clear-images-hint = Ayuda cuando las páginas o portadas se ven rotas o desactualizadas, o para liberar espacio en el servidor.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = Borrar
maintenance-clear-images-confirm = ¿Borrar las imágenes en caché? Se quitan las páginas y portadas guardadas al explorar, y se vuelven a pedir a las fuentes cuando hagan falta. Los capítulos descargados y las portadas de tu biblioteca se quedan.
maintenance-clear-images = Borrar imágenes en caché
maintenance-clear-browser-heading = Cookies y caché del navegador integrado
maintenance-clear-browser-hint = Suwayomi abre algunos sitios en un navegador propio. Borrarlo ayuda cuando una fuente no deja de fallar la comprobación de su sitio, o pide iniciar sesión una y otra vez.
maintenance-clear-browser-confirm = ¿Borrar las cookies y la caché del navegador integrado? Se olvidan los inicios de sesión en fuentes y las comprobaciones de sitio superadas.
maintenance-clear-browser = Borrar cookies y caché

## Maintenance: the version of Suwayomi

maintenance-version-heading = Versión de Suwayomi
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = Buscar una versión más nueva
maintenance-version-install = Instalar una versión nueva le corresponde a quien gestiona el servidor.
maintenance-version-unknown = Suwayomi no responde, así que no se sabe su versión.

## Maintenance: covers

maintenance-covers-heading = Portadas
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
    [one] { $count } portada guardada, { $size }.
   *[other] { $count } portadas guardadas, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = Capítulos descargados: { $size }. { $link }
maintenance-downloads-see = Ver Descargas
maintenance-covers-explain = Mangarove guarda para siempre una copia pequeña de cada portada, así que una portada nueva en la fuente no aparece por sí sola. Para obtener la portada nueva de un título, usa Nueva portada en su página, en Otros.
# The button that confirms, in the question before it.
maintenance-covers-again-yes = Rehacer
maintenance-covers-again-confirm = ¿Rehacer todas las portadas? Se vuelven a crear desde Suwayomi mientras exploras, lo que va más lento durante un rato.
maintenance-covers-again = Rehacer todas las portadas

## Maintenance: titles that need attention

maintenance-attention-heading = Títulos que requieren atención
# $cause is an error, often in English.
maintenance-attention-unread = No se pudo leer la última búsqueda: { $cause }
maintenance-attention-none = Nada requiere atención.
maintenance-attention-hint = Mueve un título a otra fuente, o actualízalo para volver a preguntar a su fuente.
maintenance-attention-move = Mover
maintenance-attention-refresh = Actualizar
# Under a title, why it needs attention.
maintenance-trouble-no-source = Su fuente no está instalada
maintenance-trouble-no-chapters = No tiene capítulos
maintenance-trouble-failed-check = Falló en la última búsqueda de capítulos nuevos

## Maintenance: the last errors

maintenance-errors-heading = Últimos errores
maintenance-errors-none = No hay errores desde que se inició Mangarove.
maintenance-errors-count = { $count ->
    [one] { $count } error desde que se inició Mangarove
   *[other] { $count } errores desde que se inició Mangarove
}
maintenance-errors-hint = Se omiten direcciones, claves y tokens, para que puedan compartirse en un informe.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }, { $place }, { $times } veces
# When the time of an error is not known.
maintenance-some-time = en algún momento
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = un título privado

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file } lo escribió un Mangarove más nuevo (formato { $found }, este conoce el { $known }). Se usa lo que esta versión entiende; el archivo original se guarda como { $copy }.
# $cause is an error in English.
maintenance-file-damaged = No se pudo leer { $file } ({ $cause }), así que Mangarove arrancó sin él.
maintenance-file-damaged-kept = No se pudo leer { $file } ({ $cause }), así que Mangarove arrancó sin él. El archivo se guarda como { $copy }.

## Maintenance: texts for the page's script

js-maintenance-backup-making = Creando la copia de seguridad. Con una biblioteca grande puede tardar un minuto.
js-maintenance-backup-failed = No se pudo crear la copia de seguridad. Puede que Suwayomi esté ocupado o caído. Vuelve a intentarlo.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = Copia de seguridad creada: { $name }, { $size }. Guárdala en un lugar seguro.
js-maintenance-file-too-big = { $name } ocupa { $size }, más de lo que puede ocupar una copia de seguridad.
js-maintenance-checking = Comprobando { $name }…
js-maintenance-not-sent = No se pudo enviar el archivo. Vuelve a intentarlo.
js-maintenance-too-large = Este archivo es demasiado grande para ser una copia de seguridad.
js-maintenance-no-answer = Suwayomi no respondió. Vuelve a intentarlo.
js-maintenance-readable = { $name } es una copia de seguridad que Suwayomi puede leer.
# $list is a list of names.
js-maintenance-missing-sources = Fuentes que usa y que no están instaladas: { $list }. Sus títulos vuelven, pero no reciben capítulos nuevos hasta que se instale la fuente.
js-maintenance-missing-trackers = Servicios de seguimiento que usa y sin sesión iniciada: { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = Esperando para empezar
js-maintenance-step-categories = Restaurando categorías
js-maintenance-step-manga = Restaurando títulos
js-maintenance-step-meta = Restaurando los datos de apps
js-maintenance-step-settings = Restaurando ajustes
js-maintenance-step-other = Restaurando
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }: { $done } de { $total }…
js-maintenance-restored = La copia de seguridad está restaurada.
js-maintenance-restore-failed = La restauración falló a medias. Lo restaurado hasta ahora se queda.
js-maintenance-sending = Enviando la copia de seguridad…
js-maintenance-restore-not-started = No se pudo iniciar la restauración. Vuelve a intentarlo.
js-maintenance-cleared-images = Se borraron las imágenes en caché.
js-maintenance-cleared-browser = Se borraron las cookies y la caché del navegador integrado.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = Buscando…
js-maintenance-version-failed = No se pudo buscar una versión más nueva. Puede que Suwayomi no tenga conexión a internet.
js-maintenance-newest = Esta es la versión más nueva.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = Hay una versión más nueva: { $tag }.{ " " }
js-maintenance-what-is-new = Novedades de la versión
js-maintenance-covers-again = Las portadas se vuelven a crear mientras exploras.

## Downloads: the page

downloads-title = Descargas
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = Automatización
downloads-stored-heading = En el servidor
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove dejó de descargar por sí solo. { $why } Cambia el límite en { $link }.
downloads-own = { $count ->
    [one] Mangarove descargó { $count } de estos capítulos por sí solo.
   *[other] Mangarove descargó { $count } de estos capítulos por sí solo.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
    [one] Mangarove descargó { $count } de estos capítulos por sí solo, de { $limit } como máximo.
   *[other] Mangarove descargó { $count } de estos capítulos por sí solo, de { $limit } como máximo.
}
# $free and $total are sizes such as 120 GB.
downloads-disk = El disco tiene { $free } libres de { $total }.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = El disco tiene { $free } libres de { $total }, { $warning }.
downloads-disk-nearly-full = casi lleno
downloads-stored-none = No hay capítulos descargados.
downloads-stored-summary = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
} de { $titles ->
    [one] { $titles } título
   *[other] { $titles } títulos
}, { $read } de ellos leídos.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = Borrar
downloads-delete-read-confirm = { $count ->
    [one] ¿Borrar { $count } capítulo que ya has leído? Los que tienen marcador se quedan.
   *[other] ¿Borrar { $count } capítulos que ya has leído? Los que tienen marcador se quedan.
}
downloads-delete-read-title = Borrar capítulos leídos
downloads-delete-read = Borrar leídos
downloads-delete-all-confirm = { $count ->
    [one] ¿Borrar { $count } capítulo del servidor?
   *[other] ¿Borrar los { $count } capítulos del servidor?
}
downloads-delete-all-title = Borrar todas las descargas
downloads-delete-all = Borrar todo
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count ->
        [one] { $count } capítulo
       *[other] { $count } capítulos
    }
   *[other] { $count ->
        [one] { $count } capítulo, { $read } leído
       *[other] { $count } capítulos, { $read } leídos
    }
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = ¿Borrar los capítulos leídos de { $title }?
downloads-title-delete-read-label = Borrar los capítulos leídos de { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-read = Leídos
downloads-title-delete-all-confirm = ¿Borrar todos los capítulos descargados de { $title }?
downloads-title-delete-all-label = Borrar todas las descargas de { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-all = Todo

## Downloads: new chapters

downloads-new-heading = Capítulos nuevos
downloads-new-who = Quién descarga capítulos nuevos por sí solo
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] Hay dos cosas que descargan capítulos por sí solas. { $suwayomi } puede descargar los capítulos nuevos en cuanto una búsqueda los encuentra, para las categorías elegidas aquí. Son ajustes de Suwayomi, así que también cuentan allí. { $mangarove } puede mantener descargados los siguientes capítulos mientras lees, en { $link } (ahora desactivado).
   *[other] Hay dos cosas que descargan capítulos por sí solas. { $suwayomi } puede descargar los capítulos nuevos en cuanto una búsqueda los encuentra, para las categorías elegidas aquí. Son ajustes de Suwayomi, así que también cuentan allí. { $mangarove } mantiene descargados los { $ahead } capítulos siguientes mientras lees, en { $link }.
}
downloads-new-suwayomi = Suwayomi descarga capítulos nuevos
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = Como siempre
downloads-include-always = Siempre
downloads-include-never = Nunca

## Downloads: the queue

downloads-queue-empty = No hay nada en espera.
downloads-queue-waiting = { $count } en espera
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count } en espera, { $failed }
downloads-queue-failed = { $count ->
    [one] { $count } fallida
   *[other] { $count } fallidas
}
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. En pausa.
downloads-queue-pause = Pausar
# Starts the paused queue again.
downloads-queue-resume = Seguir
downloads-queue-retry-all = Reintentar todas
# The button that confirms, in the question before it.
downloads-queue-clear-yes = Vaciar
downloads-queue-clear-confirm = { $count ->
    [one] ¿Sacar { $count } capítulo de la cola?
   *[other] ¿Sacar los { $count } capítulos de la cola?
}
downloads-queue-clear = Vaciar
downloads-queue-hint = Abre un título para guardar capítulos en el servidor.
downloads-queue-first-title = Descargar estos primero
downloads-queue-first = Primero
downloads-queue-cancel-title = Cancelar todo este título
downloads-queue-cancel-label = Cancelar todo { $title }
# After the name of a chapter that failed to download.
downloads-item-failed = · falló
downloads-item-failed-after = { $tries ->
    [one] · falló tras { $tries } intento
   *[other] · falló tras { $tries } intentos
}
downloads-item-retry = Reintentar
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = Antes: { $chapter }
downloads-item-later = Después: { $chapter }
downloads-item-cancel = Cancelar { $chapter }

## Downloads: texts for the page's script

js-downloads-not-done = No funcionó. Vuelve a intentarlo.

## Duplicates: the list

duplicates-title = Duplicados
duplicates-intro = Títulos que probablemente están dos veces en tu biblioteca, normalmente de dos fuentes. El progreso queda dividido y en ambos se buscan capítulos nuevos. Compáralos y quédate con uno: lo leído se conserva.
duplicates-none = Ningún título parece estar dos veces en tu biblioteca.
# Why titles are thought to be the same.
duplicates-same-name = Mismo nombre
duplicates-by-anilist = Otros nombres coinciden, según AniList
duplicates-similar = Nombres parecidos, menos seguro
duplicates-no-source = Fuente no instalada
duplicates-unread = { $count } sin leer
duplicates-compare = Comparar
# Marks a group as not being the same title.
duplicates-dismiss = No son el mismo

## Duplicates: comparing

duplicates-compare-title = Comparar
duplicates-nothing-to-compare = Nada que comparar
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = Elige de dos a seis títulos de tu biblioteca en { $link }.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = Abrir el capítulo
duplicates-open-from-each = de cada uno
# Labels of the facts about each title.
duplicates-fact-source = Fuente
duplicates-fact-status = Estado
duplicates-fact-author = Autor
duplicates-fact-chapters = Capítulos
duplicates-fact-newest = Último
duplicates-fact-missing = Faltan
duplicates-fact-read = Leídos
duplicates-fact-bookmarked = Con marcador
duplicates-fact-downloaded = Descargados
# The source of a title is not installed.
duplicates-not-installed = No instalada
duplicates-author-unknown = Desconocido
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = Ninguno
duplicates-more-gaps = y { $count } huecos más
duplicates-date-unknown = fecha desconocida
duplicates-today = hoy
duplicates-yesterday = ayer
duplicates-days-ago = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
}
duplicates-months-ago = { $count ->
    [one] hace { $count } mes
   *[other] hace { $count } meses
}
duplicates-years-ago = { $count ->
    [one] hace { $count } año
   *[other] hace { $count } años
}
duplicates-open = Abrir { $chapter }
duplicates-no-chapter = Aquí no está el capítulo { $number }
duplicates-keep-this = Quedarme con este

## Duplicates: keeping one

duplicates-keep-title = Quedarme con uno
duplicates-keep-heading = ¿Quedarte con este?
duplicates-keep-counts = { $count ->
    [one] { $count } capítulo, { $read } leídos
   *[other] { $count } capítulos, { $read } leídos
}
# A title merged into the one kept, and its source.
duplicates-from = De { $title } ({ $source })
duplicates-from-no-source = De { $title } (fuente no instalada)
duplicates-plan-read = Capítulos que marcar como leídos: { $count }.
duplicates-plan-started = Capítulos empezados que conservan su página: { $count }.
duplicates-plan-bookmarked = Marcadores que se conservan: { $count }.
duplicates-plan-leaves = Sus categorías se conservan, y sale de tu biblioteca.
duplicates-plan-nothing-unread = Nada leído pasa a no leído.
duplicates-keep-no-chapters = Este título no tiene capítulos, así que no se puede fusionar nada en él. Quédate con otro.
duplicates-delete-downloads = { $count ->
    [one] Borrar también el { $count } capítulo descargado de los otros. Si no, se queda en el servidor.
   *[other] Borrar también los { $count } capítulos descargados de los otros. Si no, se quedan en el servidor.
}

## Duplicates: texts for the page's script

js-duplicates-none = Ningún título parece estar dos veces en tu biblioteca.
