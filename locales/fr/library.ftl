# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = Bibliothèque
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
    [one] Chercher dans { $count } titre
   *[other] Chercher dans { $count } titres
}
library-search-label = Chercher des titres
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = Tout
library-categories = Catégories
library-edit-categories = Modifier les catégories
library-select = Sélectionner
library-select-hint = Choisis plusieurs titres à modifier en une fois
library-favourites = Favoris
library-other-titles = Autres titres
library-favourite = Favori
library-favourite-hint = Marquer chaque titre sélectionné comme favori
library-unfavourite = Pas favori
library-unfavourite-hint = Retirer la marque de favori de chaque titre sélectionné
library-unread = Non lus
library-not-started = Pas commencés
library-downloaded = Téléchargés
# Name of the filter menu of publishing status.
library-status = Statut
# Name of the filter menu of sources.
library-source = Source
library-tags = Tags
library-sort-by = Trier par
library-sort-recent = Dernière lecture
library-sort-unread = Le plus de non lus
library-sort-added = Ajout
library-sort-title = Titre

## The covers

library-duplicates = { $count ->
    [one] Un titre est peut-être en double dans ta bibliothèque
   *[other] { $count } titres sont peut-être en double dans ta bibliothèque
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count } téléchargés
library-tags-hint = Touche une fois pour les titres avec un tag, encore une fois pour ceux sans.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = Titres sélectionnés
library-select-all = Sélectionner tous les titres affichés
library-all-shown = Tous affichés
library-mark-read-hint = Marquer tous les chapitres comme lus
library-mark-read = Lu
library-mark-unread-hint = Marquer tous les chapitres comme non lus
library-mark-unread = Non lu
library-download-hint = Télécharger les chapitres non lus
library-download = Télécharger
library-delete-downloads-hint = Supprimer les chapitres téléchargés
library-delete-downloads = Supprimer les téléchargements
library-refresh-hint = Demander les nouveaux chapitres aux sources
library-refresh = Actualiser
library-move-hint = Déplacer vers d’autres sources
library-move = Déplacer
library-compare-hint = Comparer de deux à six titres côte à côte
library-compare = Comparer
library-remove-hint = Retirer de la bibliothèque
library-remove = Retirer
library-done = Terminé
library-categories-hint = Pour chaque titre sélectionné. Une case à moitié cochée : seuls certains l’ont.
library-download-text = Les prochains chapitres non lus de chaque titre sélectionné.
library-next-5 = 5 suivants
library-next-10 = 10 suivants
library-all-unread = Tous les non lus

## An empty library, and searches that find nothing

library-empty = Ta bibliothèque est vide
library-empty-text = Trouve des titres dans tes sources et ajoute-les, ou restaure une bibliothèque que tu avais.
library-find = Trouver des titres dans Parcourir
library-restore = Tu avais déjà une bibliothèque ? Restaure une sauvegarde Suwayomi sur la page de Suwayomi, sous Paramètres, Sauvegarde.
library-none-filtered = Aucun titre ne correspond à ces filtres.
library-none = Aucun titre ne correspond. Essaie avec moins de mots ou une autre catégorie.

## Publishing status of a title, from its source

status-ongoing = En cours
status-completed = Terminé
status-hiatus = En pause
status-cancelled = Annulé
status-licensed = Licencié
status-unknown = Statut inconnu

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = Non lus
library-chapters-bookmarked = Marque-pages
library-chapters-downloaded = Téléchargés
library-chapters-device = Sur cet appareil
library-chapters-by-source = Ordre de la source
library-chapters-by-number = Numéro
library-chapters-by-date = Date de mise en ligne

## Texts the library's script fills in

js-library-selected = { $n } sélectionné(s)
js-library-undo = Annuler
js-library-undo-failed = L’annulation n’a pas marché.
js-library-failed = Ça n’a pas marché. Réessaie.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
    [one] { $count } titre n’a pas pu être modifié : { $reason }
   *[other] { $count } titres n’ont pas pu être modifiés : { $reason }
}
js-library-not-refreshed = { $count ->
    [one] { $count } titre n’a pas pu être actualisé : { $reason }
   *[other] { $count } titres n’ont pas pu être actualisés : { $reason }
}
js-library-not-removed = { $count ->
    [one] { $count } titre n’a pas pu être retiré : { $reason }
   *[other] { $count } titres n’ont pas pu être retirés : { $reason }
}
js-library-not-queued = { $count ->
    [one] { $count } titre n’a pas pu être mis en file d’attente : { $reason }
   *[other] { $count } titres n’ont pas pu être mis en file d’attente : { $reason }
}
js-library-mark-read-question = { $count ->
    [one] Marquer tous les chapitres de { $count } titre comme lus ?
   *[other] Marquer tous les chapitres de { $count } titres comme lus ?
}
js-library-mark-read = Marquer comme lu
js-library-mark-unread-question = { $count ->
    [one] Marquer tous les chapitres de { $count } titre comme non lus ?
   *[other] Marquer tous les chapitres de { $count } titres comme non lus ?
}
js-library-mark-unread = Marquer comme non lu
js-library-delete-question = { $count ->
    [one] Supprimer du serveur les chapitres téléchargés de { $count } titre ?
   *[other] Supprimer du serveur les chapitres téléchargés de { $count } titres ?
}
js-library-delete = Supprimer
js-library-compare-count = Choisis de deux à six titres à comparer.
js-library-refreshing = { $count ->
    [one] Actualisation d’un titre en arrière-plan. Le menu affiche l’avancement.
   *[other] Actualisation de { $count } titres en arrière-plan. Le menu affiche l’avancement.
}
js-library-removed = { $count ->
    [one] { $count } titre retiré de la bibliothèque.
   *[other] { $count } titres retirés de la bibliothèque.
}
# $name is the category.
js-library-added-to = { $count ->
    [one] { $count } titre ajouté à { $name }.
   *[other] { $count } titres ajoutés à { $name }.
}
js-library-removed-from = { $count ->
    [one] { $count } titre retiré de { $name }.
   *[other] { $count } titres retirés de { $name }.
}
js-library-downloading = { $count ->
    [one] Téléchargement pour { $count } titre. Voir Téléchargements.
   *[other] Téléchargement pour { $count } titres. Voir Téléchargements.
}
library-continue-reading = Reprendre la lecture
library-resume-unread = { $count ->
    [one] Un chapitre non lu
   *[other] { $count } chapitres non lus
}

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = Terminés
finished-title = Titres terminés
finished-count = { $count ->
    [one] { $count } titre terminé peut aller dans { $shelf }
   *[other] { $count } titres terminés peuvent aller dans { $shelf }
}
finished-explain = Vous les avez lus en entier et ils sont complets. Ils quittent leurs catégories actuelles.
finished-why = Vous avez tout lu, et le titre est complet.
# A hint on the button that moves one title.
finished-leaves = Il quitte ses catégories actuelles
finished-move = Déplacer vers { $shelf }
finished-moved = Déplacé vers { $shelf }.
finished-stay = Le laisser ici
finished-stay-all = Les laisser où ils sont
