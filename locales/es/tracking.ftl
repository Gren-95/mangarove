# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = Iniciando sesión
tracking-signing-in = Iniciando sesión…
tracking-trackers = Servicios de seguimiento
tracking-settings-intro = Mantiene al día tus listas de lectura en estos sitios mientras lees. Vincula un título con ellos en su página, en Otros.
tracking-no-tracker-list = Suwayomi no dijo qué servicios de seguimiento tiene. Vuelve a intentarlo más tarde.
tracking-none = Este Suwayomi no tiene servicios de seguimiento.
tracking-expired = La sesión ha caducado. Vuelve a iniciar sesión.
tracking-signed-in = Sesión iniciada
tracking-not-signed-in = Sin sesión iniciada
tracking-sign-out = Cerrar sesión
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = Iniciar sesión en { $tracker }
# The name to sign in with, as a hint in the field.
tracking-name = Nombre
tracking-name-on = Nombre en { $tracker }
tracking-password = Contraseña
tracking-password-on = Contraseña en { $tracker }
tracking-sign-in = Iniciar sesión
tracking-kept-by-suwayomi = Los nombres, contraseñas y sesiones van a Suwayomi, que los guarda. Mangarove no.
tracking-sign-in-refused = El servicio de seguimiento no aceptó el inicio de sesión
tracking-password-refused = El servicio de seguimiento no aceptó el nombre o la contraseña

## A title's links, on its page under Other

tracking-heading = Seguimiento
tracking-not-reached = No llegó al servicio de seguimiento. Vuelve a intentarlo más tarde.
tracking-no-records = Suwayomi no dijo qué se sigue. Vuelve a intentarlo más tarde.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = Mantén al día tu lista de lectura en AniList y otros sitios: inicia sesión en ellos en { $link }.
tracking-sign-in-first-link = Ajustes, en Servicios de seguimiento
tracking-find-on = Buscar en { $tracker }
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, capítulo { $chapter }
tracking-summary-of = { $status }, capítulo { $chapter } de { $total }
tracking-summary-score = { $status }, capítulo { $chapter }, puntuación { $score }
tracking-summary-of-score = { $status }, capítulo { $chapter } de { $total }, puntuación { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = La sesión en { $tracker } ha caducado, así que el progreso espera. { $link }.
tracking-sign-in-again = Vuelve a iniciar sesión
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = No has iniciado sesión en { $tracker }, así que el progreso espera. { $link }.
tracking-behind = Leído aquí hasta el capítulo { $chapter }, pero { $tracker } aún no lo ha recibido.
tracking-send-now = Enviar ahora
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker } va más adelante, en el capítulo { $chapter }.
tracking-take-over = Marcarlos como leídos aquí
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [one] Marca aquí como leído el capítulo { $first }.
   *[other] Marca aquí como leídos { $count } capítulos, del { $first } al { $last }.
}
tracking-change = Cambiar
tracking-status = Estado
tracking-last-chapter = Último capítulo leído
tracking-score = Puntuación
# No score given.
tracking-score-none = Ninguna
# Dates of reading.
tracking-started = Inicio
tracking-finished = Fin
tracking-private-on = Privado en { $tracker }
tracking-save = Guardar
tracking-read-again = Volver a leer desde { $tracker }
tracking-unlink = Desvincular

## Finding a title on a tracker

tracking-find = Buscar
tracking-keep-private = Mantenerlo privado en { $tracker }
tracking-no-answer = { $tracker } no respondió. Vuelve a intentarlo más tarde.
tracking-nothing-found = No se encontró nada. Prueba con otro nombre.
tracking-pick = Elige el que sea este título. No se vincula nada hasta que lo hagas.
tracking-best-match = Mejor coincidencia
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
tracking-see-on = Verlo en { $tracker }
tracking-link = Vincular

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = Secuela
anilist-relation-prequel = Precuela
anilist-relation-parent = Historia principal
anilist-relation-side-story = Historia paralela
anilist-relation-spin-off = Spin-off
anilist-relation-alternative = Otra versión
anilist-relation-character = Mismos personajes
anilist-relation-summary = Resumen
anilist-relation-compilation = Recopilación
anilist-relation-contains = Parte de esto
anilist-relation-source = Basado en
anilist-relation-adaptation = Adaptación
anilist-relation-other = Relacionado
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = finalizado
anilist-status-releasing = en publicación
anilist-status-not-yet-released = aún sin publicar
anilist-status-cancelled = cancelado
anilist-status-hiatus = en pausa
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = Finalizado
anilist-status-releasing-alone = En publicación
anilist-status-not-yet-released-alone = Aún sin publicar
anilist-status-cancelled-alone = Cancelado
anilist-status-hiatus-alone = En pausa
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = Novela
anilist-kind-one-shot = One shot
anilist-kind-manhwa = Manhwa
anilist-kind-manhua = Manhua
anilist-kind-manga = Manga
