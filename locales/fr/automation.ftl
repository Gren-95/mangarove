# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = Automatisation
automation-intro = Conservé sur le serveur, pour tous les appareils : ce qu’il fait tout seul.
# The two choices of many settings here.
automation-off = Désactivé
automation-on = Activé
# Opens the longer explanation under a setting.
automation-more = En savoir plus

## Downloads

automation-downloads = Téléchargements
automation-ahead = Pendant la lecture, garder les chapitres suivants téléchargés
automation-ahead-help = Fonctionne pour les titres de ta bibliothèque.
automation-clean = Supprimer ces chapitres après lecture
automation-keep = Garder
automation-delete = Supprimer
automation-clean-help = Les chapitres que tu as téléchargés toi-même ou mis en marque-page ne sont jamais supprimés.
automation-download-new = Télécharger les nouveaux chapitres avant de les annoncer
automation-download-new-help = Les nouveaux chapitres des catégories choisies sous Nouveaux chapitres, ou de toute la bibliothèque. Un message les attend jusqu’à une demi-heure, puis indique ceux qui ne sont pas enregistrés. Le nettoyage après lecture les inclut.
automation-new-most = Nouveaux chapitres d’un titre, au maximum, à chaque vérification
automation-new-most-help = Pour qu’un titre qui vient d’être déplacé ne télécharge pas des centaines de chapitres.
automation-limit = Chapitres que Mangarove garde téléchargés de lui-même, au maximum
automation-no-limit = Sans limite
automation-at-limit = Une fois atteint
automation-at-limit-stop = S’arrêter et le signaler
automation-at-limit-oldest = Retirer les plus anciens déjà lus
automation-at-limit-help = Seuls ses propres téléchargements comptent et sont retirés. Quand le disque est presque plein, il s’arrête dans tous les cas, s’il peut voir le disque (DOWNLOADS_DIR).

## Chapters

automation-chapters = Chapitres
automation-notes = Ignorer les notes entre les chapitres
automation-notes-only = Notes seulement
automation-notes-all = Tous
automation-notes-help = Les chapitres comme 45.5, et le chapitre 0, ne sont souvent qu’une note : une pause, un retard, un teaser. Dès qu’un chapitre plus récent est paru, ou que le titre est terminé, ils ne comptent plus comme non lus et sont sautés pendant la lecture. Notes seulement ignore les courts et ceux nommés comme tels, et garde les histoires parallèles. Rien n’est marqué comme lu, et chaque titre peut les garder.

## Sources

automation-sources = Sources
automation-source-checks = Demander à chaque source si elle répond encore
# How often sources are asked.
automation-every-hours = { $count ->
    [one] Toutes les heures
   *[other] Toutes les { $count } heures
}
automation-daily = Tous les jours
automation-source-checks-help = Une source à la fois, pour la première page de sa liste populaire. Le résultat s’affiche sous forme de point à côté de chaque source.

## Other sites

automation-other-sites = Autres sites
automation-anilist = Plus d’infos sur les titres depuis AniList
automation-anilist-help = Affiche la note, les critiques et les fils de forum d’AniList, et pour un titre qui y est associé, ses autres noms, ses détails et les titres liés. Les autres noms aident aussi à trouver un titre dans d’autres sources et en double dans ta bibliothèque. Quand tu y cherches un titre, son nom est envoyé à AniList, une autre entreprise ; ensuite seulement son numéro AniList. Aucun compte n’est nécessaire.
automation-mangaupdates = Derniers chapitres et groupes depuis MangaUpdates
automation-mangaupdates-help = Affiche sur la page d’un titre le dernier chapitre connu de MangaUpdates, pour que tu voies quand ta source est en retard, et quels groupes le traduisent. Quand tu y cherches un titre, son nom est envoyé à MangaUpdates, une autre entreprise ; ensuite seulement son numéro MangaUpdates, tous les quelques jours. Aucun compte n’est nécessaire.

## Komga and Kavita

automation-scanners = Komga et Kavita
automation-scan-after = Scanner après les téléchargements
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = Quand Komga ou Kavita lit aussi les téléchargements de Suwayomi, Mangarove peut lui demander de scanner dès que des chapitres sont téléchargés ou supprimés. Configure-le sur le serveur : { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = scanne après les prochains téléchargements.
# $ago is a time such as "3 min ago".
automation-scan-last = dernier scan demandé { $ago }.
automation-scan-now = Scanner maintenant
automation-read-sync = Marquer aussi les chapitres comme lus là-bas
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = rien envoyé pour l’instant.
automation-read-sync-last = dernier envoi { $ago }.
automation-read-sync-waiting = { $count ->
    [one] { $count } chapitre en attente.
   *[other] { $count } chapitres en attente.
}
automation-read-sync-help = Un chapitre que tu lis dans Mangarove est aussi marqué comme lu dans Komga et Kavita. Ils sont retrouvés par leurs fichiers, donc seuls les chapitres téléchargés en CBZ comptent. Un chapitre qu’un serveur n’affiche pas encore attend son prochain scan, une semaine au plus, et rien n’est perdu pendant qu’un serveur est absent. Lire dans Komga ou Kavita ne change rien dans Mangarove.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = à l’instant
automation-ago-minutes = il y a { $count } min
automation-ago-hours = il y a { $count } h
automation-ago-days = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}

## New chapters: messages and notifications

automation-new-chapters = Nouveaux chapitres
automation-notify = Me prévenir des nouveaux chapitres
automation-notify-help = Par des notifications sur les appareils activés ci-dessous, et dans Telegram s’il est connecté. Un message par vérification, une fois que les chapitres s’ouvrent vraiment.
automation-categories = Seulement pour ces catégories
automation-categories-help = Ne coche rien pour être prévenu de toute la bibliothèque.
automation-quiet = Ne pas déranger
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = De
automation-quiet-to = à
automation-quiet-help = Les messages attendent jusque-là, et les chapitres arrivés entre-temps arrivent en un seul message. Les heures sont celles du serveur.
automation-private = Catégories privées
automation-private-count = Compter seulement
automation-private-names = Nommer les titres
automation-private-help = Sans noms, un message dit « 1 nouveau chapitre dans les catégories privées ».
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = Langue des messages
automation-language-default = Par défaut (English)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (inachevé)
automation-language-help = Pour Telegram, les notifications sur les appareils et les webhooks, qui partent sans appareil d’où prendre la langue.

## Notifications on this device

automation-push = Notifications sur cet appareil
automation-push-no-key = Le serveur n’a pas pu créer sa clé pour les notifications. Son journal indique pourquoi.
automation-push-looking = Recherche…
automation-push-switch-on = Activer
automation-push-test = Envoyer une notification de test
automation-push-help = Les nouveaux chapitres, selon les réglages ci-dessus, même quand Mangarove est fermé. Sur iPhone ou iPad, ajoute d’abord Mangarove à l’écran d’accueil. Les notifications passent par le service push de l’éditeur de ton navigateur (Google, Mozilla, Apple ou Microsoft), mais ne contiennent aucun titre : quand l’une arrive, l’app demande à Mangarove ce qui est nouveau.
automation-push-devices = Appareils
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , depuis { $day }
automation-push-some-time = un moment
automation-push-remove = Retirer
automation-push-remove-label = Retirer { $device }
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $browser } sur { $system }
automation-push-device-unknown = Un navigateur
automation-push-unknown = Le service push de ce navigateur n’est pas connu de Mangarove
automation-push-not-on = Cet appareil n’est pas activé

## Telegram

automation-telegram-refused = Telegram a définitivement refusé le dernier message : { $why }. Le bot a peut-être été bloqué, ou son token remplacé.
automation-telegram-test = Envoyer un message de test
automation-telegram-unset = Définis TELEGRAM_BOT_TOKEN et TELEGRAM_CHAT_ID sur le serveur pour recevoir des messages sur les nouveaux chapitres.
automation-telegram-server = Défini sur le serveur avec TELEGRAM_BOT_TOKEN et TELEGRAM_CHAT_ID, donc non modifiable ici.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = Connecté : { $bot } envoie des messages à { $chat }.
automation-telegram-token-end = Token se terminant par …{ $end }
automation-telegram-disconnect = Déconnecter
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = Crée un bot : dans Telegram, ouvre { $botfather }, envoie { $command }, et choisis un nom et un nom d’utilisateur se terminant par bot. Il répond avec un token.
automation-telegram-step-token = Colle le token ici. Il reste sur le serveur, et seuls ses quatre derniers caractères sont affichés.
automation-telegram-token-label = Token du bot
automation-telegram-check = Vérifier
# $open is a button that opens the bot.
automation-telegram-step-start = Ouvre le bot et appuie sur Démarrer : { $open }
automation-telegram-open = Ouvrir @{ $bot }
automation-telegram-group = Pour un groupe, ajoute-y le bot et envoie { $code } dans le groupe. Le code fonctionne une fois, pendant dix minutes.
automation-telegram-waiting = En attente de ton appui sur Démarrer…
automation-telegram-chat-example = ID de discussion, comme 123456789
automation-telegram-chat-label = ID de discussion
automation-telegram-connect = Connecter
# Why a bot could not be connected.
automation-telegram-on-server = Telegram est configuré sur le serveur
automation-telegram-not-token = Ça ne ressemble pas à un token de bot. Il contient deux-points, comme 123456:ABC-DEF…
automation-telegram-token-refused = Telegram n’a pas accepté ce token. Copie-le à nouveau depuis @BotFather.
automation-telegram-webhook = Ce bot transmet ses messages à un autre programme (un webhook), donc Mangarove ne peut pas voir le code. Saisis plutôt l’ID de discussion.
automation-telegram-other-reader = Un autre programme lit les messages de ce bot, donc Mangarove ne peut pas voir le code. Saisis plutôt l’ID de discussion.
automation-telegram-expired = Le code a expiré. Recommence.
automation-telegram-not-chat = Un ID de discussion est un nombre, comme 123456789 ou -1001234567890, ou un nom de canal comme @monCanal
automation-telegram-token-first = Colle d’abord le token du bot
# $why is Telegram's answer.
automation-telegram-no-welcome = Le message de bienvenue n’est pas arrivé : { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = ta discussion

## Webhooks

automation-webhooks = Webhooks
automation-webhooks-intro = Mangarove appelle ces adresses quand quelque chose se passe : pour Home Assistant, ntfy, Discord, n8n et d’autres. Chaque appel est signé avec le secret du webhook ; docs/automation.md dans le dépôt de Mangarove montre comment le vérifier. Les titres des catégories privées sont seulement comptés, comme dans les messages.
automation-webhook-test = Tester
automation-webhook-copy-title = Copier le secret qui signe ses appels
automation-webhook-copy = Copier le secret
automation-webhook-remove-label = Supprimer le webhook
automation-webhook-remove = Supprimer
automation-webhook-local = Sur cette machine ou ton propre réseau : vérifie que c’est bien l’adresse voulue.
automation-webhook-switch-on = Activer
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = En échec depuis le { $since }. Il est réessayé quelques fois, puis désactivé au bout de trois jours.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $day } { $mon } { $time } UTC
automation-webhook-address = Adresse
# The kind of message a webhook gets.
automation-webhook-form = Formulaire
automation-webhook-json = JSON (Home Assistant, n8n et d’autres)
# Which events call the webhook.
automation-webhook-when = Quand
automation-webhook-categories = Seulement les titres dans
automation-webhook-categories-help = Ne coche rien pour toute la bibliothèque.
automation-webhook-add = Ajouter un webhook
automation-webhook-choose-event = Choisis au moins un événement
automation-webhook-most = Au plus { $count } webhooks
automation-webhook-none = Ce webhook n’existe pas
automation-webhook-not-address = Utilise une adresse qui commence par http:// ou https://
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = Désactivé après trois jours d’échecs : { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = pas de réponse en 10 secondes
automation-webhook-redirect = { $status } : une redirection vers une autre adresse n’a pas été suivie
automation-webhook-status = le destinataire a répondu { $status }

## Scripts on the Automation settings

js-automation-failed = Ça n’a pas marché. Réessaie.
js-automation-saved = Enregistré
js-automation-sent-telegram = Envoyé. Regarde dans Telegram.
js-automation-push-ios = Sur iPhone ou iPad, ajoute Mangarove à l’écran d’accueil, puis active les notifications depuis là.
js-automation-push-none = Ce navigateur ne peut pas recevoir de notifications.
js-automation-push-blocked = Les notifications sont bloquées pour ce site. Autorise-les dans les paramètres du navigateur pour ce site, puis reviens.
js-automation-push-switch-off = Désactiver
js-automation-push-switch-on = Activer
js-automation-push-on = Activé pour cet appareil.
js-automation-push-off = Désactivé pour cet appareil.
# $why is what went wrong.
js-automation-failed-because = Ça n’a pas marché : { $why }
js-automation-push-sent = Envoyée. Elle devrait s’afficher dans un instant.
# On the button after copying a secret.
js-automation-copied = Copié
js-automation-webhook-remove = Supprimer ce webhook ?
js-automation-webhook-remove-yes = Supprimer
js-automation-webhook-sent = Envoyé. Le destinataire a répondu.
js-automation-webhook-failed = Il n’est pas arrivé : { $why }
js-automation-telegram-stop = Arrêter d’envoyer des messages sur Telegram ? Le bot lui-même reste tel quel.
js-automation-telegram-stop-yes = Arrêter

## Favourites

automation-favourites-heading = Favoris
automation-favourites = Favoris
automation-favourites-help = Une étoile sur les titres que tu préfères, une rangée et un filtre pour eux dans la bibliothèque, et leur propre page. Les titres restent dans leurs catégories.
automation-favourite-ahead = Chapitres à garder téléchargés pour les favoris
automation-favourite-ahead-same = Comme pour les autres
automation-favourite-ahead-help = Pour les favoris, à la place du nombre ci-dessus, pour que les titres que tu suis le plus soient toujours prêts.
automation-favourites-only = Seulement les favoris
automation-favourites-only-help = Les messages et les notifications ne parlent que des nouveaux chapitres des favoris, dans les catégories choisies.
