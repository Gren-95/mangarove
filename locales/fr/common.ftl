# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $day } { $month }
# 1 Dec
date-day-mon = { $day } { $mon }
# 1 Dec, 14:05
date-day-mon-time = { $day } { $mon } à { $time }
# Tue 1 Dec
date-wd-day-mon = { $wd } { $day } { $mon }
# 1 December 2026
date-day-month-year = { $day } { $month } { $year }
# 1 Dec 2026
date-day-mon-year = { $day } { $mon } { $year }
# December 2026
date-month-year = { $month } { $year }
# Tuesday, 1 December
date-weekday-day-month = { $weekday } { $day } { $month }

month-1 = janvier
month-2 = février
month-3 = mars
month-4 = avril
month-5 = mai
month-6 = juin
month-7 = juillet
month-8 = août
month-9 = septembre
month-10 = octobre
month-11 = novembre
month-12 = décembre
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = janvier
month-alone-2 = février
month-alone-3 = mars
month-alone-4 = avril
month-alone-5 = mai
month-alone-6 = juin
month-alone-7 = juillet
month-alone-8 = août
month-alone-9 = septembre
month-alone-10 = octobre
month-alone-11 = novembre
month-alone-12 = décembre
month-short-1 = janv.
month-short-2 = févr.
month-short-3 = mars
month-short-4 = avr.
month-short-5 = mai
month-short-6 = juin
month-short-7 = juil.
month-short-8 = août
month-short-9 = sept.
month-short-10 = oct.
month-short-11 = nov.
month-short-12 = déc.

# Monday is 1.
weekday-1 = lundi
weekday-2 = mardi
weekday-3 = mercredi
weekday-4 = jeudi
weekday-5 = vendredi
weekday-6 = samedi
weekday-7 = dimanche
weekday-short-1 = lun.
weekday-short-2 = mar.
weekday-short-3 = mer.
weekday-short-4 = jeu.
weekday-short-5 = ven.
weekday-short-6 = sam.
weekday-short-7 = dim.

## Words shared by many pages

common-library = Bibliothèque
common-settings = Paramètres
common-to-top = Retour en haut
common-about = À propos
common-signed-in = Connecté en tant que { $user }.
common-sign-out = Se déconnecter
common-cancel = Annuler
common-ok = OK
common-show = Afficher
common-close = Fermer
common-try-again = Réessayer
common-go-to-library = Aller à la bibliothèque
common-titles = { $count ->
    [one] { $count } titre
   *[other] { $count } titres
}
common-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
common-hours = { $count ->
    [one] { $count } heure
   *[other] { $count } heures
}
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = { $number ->
    [one] { $count } non lu
   *[other] { $count } non lus
}

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = Aller au contenu
# Names the menu for screen readers.
common-nav-main = Principal
common-show-categories = Afficher les catégories
common-show-categories-title = Afficher ou masquer les catégories
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = { $waiting } en attente, { $failed } en échec
common-downloads-failed = { $count } en échec
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = Plus

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = Parcourir
place-updates = Mises à jour
place-history = Historique
place-bookmarks = Marque-pages
place-downloads = Téléchargements
place-device = Sur cet appareil
place-device-short = Appareil
place-calendar = Calendrier
place-stats = Statistiques
place-favourites = Favoris

## Private categories and blurred covers, switched in the menu

common-hide-private = Masquer le privé
common-hide-private-title = Remettre les catégories privées hors de vue
common-show-private = Afficher le privé
common-show-private-title = Afficher les catégories privées
common-blur-switch = Flouter les couvertures
common-blur-switch-title = Flouter toutes les couvertures, ou les afficher à nouveau
# The dialog that shows private categories: for how long.
common-show-private-for = Pendant
common-show-private-visit = Cette visite
# A title from a private category, opened while those are out of sight.
common-out-of-sight = Hors de vue
common-out-of-sight-text = Ce titre est dans une catégorie privée. Affiche les catégories privées pour l’ouvrir.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = Toute personne qui peut atteindre cette adresse peut utiliser Mangarove.
common-open-warning = { $first } Définis AUTH_USER et AUTH_PASSWORD_HASH pour sa propre connexion, ou place devant lui un proxy qui en demande une. docs/reverse-proxy.md dans le dépôt de Mangarove explique comment faire.
common-open-warning-ok = Je sais

## Filter menus. $menu is the name of the menu.

common-filters = Filtres
common-filters-clear = Effacer les filtres
common-filter-any = Tous
common-filter-only = Seulement
common-filter-hide = Masquer
common-filter-show = Afficher
common-filter-hidden = { $name } : masqués
common-filter-remove = Retirer le filtre : { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = Par défaut
common-filter-descending = { $name }, décroissant
common-filter-ascending = { $name }, croissant

## Keys, as About and the reader list them

common-key-right = Flèche droite
common-key-left = Flèche gauche
common-key-down = Flèche bas
common-key-up = Flèche haut
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } ou { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - et +
# The Escape key, as written on keyboards.
common-key-esc = Échap
common-shortcut-search = Chercher dans la bibliothèque
common-shortcut-next = Chapitre suivant
common-shortcut-previous = Chapitre précédent
common-shortcut-scroll = Défiler tout seul, ou s’arrêter
common-shortcut-speed = Plus lent et plus rapide pendant le défilement
common-shortcut-leave = Quitter le lecteur
common-letters-off = Les touches d’une seule lettre ou d’un seul signe sont désactivées dans les paramètres. Les flèches, Espace, Page préc., Page suiv. et Échap fonctionnent toujours.

## About, in Settings

common-about-text = Un lecteur web rapide pour ta bibliothèque Suwayomi.
common-about-keyboard = Clavier
common-about-website = Site web
# What changed in this version.
common-about-new = Nouveautés
common-about-source = Code source
common-about-report = Signaler un problème
common-about-donate = Soutenir Mangarove
common-about-license = Logiciel libre sous licence GPL-3.0.
# In place of Suwayomi's version.
common-about-not-answering = Ne répond pas
common-about-untested = Mangarove a été testé avec les versions de Suwayomi { $oldest } à { $newest }, pas { $version }. La plupart des choses devraient marcher ; si quelque chose échoue, signale-le.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi n’a pas compris : { $fields }. Son API a changé ; signale-le.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = Pas encore vérifiée
common-dot-answering = Répond
common-dot-slow = Répond lentement
common-dot-unsure = N’a pas répondu une fois
common-dot-failing = Ne répond pas
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, en { $seconds } s
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state } : { $error }
common-dot-checked = { $state }. Vérification : { $date }

## Pages that did not load

common-failure-title = Cette page ne s’est pas chargée
common-failure-unreachable = Mangarove ne peut pas joindre Suwayomi
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove lit tout via Suwayomi, et l’a interrogé à { $address } sans réponse. En général :
common-failure-down-starting = Suwayomi ne tourne pas, ou démarre encore : cela peut prendre une minute.
common-failure-down-address = SUWAYOMI_URL pointe ailleurs. Dans un conteneur, localhost est le conteneur lui-même : utilise le nom ou l’adresse de celui de Suwayomi.
common-failure-down-login = Suwayomi demande une connexion : définis SUWAYOMI_AUTH, SUWAYOMI_USER et SUWAYOMI_PASSWORD.

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi n’a pas répondu
common-why-down-advice = Mangarove lit tout via Suwayomi, qui est peut-être en train de redémarrer. Réessaie dans un instant.
common-why-login = Suwayomi a refusé la connexion
common-why-login-advice = Suwayomi demande une connexion et n’a pas accepté celle de Mangarove. Vérifie SUWAYOMI_AUTH, SUWAYOMI_USER et SUWAYOMI_PASSWORD sur le serveur, puis redémarre Mangarove.
common-why-unknown = Ce chapitre n’existe plus
common-why-unknown-advice = La liste des chapitres de ce titre a changé depuis la création de ce lien. Ouvre le titre pour retrouver le chapitre.
common-why-gone = Ce chapitre a disparu de la source
common-why-gone-advice = La source l’a retiré ou renuméroté. Actualiser la liste des chapitres le retrouve en général, sous un nouveau numéro.
common-why-source = La source a un problème
common-why-source-advice = Réessayez plus tard ou déplacez le titre vers une autre source.
common-said-uninstalled = Son extension n’est plus installée. Réinstallez-la dans Parcourir ou déplacez le titre vers une autre source.
common-said-slow = Le site a mis trop de temps à répondre.
common-said-busy = Le site demande une pause : trop de visites en peu de temps.
common-said-blocked = Le site a refusé la visite, souvent pour écarter les robots.
common-said-login = Le site demande une connexion. Cela se fait dans les réglages de la source.
common-said-gone = Le site n’a plus cela.
common-said-broken = Le site lui-même est en panne en ce moment.
common-said-unreachable = Le site est introuvable ou injoignable. Il est peut-être hors ligne ou a déménagé.
common-said-empty = La source ne propose aucun chapitre pour ce titre.
common-said-changed = Le site a changé et l’extension ne sait plus le lire. Une mise à jour de l’extension règle souvent cela.
common-said-unclear = Un problème est survenu à la source.
common-said-details = Détails techniques

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = Nouveaux chapitres

## Texts for scripts

js-common-ok = OK
js-common-cancel = Annuler
js-common-failed = Ça n’a pas marché. Réessaie.
js-common-pin-wrong = Ce PIN n’est pas bon.
js-common-pin-too-many = Trop d’essais erronés. Attends quelques minutes.
# Under a search field: the searches made before on this device.
js-common-recent = Recherches récentes
js-common-recent-clear = Effacer
js-common-recent-remove = Retirer { $search } des recherches récentes

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = Ta bibliothèque de mangas

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = Connexion
common-login-user = Nom
common-login-password = Mot de passe
common-login-button = Se connecter
common-login-wrong = Ce nom et ce mot de passe ne correspondent pas.
common-login-resting = { $minutes ->
    [one] Trop d’essais. Réessaie dans { $minutes } minute.
   *[other] Trop d’essais. Réessaie dans { $minutes } minutes.
}
# The form was sent from another site.
common-login-elsewhere = Connecte-toi depuis la page de Mangarove elle-même.
common-login-failed = La connexion a échoué : le serveur n’a pas pu enregistrer la session. Consulte son journal.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = Connecte-toi d’abord.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = Se connecter avec { $provider }
common-login-oidc-down = { $provider } n’a pas répondu, la connexion par ce biais ne fonctionne donc pas pour l’instant. Réessaie plus tard.
common-login-oidc-refused = { $provider } ne t’a pas laissé entrer, ou la connexion a été interrompue.
common-login-oidc-stale = Cette connexion a été lancée ailleurs ou il y a trop longtemps. Recommence-la ici.
common-login-oidc-token = { $provider } a répondu, mais sa réponse n’a pas passé la vérification. Le journal du serveur indique pourquoi.
common-login-oidc-group = Tu es connecté là-bas, mais pas dans un groupe autorisé à utiliser Mangarove.
# On the login page after signing out.
common-login-signed-out = Tu es déconnecté.
common-updates-fresh = { $count ->
    [one] Un titre a de nouveaux chapitres
   *[other] { $count } titres ont de nouveaux chapitres
}
common-find = Tout rechercher
common-find-what = Titres, pages et réglages
js-common-find-sources = Chercher « { $text } » dans toutes les sources
