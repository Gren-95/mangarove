# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = Automatización
automation-intro = Se guarda en el servidor, para todos los dispositivos: lo que hace por sí solo.
# The two choices of many settings here.
automation-off = No
automation-on = Sí
# Opens the longer explanation under a setting.
automation-more = Más sobre esto

## Downloads

automation-downloads = Descargas
automation-ahead = Al leer, mantener descargados los siguientes capítulos
automation-ahead-help = Funciona con los títulos de tu biblioteca.
automation-clean = Borrar esos capítulos después de leerlos
automation-keep = Conservar
automation-delete = Borrar
automation-clean-help = Los capítulos que descargaste tú o que tienen marcador nunca se borran.
automation-download-new = Descargar los capítulos nuevos antes de avisar de ellos
automation-download-new-help = Capítulos nuevos de las categorías elegidas en Capítulos nuevos, o de toda la biblioteca. Un mensaje los espera hasta media hora y luego indica cuáles no se guardaron. La limpieza después de leer también los incluye.
automation-new-most = Máximo de capítulos nuevos de un título en cada búsqueda
automation-new-most-help = Para que un título que se acaba de mover no descargue cientos de capítulos.
automation-limit = Máximo de capítulos que Mangarove mantiene descargados por sí solo
automation-no-limit = Sin límite
automation-at-limit = Al llegar a ese límite
automation-at-limit-stop = Parar y avisar
automation-at-limit-oldest = Quitar los leídos más antiguos
automation-at-limit-help = Solo cuentan y se quitan sus propias descargas. Cuando el disco está casi lleno se para en cualquier caso, si puede ver el disco (DOWNLOADS_DIR).

## Chapters

automation-chapters = Capítulos
automation-notes = Omitir las notas entre capítulos
automation-notes-only = Solo notas
automation-notes-all = Todos
automation-notes-help = Capítulos como el 45.5, y el capítulo 0, suelen ser solo una nota: una pausa, un retraso, un adelanto. Cuando sale un capítulo posterior, o el título termina, dejan de contar como sin leer y se saltan al seguir leyendo. Solo notas omite los cortos y los que se llaman así, y conserva las historias paralelas. No se marca nada como leído, y cada título puede conservarlos.

## Sources

automation-sources = Fuentes
automation-source-checks = Preguntar a cada fuente si sigue respondiendo
# How often sources are asked.
automation-every-hours = { $count ->
    [one] Cada hora
   *[other] Cada { $count } horas
}
automation-daily = A diario
automation-source-checks-help = Una fuente cada vez, por la primera página de su lista de populares. El resultado aparece como un punto junto a cada fuente.

## Other sites

automation-other-sites = Otros sitios
automation-anilist = Más sobre los títulos desde AniList
automation-anilist-help = Muestra la puntuación, reseñas e hilos del foro de AniList y, para un título vinculado allí, sus otros nombres, detalles y títulos relacionados. Los otros nombres también ayudan a encontrar un título en otras fuentes y repetido en tu biblioteca. Cuando buscas un título allí, su nombre se envía a AniList, otra empresa; después solo su número de AniList. No hace falta cuenta.
automation-mangaupdates = Últimos capítulos y grupos desde MangaUpdates
automation-mangaupdates-help = Muestra en la página de un título el último capítulo que conoce MangaUpdates, para que veas cuándo tu fuente va atrasada, y qué grupos lo traducen. Cuando buscas un título allí, su nombre se envía a MangaUpdates, otra empresa; después solo su número de MangaUpdates, cada pocos días. No hace falta cuenta.

## Komga and Kavita

automation-scanners = Komga y Kavita
automation-scan-after = Escanear después de las descargas
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = Cuando Komga o Kavita también lee las descargas de Suwayomi, Mangarove puede pedirle que escanee en cuanto se descarguen o borren capítulos. Configúralo en el servidor: { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = escanea después de las próximas descargas.
# $ago is a time such as "3 min ago".
automation-scan-last = último escaneo pedido { $ago }.
automation-scan-now = Escanear ahora
automation-read-sync = Marcar los capítulos como leídos allí también
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = aún no se ha enviado nada.
automation-read-sync-last = último envío { $ago }.
automation-read-sync-waiting = { $count ->
    [one] { $count } capítulo en espera.
   *[other] { $count } capítulos en espera.
}
automation-read-sync-help = Un capítulo que lees en Mangarove también se marca como leído en Komga y Kavita. Se encuentran por sus archivos, así que solo cuentan los capítulos descargados como CBZ. Uno que un servidor aún no muestra espera a su próximo escaneo, una semana como máximo, y no se pierde nada mientras un servidor no está. Leer en Komga o Kavita no cambia Mangarove.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = ahora mismo
automation-ago-minutes = hace { $count } min
automation-ago-hours = hace { $count } h
automation-ago-days = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
}

## New chapters: messages and notifications

automation-new-chapters = Capítulos nuevos
automation-notify = Avisarme de capítulos nuevos
automation-notify-help = Como notificaciones en los dispositivos activados abajo, y en Telegram cuando está conectado. Un mensaje por búsqueda, cuando los capítulos ya se pueden abrir.
automation-categories = Solo para estas categorías
automation-categories-help = No marques ninguna para recibir avisos de toda la biblioteca.
automation-quiet = No molestar
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = De
automation-quiet-to = a
automation-quiet-help = Los mensajes esperan hasta entonces, y los capítulos que llegaron mientras tanto llegan en un solo mensaje. Las horas son las del servidor.
automation-private = Categorías privadas
automation-private-count = Solo contar
automation-private-names = Nombrar los títulos
automation-private-help = Sin nombres, un mensaje dice "1 capítulo nuevo en categorías privadas".
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = Idioma de los mensajes
automation-language-default = Predeterminado (English)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (incompleto)
automation-language-help = Para Telegram, las notificaciones en dispositivos y los webhooks, que se envían sin un dispositivo del que tomar el idioma.

## Notifications on this device

automation-push = Notificaciones en este dispositivo
automation-push-no-key = El servidor no pudo crear su clave para notificaciones. Su registro dice por qué.
automation-push-looking = Buscando…
automation-push-switch-on = Activar
automation-push-test = Enviar una notificación de prueba
automation-push-help = Capítulos nuevos, según lo configurado arriba, también con Mangarove cerrado. En un iPhone o iPad, añade primero Mangarove a la pantalla de inicio. Las notificaciones pasan por el servicio push del fabricante de tu navegador (Google, Mozilla, Apple o Microsoft), pero no llevan títulos: cuando llega una, la app pregunta a Mangarove qué hay de nuevo.
automation-push-devices = Dispositivos
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , desde el { $day }
automation-push-some-time = hace tiempo
automation-push-remove = Quitar
automation-push-remove-label = Quitar { $device }
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $browser } en { $system }
automation-push-device-unknown = Un navegador
automation-push-unknown = Mangarove no conoce el servicio push de este navegador
automation-push-not-on = Este dispositivo no está activado

## Telegram

automation-telegram-refused = Telegram rechazó el último mensaje de forma definitiva: { $why }. Puede que el bot esté bloqueado o que se haya cambiado su token.
automation-telegram-test = Enviar un mensaje de prueba
automation-telegram-unset = Configura TELEGRAM_BOT_TOKEN y TELEGRAM_CHAT_ID en el servidor para recibir mensajes sobre capítulos nuevos.
automation-telegram-server = Configurado en el servidor con TELEGRAM_BOT_TOKEN y TELEGRAM_CHAT_ID, así que no se puede cambiar aquí.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = Conectado: { $bot } envía mensajes a { $chat }.
automation-telegram-token-end = Token que termina en …{ $end }
automation-telegram-disconnect = Desconectar
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = Crea un bot: en Telegram, abre { $botfather }, envía { $command } y elige un nombre y un nombre de usuario que termine en bot. Te responde con un token.
automation-telegram-step-token = Pega aquí el token. Se queda en el servidor, y solo se muestran sus cuatro últimos caracteres.
automation-telegram-token-label = Token del bot
automation-telegram-check = Comprobar
# $open is a button that opens the bot.
automation-telegram-step-start = Abre el bot y pulsa Iniciar: { $open }
automation-telegram-open = Abrir @{ $bot }
automation-telegram-group = Para un grupo, añade el bot y envía { $code } allí. El código sirve una vez, durante diez minutos.
automation-telegram-waiting = Esperando a que pulses Iniciar…
automation-telegram-chat-example = ID del chat, como 123456789
automation-telegram-chat-label = ID del chat
automation-telegram-connect = Conectar
# Why a bot could not be connected.
automation-telegram-on-server = Telegram está configurado en el servidor
automation-telegram-not-token = Esto no parece un token de bot. Lleva dos puntos, como 123456:ABC-DEF…
automation-telegram-token-refused = Telegram no aceptó este token. Vuelve a copiarlo de @BotFather.
automation-telegram-webhook = Este bot entrega sus mensajes a otro programa (un webhook), así que Mangarove no puede ver el código. Escribe el ID del chat en su lugar.
automation-telegram-other-reader = Otro programa lee los mensajes de este bot, así que Mangarove no puede ver el código. Escribe el ID del chat en su lugar.
automation-telegram-expired = El código caducó. Vuelve a empezar.
automation-telegram-not-chat = Un ID de chat es un número, como 123456789 o -1001234567890, o el nombre de un canal, como @micanal
automation-telegram-token-first = Pega primero el token del bot
# $why is Telegram's answer.
automation-telegram-no-welcome = El mensaje de bienvenida no llegó: { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = tu chat

## Webhooks

automation-webhooks = Webhooks
automation-webhooks-intro = Mangarove llama a estas direcciones cuando pasa algo: para Home Assistant, ntfy, Discord, n8n y otros. Cada llamada va firmada con el secreto del webhook; docs/automation.md, en el repositorio de Mangarove, explica cómo comprobarlo. Los títulos de categorías privadas solo se cuentan, como en los mensajes.
automation-webhook-test = Probar
automation-webhook-copy-title = Copiar el secreto que firma sus llamadas
automation-webhook-copy = Copiar secreto
automation-webhook-remove-label = Quitar webhook
automation-webhook-remove = Quitar
automation-webhook-local = En esta máquina o en tu propia red: comprueba que es la dirección que quieres.
automation-webhook-switch-on = Activar
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = Falla desde el { $since }. Se reintenta unas cuantas veces y se desactiva tras tres días.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $day } { $mon } { $time } UTC
automation-webhook-address = Dirección
# The kind of message a webhook gets.
automation-webhook-form = Formulario
automation-webhook-json = JSON (Home Assistant, n8n y otros)
# Which events call the webhook.
automation-webhook-when = Cuándo
automation-webhook-categories = Solo títulos de
automation-webhook-categories-help = No marques ninguna para toda la biblioteca.
automation-webhook-add = Añadir webhook
automation-webhook-choose-event = Elige al menos un evento
automation-webhook-most = Como máximo { $count } webhooks
automation-webhook-none = No existe ese webhook
automation-webhook-not-address = Usa una dirección que empiece por http:// o https://
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = Desactivado tras fallar durante tres días: { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = sin respuesta en 10 segundos
automation-webhook-redirect = { $status }: no se siguió una redirección a otra dirección
automation-webhook-status = el receptor respondió { $status }

## Scripts on the Automation settings

js-automation-failed = No funcionó. Vuelve a intentarlo.
js-automation-saved = Guardado
js-automation-sent-telegram = Enviado. Mira Telegram.
js-automation-push-ios = En un iPhone o iPad, añade Mangarove a la pantalla de inicio y activa allí las notificaciones.
js-automation-push-none = Este navegador no puede recibir notificaciones.
js-automation-push-blocked = Las notificaciones están bloqueadas para este sitio. Permítelas en los ajustes del navegador para este sitio y vuelve.
js-automation-push-switch-off = Desactivar
js-automation-push-switch-on = Activar
js-automation-push-on = Activadas en este dispositivo.
js-automation-push-off = Desactivadas en este dispositivo.
# $why is what went wrong.
js-automation-failed-because = No funcionó: { $why }
js-automation-push-sent = Enviada. Debería aparecer en un momento.
# On the button after copying a secret.
js-automation-copied = Copiado
js-automation-webhook-remove = ¿Quitar este webhook?
js-automation-webhook-remove-yes = Quitar
js-automation-webhook-sent = Enviado. El receptor respondió.
js-automation-webhook-failed = No llegó: { $why }
js-automation-telegram-stop = ¿Dejar de enviar mensajes a Telegram? El bot se queda como está.
js-automation-telegram-stop-yes = Dejar de enviar

## Favourites

automation-favourites-heading = Favoritos
automation-favourites = Favoritos
automation-favourites-help = Una estrella en los títulos que más te gustan, una fila y un filtro para ellos en la biblioteca, y su propia página. Los títulos siguen en sus categorías.
automation-favourite-ahead = Capítulos que mantener descargados de los favoritos
automation-favourite-ahead-same = Como los demás
automation-favourite-ahead-help = Para los favoritos, en lugar del número de arriba, así los títulos que más sigues están siempre listos.
automation-favourites-only = Solo sobre favoritos
automation-favourites-only-help = Los mensajes y las notificaciones solo avisan de capítulos nuevos de favoritos, en las categorías elegidas.
