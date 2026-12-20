# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = Maintenance
# Link back to the Settings page.
maintenance-back = Paramètres
maintenance-intro = Entretien de Suwayomi et de Mangarove. La plupart du temps, rarement nécessaire.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = Sections
# The row of links to the parts of the page.
maintenance-nav-backups = Sauvegardes
maintenance-nav-clearing = Nettoyage
maintenance-nav-version = Version
maintenance-nav-covers = Couvertures
maintenance-nav-attention = À vérifier
maintenance-nav-errors = Erreurs

## Maintenance: backups

maintenance-backup-heading = Sauvegardes de Suwayomi
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = Une sauvegarde contient ta bibliothèque, tes catégories, ce qui a été lu et les paramètres. { $warning } Elle arrive directement sur cet appareil sous forme de téléchargement et n’est conservée nulle part ailleurs.
maintenance-backup-intro-warning = Elle peut aussi contenir des connexions aux services de suivi, alors garde-la en lieu sûr et ne la partage pas.
# Opens the list of what goes into a backup.
maintenance-backup-choose = Choisir le contenu
maintenance-backup-manga = Titres de la bibliothèque
maintenance-backup-categories = Catégories
maintenance-backup-chapters = Chapitres et ce qui a été lu
maintenance-backup-history = Historique de lecture
maintenance-backup-tracking = Services de suivi
maintenance-backup-tracking-hint = Peut contenir des connexions aux sites de suivi.
maintenance-backup-client-data = Données d’apps comme Mangarove
maintenance-backup-client-data-hint = Notes, groupes masqués et autres réglages conservés dans Suwayomi.
maintenance-backup-server-settings = Paramètres de Suwayomi
maintenance-backup-make = Créer une sauvegarde
maintenance-backup-unreadable = Ce fichier n’est pas une sauvegarde lisible par Suwayomi. Il est peut-être endommagé, tronqué, ou vient d’une autre app.
maintenance-restore-heading = Vérifier ou restaurer une sauvegarde
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = Choisis un fichier de sauvegarde. Il est d’abord vérifié ; rien ne change tant que tu ne le restaures pas. Jusqu’à { $most } Mo.
maintenance-restore-choose = Choisir un fichier de sauvegarde
maintenance-restore-start = Restaurer cette sauvegarde
maintenance-restore-dialog-title = Restaurer cette sauvegarde ?
maintenance-restore-dialog-adds = Les titres, catégories et ce qui a été lu dans la sauvegarde s’ajoutent à ce que Suwayomi a maintenant.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }, de même que les données d’apps comme Mangarove : notes, groupes masqués et autres.
maintenance-restore-dialog-replace = Les paramètres de la sauvegarde remplacent ceux que Suwayomi a maintenant
maintenance-restore-dialog-undo = C’est irréversible. Crée d’abord une sauvegarde si tu veux pouvoir revenir à l’état actuel.
maintenance-restore-cancel = Annuler
maintenance-restore-confirm = Restaurer

## Maintenance: clearing

maintenance-clearing-heading = Nettoyage
maintenance-clear-images-heading = Images en cache
maintenance-clear-images-hint = Utile quand des pages ou des couvertures semblent cassées ou périmées, ou pour libérer de l’espace sur le serveur.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = Vider
maintenance-clear-images-confirm = Vider les images en cache ? Les pages et couvertures gardées pendant la navigation sont supprimées et récupérées à nouveau depuis les sources si besoin. Les chapitres téléchargés et les couvertures de ta bibliothèque restent.
maintenance-clear-images = Vider les images en cache
maintenance-clear-browser-heading = Cookies et cache du navigateur intégré
maintenance-clear-browser-hint = Suwayomi ouvre certains sites dans son propre navigateur. Le vider aide quand une source échoue sans cesse à la vérification du site, ou redemande sans cesse de se connecter.
maintenance-clear-browser-confirm = Vider les cookies et le cache du navigateur intégré ? Les connexions aux sources et les vérifications de site réussies sont oubliées.
maintenance-clear-browser = Vider les cookies et le cache

## Maintenance: the version of Suwayomi

maintenance-version-heading = Version de Suwayomi
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = Chercher une version plus récente
maintenance-version-install = Installer une nouvelle version revient à la personne qui gère le serveur.
maintenance-version-unknown = Suwayomi ne répond pas, sa version est donc inconnue.

## Maintenance: covers

maintenance-covers-heading = Couvertures
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
    [one] { $count } couverture conservée, { $size }.
   *[other] { $count } couvertures conservées, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = Chapitres téléchargés : { $size }. { $link }
maintenance-downloads-see = Voir Téléchargements
maintenance-covers-explain = Mangarove garde définitivement une petite copie de chaque couverture, donc une nouvelle couverture sur la source n’apparaît pas d’elle-même. Pour récupérer la nouvelle couverture d’un titre, utilise Nouvelle couverture sur sa page, sous Autre.
# The button that confirms, in the question before it.
maintenance-covers-again-yes = Refaire
maintenance-covers-again-confirm = Refaire toutes les couvertures ? Elles sont refaites depuis Suwayomi pendant que tu navigues, ce qui est plus lent pendant un moment.
maintenance-covers-again = Refaire toutes les couvertures

## Maintenance: titles that need attention

maintenance-attention-heading = Titres à vérifier
# $cause is an error, often in English.
maintenance-attention-unread = La dernière vérification n’a pas pu être lue : { $cause }
maintenance-attention-none = Rien à vérifier.
maintenance-attention-hint = Déplace un titre vers une autre source, ou actualise-le pour interroger à nouveau sa source.
maintenance-attention-move = Déplacer
maintenance-attention-refresh = Actualiser
# Under a title, why it needs attention.
maintenance-trouble-no-source = Sa source n’est pas installée
maintenance-trouble-no-chapters = Il n’a aucun chapitre
maintenance-trouble-failed-check = Il a échoué lors de la dernière recherche de nouveaux chapitres

## Maintenance: the last errors

maintenance-errors-heading = Dernières erreurs
maintenance-errors-none = Aucune erreur depuis le démarrage de Mangarove.
maintenance-errors-count = { $count ->
    [one] { $count } erreur depuis le démarrage de Mangarove
   *[other] { $count } erreurs depuis le démarrage de Mangarove
}
maintenance-errors-hint = Les adresses, clés et tokens sont masqués, pour qu’elles puissent être partagées dans un signalement.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }, { $place }, { $times } fois
# When the time of an error is not known.
maintenance-some-time = à un moment inconnu
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = un titre privé

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file } a été écrit par un Mangarove plus récent (format { $found }, celui-ci connaît { $known }). Ce que cette version comprend est utilisé ; le fichier d’origine est conservé sous le nom { $copy }.
# $cause is an error in English.
maintenance-file-damaged = { $file } n’a pas pu être lu ({ $cause }), Mangarove a donc démarré sans lui.
maintenance-file-damaged-kept = { $file } n’a pas pu être lu ({ $cause }), Mangarove a donc démarré sans lui. Le fichier est conservé sous le nom { $copy }.

## Maintenance: texts for the page's script

js-maintenance-backup-making = Création de la sauvegarde. Avec une grande bibliothèque, cela peut prendre une minute.
js-maintenance-backup-failed = La sauvegarde n’a pas pu être créée. Suwayomi est peut-être occupé ou hors ligne. Réessaie.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = Sauvegarde créée : { $name }, { $size }. Garde-la en lieu sûr.
js-maintenance-file-too-big = { $name } fait { $size }, plus que ce qu’une sauvegarde peut faire.
js-maintenance-checking = Vérification de { $name }…
js-maintenance-not-sent = Le fichier n’a pas pu être envoyé. Réessaie.
js-maintenance-too-large = Ce fichier est trop gros pour être une sauvegarde.
js-maintenance-no-answer = Suwayomi n’a pas répondu. Réessaie.
js-maintenance-readable = { $name } est une sauvegarde lisible par Suwayomi.
# $list is a list of names.
js-maintenance-missing-sources = Sources utilisées qui ne sont pas installées : { $list }. Leurs titres reviennent, mais ne reçoivent pas de nouveaux chapitres tant que la source n’est pas installée.
js-maintenance-missing-trackers = Services de suivi utilisés auxquels tu n’es pas connecté : { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = En attente de démarrage
js-maintenance-step-categories = Restauration des catégories
js-maintenance-step-manga = Restauration des titres
js-maintenance-step-meta = Restauration des données d’apps
js-maintenance-step-settings = Restauration des paramètres
js-maintenance-step-other = Restauration
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step } : { $done } sur { $total }…
js-maintenance-restored = La sauvegarde est restaurée.
js-maintenance-restore-failed = La restauration a échoué en cours de route. Ce qui a été restauré jusque-là reste.
js-maintenance-sending = Envoi de la sauvegarde…
js-maintenance-restore-not-started = La restauration n’a pas pu démarrer. Réessaie.
js-maintenance-cleared-images = Les images en cache sont vidées.
js-maintenance-cleared-browser = Les cookies et le cache du navigateur intégré sont vidés.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = Recherche…
js-maintenance-version-failed = Impossible de chercher une version plus récente. Suwayomi n’a peut-être pas de connexion à Internet.
js-maintenance-newest = C’est la version la plus récente.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = Une version plus récente est sortie : { $tag }.{ " " }
js-maintenance-what-is-new = Nouveautés
js-maintenance-covers-again = Les couvertures sont refaites pendant que tu navigues.

## Downloads: the page

downloads-title = Téléchargements
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = Automatisation
downloads-stored-heading = Sur le serveur
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove a arrêté de télécharger de lui-même. { $why } Modifie la limite sous { $link }.
downloads-own = { $count ->
    [one] Mangarove a téléchargé { $count } de ces chapitres de lui-même.
   *[other] Mangarove a téléchargé { $count } de ces chapitres de lui-même.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
    [one] Mangarove a téléchargé { $count } de ces chapitres de lui-même, sur { $limit } au maximum.
   *[other] Mangarove a téléchargé { $count } de ces chapitres de lui-même, sur { $limit } au maximum.
}
# $free and $total are sizes such as 120 GB.
downloads-disk = Le disque a { $free } libres sur { $total }.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = Le disque a { $free } libres sur { $total }, { $warning }.
downloads-disk-nearly-full = presque plein
downloads-stored-none = Aucun chapitre n’est téléchargé.
downloads-stored-summary = { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
} de { $titles ->
    [one] { $titles } titre
   *[other] { $titles } titres
}, dont { $read } lus.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = Supprimer
downloads-delete-read-confirm = { $count ->
    [one] Supprimer { $count } chapitre que tu as lu ? Ceux en marque-page restent.
   *[other] Supprimer { $count } chapitres que tu as lus ? Ceux en marque-page restent.
}
downloads-delete-read-title = Supprimer les chapitres lus
downloads-delete-read = Supprimer les lus
downloads-delete-all-confirm = { $count ->
    [one] Supprimer le { $count } chapitre du serveur ?
   *[other] Supprimer les { $count } chapitres du serveur ?
}
downloads-delete-all-title = Supprimer tous les téléchargements
downloads-delete-all = Tout supprimer
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count ->
        [one] { $count } chapitre
       *[other] { $count } chapitres
    }
   *[other] { $count ->
        [one] { $count } chapitre, { $read } lu
       *[other] { $count } chapitres, { $read } lus
    }
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = Supprimer les chapitres lus de { $title } ?
downloads-title-delete-read-label = Supprimer les chapitres lus de { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-read = Lus
downloads-title-delete-all-confirm = Supprimer tous les chapitres téléchargés de { $title } ?
downloads-title-delete-all-label = Supprimer tous les téléchargements de { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-all = Tous

## Downloads: new chapters

downloads-new-heading = Nouveaux chapitres
downloads-new-who = Qui télécharge les nouveaux chapitres automatiquement
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] Deux choses téléchargent des chapitres automatiquement. { $suwayomi } peut télécharger les nouveaux chapitres dès qu’une vérification les trouve, pour les catégories choisies ici. Ce sont les paramètres de Suwayomi, ils s’appliquent donc là-bas aussi. { $mangarove } peut garder les chapitres suivants téléchargés pendant que tu lis, sous { $link } (désactivé pour l’instant).
   *[other] Deux choses téléchargent des chapitres automatiquement. { $suwayomi } peut télécharger les nouveaux chapitres dès qu’une vérification les trouve, pour les catégories choisies ici. Ce sont les paramètres de Suwayomi, ils s’appliquent donc là-bas aussi. { $mangarove } garde les { $ahead } chapitres suivants téléchargés pendant que tu lis, sous { $link }.
}
downloads-new-suwayomi = Suwayomi télécharge les nouveaux chapitres
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = Comme d’habitude
downloads-include-always = Toujours
downloads-include-never = Jamais

## Downloads: the queue

downloads-queue-empty = Rien en attente.
downloads-queue-waiting = { $count } en attente
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count } en attente, { $failed }
downloads-queue-failed = { $count } en échec
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. En pause.
downloads-queue-pause = Pause
# Starts the paused queue again.
downloads-queue-resume = Reprendre
downloads-queue-retry-all = Tout réessayer
# The button that confirms, in the question before it.
downloads-queue-clear-yes = Vider
downloads-queue-clear-confirm = { $count ->
    [one] Retirer le { $count } chapitre de la file d’attente ?
   *[other] Retirer les { $count } chapitres de la file d’attente ?
}
downloads-queue-clear = Vider
downloads-queue-hint = Ouvre un titre pour enregistrer des chapitres sur le serveur.
downloads-queue-first-title = Télécharger ceux-ci en premier
downloads-queue-first = En premier
downloads-queue-cancel-title = Tout annuler pour ce titre
downloads-queue-cancel-label = Tout annuler pour { $title }
# After the name of a chapter that failed to download.
downloads-item-failed = · échec
downloads-item-failed-after = { $tries ->
    [one] · échec après { $tries } essai
   *[other] · échec après { $tries } essais
}
downloads-item-retry = Réessayer
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = Plus tôt : { $chapter }
downloads-item-later = Plus tard : { $chapter }
downloads-item-cancel = Annuler { $chapter }

## Downloads: texts for the page's script

js-downloads-not-done = Ça n’a pas marché. Réessaie.

## Duplicates: the list

duplicates-title = Doublons
duplicates-intro = Des titres probablement présents deux fois dans ta bibliothèque, en général depuis deux sources. La progression est alors partagée entre eux, et les deux sont vérifiés pour les nouveaux chapitres. Compare-les et gardes-en un : ce qui a été lu suit.
duplicates-none = Aucun titre ne semble être deux fois dans ta bibliothèque.
# Why titles are thought to be the same.
duplicates-same-name = Même nom
duplicates-by-anilist = D’autres noms correspondent, selon AniList
duplicates-similar = Noms similaires, moins sûr
duplicates-no-source = Source non installée
duplicates-unread = { $count ->
    [one] { $count } non lu
   *[other] { $count } non lus
}
duplicates-compare = Comparer
# Marks a group as not being the same title.
duplicates-dismiss = Pas le même

## Duplicates: comparing

duplicates-compare-title = Comparer
duplicates-nothing-to-compare = Rien à comparer
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = Choisis de deux à six titres de ta bibliothèque dans { $link }.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = Ouvrir le chapitre
duplicates-open-from-each = de chacun
# Labels of the facts about each title.
duplicates-fact-source = Source
duplicates-fact-status = Statut
duplicates-fact-author = Auteur
duplicates-fact-chapters = Chapitres
duplicates-fact-newest = Dernier
duplicates-fact-missing = Manquants
duplicates-fact-read = Lus
duplicates-fact-bookmarked = Marque-pages
duplicates-fact-downloaded = Téléchargés
# The source of a title is not installed.
duplicates-not-installed = Non installée
duplicates-author-unknown = Inconnu
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = Aucun
duplicates-more-gaps = et { $count } autres trous
duplicates-date-unknown = date inconnue
duplicates-today = aujourd’hui
duplicates-yesterday = hier
duplicates-days-ago = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}
duplicates-months-ago = { $count ->
    [one] il y a { $count } mois
   *[other] il y a { $count } mois
}
duplicates-years-ago = { $count ->
    [one] il y a { $count } an
   *[other] il y a { $count } ans
}
duplicates-open = Ouvrir { $chapter }
duplicates-no-chapter = Pas de chapitre { $number } ici
duplicates-keep-this = Garder celui-ci

## Duplicates: keeping one

duplicates-keep-title = En garder un
duplicates-keep-heading = Garder celui-ci ?
duplicates-keep-counts = { $count ->
    [one] { $count } chapitre, { $read } lus
   *[other] { $count } chapitres, { $read } lus
}
# A title merged into the one kept, and its source.
duplicates-from = Depuis { $title } ({ $source })
duplicates-from-no-source = Depuis { $title } (source non installée)
duplicates-plan-read = Chapitres à marquer comme lus : { $count }.
duplicates-plan-started = Chapitres commencés qui gardent leur page : { $count }.
duplicates-plan-bookmarked = Marque-pages qui suivent : { $count }.
duplicates-plan-leaves = Ses catégories suivent, et il quitte ta bibliothèque.
duplicates-plan-nothing-unread = Rien de ce qui a été lu ne redevient non lu.
duplicates-keep-no-chapters = Ce titre n’a aucun chapitre, rien ne peut donc y être fusionné. Garde-en un autre.
duplicates-delete-downloads = { $count ->
    [one] Supprimer aussi le { $count } chapitre téléchargé depuis les autres. Sinon, il reste sur le serveur.
   *[other] Supprimer aussi les { $count } chapitres téléchargés depuis les autres. Sinon, ils restent sur le serveur.
}

## Duplicates: texts for the page's script

js-duplicates-none = Aucun titre ne semble être deux fois dans ta bibliothèque.
