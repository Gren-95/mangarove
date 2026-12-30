# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = Retour
# The cover; it opens a larger view.
title-larger-cover = Agrandir la couverture
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = Commencer { $chapter }
title-continue = Reprendre { $chapter }
# Every chapter is read: from the last one again.
title-reread = Relire { $chapter }
title-in-library = Dans la bibliothèque
title-remove = Retirer
title-remove-question = Retirer ce titre de ta bibliothèque ?
title-add = Ajouter à la bibliothèque
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = Ce titre semble déjà être dans ta bibliothèque :
# After a title in that list: the source it is read from.
title-already-from = depuis { $source }
title-source-not-installed = source non installée
title-compare = Comparer
title-refresh = Actualiser
title-refresh-hint = Demander les nouveaux chapitres à la source
title-share = Partager
title-share-hint = Partager ou copier le lien
title-source-gone = La source de ce titre n’est plus installée, il ne reçoit donc plus de nouveaux chapitres. Utilise Déplacer pour en choisir une autre.

## Tabs: About, Comments, Other

title-tabs = Plus sur ce titre
title-tab-about = À propos
title-tab-comments = Commentaires
title-tab-other = Autre
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status } sur { $source }
title-no-tags = Pas encore de tags.
title-tag-in-library = Titres de ta bibliothèque avec le tag { $tag }
# A small search button after a tag.
title-tag-in-source = { $tag } dans cette source
title-tag-in-source-hint = Le chercher dans cette source
# Unfolds the tags; $count is how many there are.
title-show-all = Afficher les { $count }
title-show-fewer = Afficher moins
# Unfold and fold a long text.
title-more = Plus
title-less = Moins
title-no-description = La source ne donne aucune description.
title-loading = Chargement…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = Les notes, critiques et fils de forum peuvent venir d’AniList. Active cela dans { $link }.
title-comments-off-link = Paramètres, sous Automatisation
title-move = Déplacer vers une autre source
title-open-at-source = Ouvrir sur le site de la source
title-new-cover = Nouvelle couverture
title-new-cover-hint = Récupérer la couverture actuelle de la source
title-categories = Catégories
title-note = Note
title-note-hint = Une note personnelle sur ce titre
title-edit-note = Modifier
title-add-note = Ajouter une note
title-note-example = Par exemple : arrêté au tournoi
title-note-kept = Conservée dans Suwayomi, donc visible sur tous les appareils. La recherche de la bibliothèque cherche aussi dans les notes.
title-cancel = Annuler
title-save = Enregistrer
title-done = Terminé
# The larger cover.
title-cover-of = Couverture de { $title }
# The name of the file when the cover is saved.
title-cover-file = { $title } couverture

## Where the text comes from, such as "From AniList"

title-from = Depuis { $source }

## AniList: names and facts in the About tab

title-also-called = Aussi appelé
title-all-names = Tous les noms
title-fewer-names = Moins de noms
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $kind } de { $year }, { $status }
    [ky] { $kind } de { $year }
    [ks] { $kind }, { $status }
    [ys] De { $year }, { $status }
    [y] De { $year }
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = Scénario et dessin : { $names }
title-facts-story-and-art = Scénario : { $story }, dessin : { $art }
title-facts-story = Scénario : { $names }
title-facts-art = Dessin : { $names }
title-more-from-anilist = Plus depuis AniList
title-description = Description
title-tags = Tags
title-related = Titres liés
title-similar = Titres similaires
title-search-sources = Chercher dans tes sources
title-name-opens-search = Un nom ouvre une recherche dans tes sources.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = Notes, critiques et fils de forum sur ce titre. La recherche envoie son nom à AniList.
title-find-on-anilist = Chercher sur AniList
title-mu-ask = Le dernier chapitre paru où que ce soit, et quels groupes traduisent ce titre. La recherche envoie son nom à MangaUpdates.
title-find-on-mu = Chercher sur MangaUpdates
# $name is the name that was looked for.
title-anilist-none = AniList ne connaît aucun titre nommé { $name }.
title-mu-none = MangaUpdates ne connaît aucun titre nommé { $name }.
title-which = Lequel est-ce ?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
}
# After a title found: other names it has.
title-candidate-also = aussi { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $kind } de { $year }
title-this-one = Celui-ci
title-another-name = Un autre nom à chercher
title-another-name-mu = Un autre nom à chercher sur MangaUpdates
title-look-for-name = Chercher ce nom
title-not-on-anilist = Il n’est pas sur AniList
title-not-on-mu = Il n’est pas sur MangaUpdates
title-open-on-anilist = Ouvrir sur AniList
title-open-on-mu = Ouvrir sur MangaUpdates
title-not-this = Ce n’est pas ce titre ?
title-marked-not-on-anilist = Marqué comme absent d’AniList.
title-marked-not-on-mu = Marqué comme absent de MangaUpdates.
title-look-again = Chercher à nouveau
title-anilist-down = AniList n’a pas répondu. Le reste de Mangarove fonctionne normalement ; réessaie plus tard.
title-mu-down = MangaUpdates n’a pas répondu. Le reste de Mangarove fonctionne normalement ; réessaie plus tard.
title-try-again = Réessayer

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = { $score } de note moyenne
title-readers = { $count ->
    [one] { $count } lecteur
   *[other] { $count } lecteurs
}
title-reviews = Critiques
title-review = { $score }/100 par { $user }
title-review-helpful = { $score }/100 par { $user }, { $helpful } sur { $rated } l’ont trouvée utile
title-forum = Forum
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
    [one] { $replies } réponse, la dernière { $when }
   *[other] { $replies } réponses, la dernière { $when }
}
title-ago-today = aujourd’hui
title-ago-yesterday = hier
title-ago-days = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}
title-ago-months = { $count ->
    [one] il y a { $count } mois
   *[other] il y a { $count } mois
}
title-no-discussion = Pas encore de critiques ni de fils.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = Dernier chapitre paru : { $number }.
title-mu-newest-complete = Dernier chapitre paru : { $number }, terminé.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, elle en est au { $newest }.
title-mu-behind-by = { $count ->
    [one] Ta source a { $count } chapitre de retard
   *[other] Ta source a { $count } chapitres de retard
}
title-mu-has-it = Ta source l’a.
title-mu-no-number = MangaUpdates ne connaît pas encore de numéro de chapitre.
# $groups is the list of groups.
title-mu-translated-by = Traduit par { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (plus maintenant)
title-mu-releases = Dernières sorties
title-mu-release = Chapitre { $chapter }
title-mu-release-by = Chapitre { $chapter } par { $groups }

## A chapter with no web page

title-not-on-web = Pas sur le web
title-no-web-page = Pas de page web pour ce chapitre
title-no-web-address = Sa source ne donne pas d’adresse web.
title-back-to-chapter = Retour au chapitre

## The chapter list

title-chapter-count = { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count ->
    [one] { $count } affiché
   *[other] { $count } affichés
}
title-newest-first = Plus récents d’abord
title-oldest-first = Plus anciens d’abord
title-groups = Groupes
title-groups-hint = Choisir et ordonner les groupes qui traduisent ce titre
title-next-5 = 5 suivants
title-next-5-hint = Télécharger les 5 prochains chapitres non lus
title-all-unread = Tous les non lus
title-all-unread-hint = Télécharger tous les chapitres non lus
title-no-chapters = La source n’a renvoyé aucun chapitre. Utilise Actualiser pour redemander.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
    [one] { $count } chapitre de groupes masqués non listé.
   *[other] { $count } chapitres de groupes masqués non listés.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
    [one] { $count } copie d’un autre groupe non listée.
   *[other] { $count } copies d’autres groupes non listées.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
    [one] { $count } note entre les chapitres ignorée.
   *[other] { $count } notes entre les chapitres ignorées.
}
title-show-notes = Les afficher
title-keep-notes = Toujours les lister ici
title-notes-kept = Les notes entre les chapitres sont toujours listées pour ce titre.
title-leave-notes-out = Les ignorer selon le réglage
title-all-read = Tu as lu tous les chapitres.
title-none-match = Aucun chapitre ne correspond à ces filtres.
# Where a chapter is missing.
title-look-elsewhere = Chercher dans d’autres sources

## Order and filters of the chapter list

title-order = Ordre
title-order-by = Trier par
title-by-source = Ordre de la source
title-by-number = Numéro
title-by-date = Date de mise en ligne
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = Non lus
title-filter-bookmarked = Marque-pages
title-filter-downloaded = Téléchargés
title-filter-device = Sur cet appareil
title-select = Sélectionner
title-select-hint = Choisis plusieurs chapitres à modifier en une fois
title-where-stopped = Où je me suis arrêté
title-where-stopped-hint = Défiler jusqu’au prochain chapitre à lire
# Short for chapter, in the field for a chapter number.
title-chapter-short = Ch.
title-go-to-number = Aller au numéro de chapitre
title-go-to = Aller au chapitre

## A chapter in the list

title-stopped-at-page = Arrêté à la page { $page }
title-bookmarked = Marque-page
title-on-device = Sur cet appareil
title-on-server = Sur le serveur
# A button that marks the chapter read or unread.
title-read-chapter = Lu : { $chapter }
title-read-or-unread = Lu ou non lu
title-more-for = Plus pour { $chapter }

## Choosing several chapters

title-selected = Chapitres sélectionnés
title-all-shown = Tous affichés
title-all-shown-hint = Sélectionner tous les chapitres affichés
title-read = Lu
title-mark-read = Marquer comme lu
title-unread = Non lu
title-mark-unread = Marquer comme non lu
title-bookmark = Marque-page
title-unbookmark = Retirer le marque-page
title-remove-bookmarks = Retirer les marque-pages
title-download = Télécharger
title-download-to-server = Télécharger sur le serveur
title-keep-here = Garder ici
title-keep-on-device = Garder sur cet appareil
title-delete = Supprimer
title-delete-from-server = Supprimer du serveur

## The groups of a title

title-groups-about = Quand un chapitre vient de plusieurs groupes, la lecture continue avec le dernier groupe lu. S’il n’en a pas de version, le premier groupe de cette liste est choisi. Les groupes masqués sont exclus de la liste, de la lecture et des comptes.
# Chapters with no group named by the source.
title-no-group = Aucun groupe indiqué
title-group-up = Monter { $group }
title-group-down = Descendre { $group }
title-reset = Réinitialiser

## The menu of a chapter

title-chapter = Chapitre
title-remove-bookmark = Retirer le marque-page
title-keep-next-5 = Garder celui-ci et les 4 suivants sur cet appareil
title-drop-from-device = Retirer de cet appareil
title-read-before = Marquer tous les chapitres précédents comme lus

## In scripts

js-title-show-notes = Les afficher
js-title-hide-notes = Les masquer
js-title-failed = Ça n’a pas marché. Réessaie.
js-title-added = Ajouté à la bibliothèque.
js-title-removed = Retiré de la bibliothèque.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name } : marqué comme lu
js-title-done-unread = { $name } : marqué comme non lu
js-title-done-bookmark = { $name } : ajouté aux marque-pages
js-title-done-unbookmark = { $name } : marque-page retiré
js-title-done-delete = { $name } : supprimé du serveur
js-title-done-download = { $name } : ajouté à la file de téléchargement
js-title-marked-read = { $n ->
    [one] { $n } chapitre marqué comme lu
   *[other] { $n } chapitres marqués comme lus
}
js-title-no-such-chapter = Ce chapitre n’existe pas ici.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
    [one] { $n } chapitre
   *[other] { $n } chapitres
}
js-title-delete-question = { $n ->
    [one] Supprimer { $n } chapitre du serveur ?
   *[other] Supprimer { $n } chapitres du serveur ?
}
js-title-delete = Supprimer
js-title-download-question = { $n ->
    [one] Télécharger { $n } chapitre sur le serveur ?
   *[other] Télécharger { $n } chapitres sur le serveur ?
}
js-title-download = Télécharger
js-title-edit-note = Modifier
js-title-add-note = Ajouter une note
js-title-note-saved = Note enregistrée
js-title-note-removed = Note supprimée
js-title-link-copied = Lien copié
js-title-copy-link = Copie le lien :
js-title-done = Terminé
js-title-new-cover = La couverture a été mise à jour
js-title-discussion-failed = La discussion ne s’est pas chargée.
js-title-mu-failed = Les infos de MangaUpdates ne se sont pas chargées.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = Les marquer comme lus
js-title-unlink-question = Dissocier ce titre de { $name } ? La progression n’y sera plus envoyée.
js-title-unlink = Dissocier
js-title-remove-there-question = Le retirer aussi de ta liste sur { $name } ?
js-title-remove-there = Le retirer là-bas aussi
js-title-keep-there = Le garder là-bas

## Favourites

title-favourite = Favori
title-favourite-hint = Ajouter ce titre aux favoris ou l’en retirer. Il reste dans ses catégories.
