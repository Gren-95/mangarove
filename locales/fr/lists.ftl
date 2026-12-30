# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = Mises à jour
lists-updates-none-unread = Aucun chapitre non lu ici.
lists-updates-none = Pas encore de nouveaux chapitres. Utilise Vérifier maintenant pour en chercher.
lists-show-older = Afficher les plus anciens
lists-unread-only = Non lus seulement
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (lu)
# After the chapters shown of a title: how many more there are.
lists-more = { $count } de plus
lists-titles = { $count ->
    [one] { $count } titre
   *[other] { $count } titres
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first } à { $last }
lists-all-chapters = { $count ->
    [one] { $count } chapitre
   *[other] Les { $count } chapitres
}
lists-read = Lire
lists-read-again = Relire
# Headings of the days in Updates and History.
lists-today = Aujourd’hui
lists-yesterday = Hier

## Checking for new chapters, at the top of Updates

lists-checking = Vérification { $finished } sur { $total }
lists-stuck = Aucun progrès depuis { $time } : en attente de { $title } ({ $source }).
lists-stuck-unknown = Aucun progrès depuis { $time }.
lists-stuck-hint = Une source qui ne répond jamais bloque ses autres titres, et Suwayomi n’abandonne pas. Arrête la vérification ; si cela se reproduit, redémarre Suwayomi.
# $date is like "1 Dec, 14:05".
lists-last-checked = Dernière vérification : { $date }
lists-not-checked = Pas encore vérifié
lists-check-now = Vérifier maintenant
lists-check-stop = Arrêter
lists-failed = { $count ->
    [one] { $count } titre n’a pas pu être vérifié
   *[other] { $count } titres n’ont pas pu être vérifiés
}
lists-failed-move-all = Les déplacer tous
lists-failed-move = Déplacer

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = Ce qui est vérifié, et à quelle fréquence
# Next to the heading above, after a dot.
lists-checked-never = jamais automatiquement
lists-checked-every = toutes les { $hours } heures
# $date is like "1 Dec, 14:05".
lists-checked-every-next = toutes les { $hours } heures, prochaine vers le { $date }
lists-checked-in-suwayomi = Ce sont les paramètres de Suwayomi, ils s’appliquent donc là-bas aussi.
lists-check-by-itself = Vérifier automatiquement
# Choices for how often Suwayomi checks.
lists-check-never = Jamais
lists-check-daily = Tous les jours
lists-check-weekly = Toutes les semaines
lists-check-every = Toutes les { $hours } heures
lists-leave-out = Ignorer les titres qui sont
lists-leave-out-completed = Terminés
lists-leave-out-not-started = Pas commencés
lists-leave-out-unread = Encore avec des chapitres non lus
lists-categories = Catégories
# A button next to each category.
lists-check-category = Vérifier
lists-check-only = Vérifier seulement { $category } maintenant
lists-skipped = Ignorés lors de la dernière vérification
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = dans { $category }, qui n’est jamais vérifiée
lists-skipped-completed = terminé
lists-skipped-not-started = pas commencé
lists-skipped-unread = a des chapitres non lus
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = Pas dans la bibliothèque
lists-skipped-by-suwayomi = Ignoré par Suwayomi

## History and Bookmarks

lists-history = Historique
lists-history-none = Les chapitres que tu lis s’affichent ici.
lists-continue = Continuer { $title }
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, page { $page }
lists-bookmarks = Marque-pages
lists-bookmarks-none = Ajoute un chapitre aux marque-pages depuis son menu ou depuis le lecteur pour le retrouver ici.

## Scripts on these pages

js-lists-failed = Ça n’a pas marché. Réessaie.

## Statistics

stats-title = Statistiques
# Under the big numbers at the top; $count is that number.
stats-this-week = chapitres cette semaine
stats-this-month = ce mois-ci
stats-last-week = { $count } la semaine dernière
stats-last-month = { $count } le mois dernier
stats-total = lus au total
stats-finished = { $count ->
    [one] titre terminé
   *[other] titres terminés
}
stats-streak = { $count ->
    [one] Tu as lu quelque chose { $count } jour d’affilée.
   *[other] Tu as lu quelque chose { $count } jours d’affilée.
}
stats-chart-days = Chapitres lus par jour, les { $days } derniers jours
stats-chart-weeks = Chapitres lus par semaine, les { $weeks } dernières semaines
stats-chart-months = Chapitres lus par mois, les { $months } derniers mois
stats-group-by = Regrouper par
stats-by-day = Jour
stats-by-week = Semaine
stats-by-month = Mois
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name } : { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = Semaine du { $date } : { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
}
# $from and $to are like "14:00".
stats-bar-hour = De { $from } à { $to } : { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
}
stats-today = Aujourd’hui
stats-nothing-in-time = Rien lu sur cette période pour l’instant.
stats-as-table = Afficher sous forme de tableau
# Column headings of the tables under the charts.
stats-column-chapters = Chapitres
stats-column-hour = Heure
stats-by-hour = Par heure de la journée
stats-by-weekday = Par jour de la semaine
stats-top-titles = Les plus lus
stats-top-sources = Sources les plus lues
stats-top-tags = Tags les plus lus
stats-nothing-yet = Rien lu pour l’instant.
stats-only-last-reading = Suwayomi ne garde que la dernière lecture de chaque chapitre. Un chapitre relu compte pour ce jour plus récent, et les lectures précédentes ne sont pas comptées.
stats-marked-together = Les chapitres marqués comme lus en une fois comptent dans les totaux et les listes, mais pas dans les graphiques, car on ne sait pas quand ils ont été lus.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = Calendrier
calendar-which-titles = Quels titres
calendar-whole-library = Toute la bibliothèque
calendar-estimated = Les sources ne publient pas de dates, les prochains chapitres sont donc estimés d’après les précédents.
# $time is like "14:05".
calendar-worked-out = Calculé à { $time }.
calendar-legend = Comment lire les couvertures
calendar-legend-sure = respecte son jour
calendar-legend-rough = à peu près à ce moment
calendar-legend-out = paru
calendar-this-week = Cette semaine
calendar-earlier-this-week = Plus tôt cette semaine
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = Semaines
calendar-previous-week = Semaine précédente
calendar-next-week = Semaine suivante
calendar-week-range = Du { $from } au { $to }
calendar-week-empty = Rien n’est sorti ni attendu cette semaine.
# Over today's column, in place of the weekday.
calendar-today-heading = Aujourd’hui
calendar-nothing-due = Rien de prévu
calendar-nothing = Aucun titre ne paraît assez régulièrement pour faire une estimation. Les titres ont d’abord besoin de quelques sorties.
calendar-late = Attendu plus tôt
calendar-days-late = { $count ->
    [one] { $count } jour de retard
   *[other] { $count } jours de retard
}
# What is expected of a title.
calendar-chapter = Chapitre { $number }
calendar-next-chapter = Chapitre suivant
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
}
# A chapter that came out, for screen readers.
calendar-out = paru

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = à peu près à ce moment
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = chaque { $weekday }
calendar-every-weeks = toutes les { $count } semaines
calendar-every-days = tous les { $count } jours
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }, tous les { $count } jours
calendar-around-day = vers { $day }
calendar-today = aujourd’hui
calendar-tomorrow = demain
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = Prochain chapitre : { $when }
calendar-next-late = Prochain chapitre : attendu plus tôt, { $day }

## On this device

offline-title = Sur cet appareil
# After the reason there is no connection, such as "This device has no network."
offline-still-works = Tu peux lire ce qui est gardé ici ; ta progression sera envoyée plus tard.
offline-try-again = Réessayer
offline-lost-title = Non connecté
offline-lost-waiting = La page s’ouvrira d’elle-même dès que le serveur répondra. Les pages déjà ouvertes restent accessibles par le menu, telles qu’elles étaient.
offline-empty = Rien ici pour l’instant. Ouvre le menu d’un chapitre et choisis Garder sur cet appareil.
offline-remove-read = Retirer les chapitres lus
offline-remove = Retirer de cet appareil
offline-space = Espace sur cet appareil
offline-limit = Garder au maximum
offline-no-limit = Sans limite
offline-when-full = Une fois atteint
offline-full-stop = S’arrêter et le signaler
offline-full-oldest = Retirer les plus anciens déjà lus
offline-drop-read = Retirer un chapitre de cet appareil une fois lu

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove a déménagé
offline-moved-heading = Mangarove a une nouvelle adresse
offline-moved-text = Redirection en cours. Les chapitres gardés sur cet appareil restent à l’ancienne adresse ; garde-les à nouveau là-bas.
offline-moved-go = Y aller

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = Cet appareil n’a plus assez de place pour enregistrer cela. Retire quelques chapitres qui y sont gardés.
js-lists-device-full = Il n’y a plus de place sur cet appareil.
# While a chapter is saved: $done of $total pages.
js-lists-saving = Enregistrement de { $name } : { $done } sur { $total }
js-lists-cannot-keep = Ce navigateur ne peut pas garder de chapitres.
js-lists-limit-reached = La limite de cet appareil est atteinte. Modifie-la sous Sur cet appareil.
js-lists-limit-reached-some = La limite de cet appareil est atteinte : { $kept } chapitres sur { $count } ont été enregistrés. Modifie-la sous Sur cet appareil.
js-lists-saved = { $n ->
    [one] Enregistré sur cet appareil
   *[other] { $n } chapitres enregistrés sur cet appareil
}
js-lists-saving-stopped = Enregistrement arrêté. { $kept } chapitres sur { $count } ont été enregistrés.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
    [one] { $count } chapitre, { $size }
   *[other] { $count } chapitres, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = { $kept } gardés.
js-lists-space-limit = { $kept } gardés sur { $limit } au maximum.
js-lists-space-left = { $kept } gardés, { $left } restants pour ce site.
js-lists-space-limit-left = { $kept } gardés sur { $limit } au maximum, { $left } restants pour ce site.
# Why the page asked for could not be loaded.
js-lists-offline-network = Cet appareil n’a pas de réseau.
js-lists-offline-unreachable = Le serveur est injoignable. Hors de chez toi, le VPN est peut-être désactivé.
js-lists-offline-down = Le serveur répond, mais Mangarove ne tourne pas.
js-lists-offline-slow = Le serveur met trop de temps.
js-lists-copy = Voici la page telle qu’elle était : { $when }.
js-lists-try-again = Réessayer
js-lists-lost-kept = Lire ce qui est gardé ici ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = Pas de réseau. Les chapitres gardés sur cet appareil s’ouvrent toujours.
js-lists-connection-unreachable = Impossible de joindre le serveur. Les chapitres gardés sur cet appareil s’ouvrent toujours.
js-lists-connection-suwayomi = Suwayomi ne répond pas. Les pages déjà ouvertes fonctionnent toujours.
js-lists-connection-signin = Ta session a expiré.
js-lists-sign-in = Se connecter
js-lists-connection-ok = Mangarove et Suwayomi répondent.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = Connexion, vérifiée à { $time } : { $state }

## Categories, a section of Settings

categories-title = Catégories
categories-kept-in-suwayomi = Conservées dans Suwayomi, pour tous les appareils.
categories-new = Nouvelle catégorie
categories-add = Ajouter
categories-none = Ajoute une catégorie pour trier ta bibliothèque.
categories-choose-icon = Choisir une icône
categories-is-private = Privée : ses titres restent hors de vue tant qu’ils ne sont pas affichés
categories-make-private = Rendre privée
categories-order = Ordre de { $category }
categories-order-hint = Faites glisser, ou utilisez les flèches haut et bas
categories-more = Plus pour { $category }
categories-not-private = Ne plus rendre privée
categories-use-finished = Utiliser pour les titres terminés
categories-not-finished = Ne plus utiliser pour les titres terminés
categories-is-finished = Pour les titres terminés
categories-rename = Renommer
categories-delete = Supprimer
# The dialog for choosing the icon of a category.
categories-icon = Icône
categories-icon-where = Affichée à côté de la catégorie dans le menu.
categories-no-icon = Aucune icône
js-lists-category-new-name = Nouveau nom pour { $name }
js-lists-category-rename = Renommer
js-lists-category-delete-sure = Supprimer « { $name } » ? Ses titres restent dans ta bibliothèque.
js-lists-category-delete = Supprimer
js-lists-category-icon-for = Icône pour { $name }

## Private categories, a section of Settings

privacy-title = Catégories privées
privacy-about = Les titres d’une catégorie privée restent hors de la bibliothèque, des Mises à jour, de l’Historique, des Marque-pages, des Téléchargements, des flux et des messages jusqu’à ce que tu choisisses Afficher le privé dans le menu. Rends une catégorie privée avec le cadenas à côté d’elle sous Catégories.
privacy-no-protection = Cela garde les choses hors de vue sur un écran partagé. Ce n’est pas une protection : une fois affichés, les titres sont envoyés normalement, et Suwayomi lui-même affiche tout.
privacy-change-pin = Changer le PIN
privacy-ask-pin = Demander un PIN avant de les afficher
privacy-new-pin = Nouveau PIN
privacy-pin = PIN
privacy-save = Enregistrer
privacy-no-pin = Aucun PIN
privacy-show-first = Affiche d’abord les catégories privées pour modifier cela.
js-lists-category-moved = { $name } est maintenant numéro { $place }
