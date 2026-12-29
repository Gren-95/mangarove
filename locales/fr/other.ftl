# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [one] Le chapitre { $first } manque
   *[other] Les chapitres { $first } à { $last } manquent
}

## Saved searches, under Browse

other-search-needs-name = Une recherche enregistrée a besoin d’un nom
other-searches-at-most = Au plus { $most } recherches peuvent être enregistrées

## Favourites

favourites-title = Favoris
favourites-shown-as = Afficher les favoris
favourites-by-category = Par catégorie
favourites-together = Tous ensemble
favourites-none = Pas encore de favoris. Marque un titre avec l’étoile sur sa page, ou choisis-en plusieurs dans la bibliothèque avec Sélectionner.
favourites-suwayomi-note = Les favoris sont conservés par Mangarove. Suwayomi et ses autres apps ne les affichent pas.

## The setup walkthrough, on a first start

setup-title = Configuration de Mangarove
setup-step = Étape { $step } sur { $steps }
setup-welcome = Bienvenue dans Mangarove
setup-welcome-text = Quelques choix avant de commencer. Chacun a déjà une option choisie, et tous peuvent être modifiés plus tard dans Paramètres.
setup-device-note = La langue et le thème sont conservés sur cet appareil, pour que chaque téléphone ou ordinateur ait les siens.
setup-favourites = Favoris
setup-favourites-text = Marque d’une étoile les titres que tu préfères. Ils ont leur propre rangée dans chaque catégorie, un filtre, et une page qui les rassemble depuis toutes les catégories, nouveaux chapitres en premier. Un titre reste dans ses catégories.
setup-other-sites = Infos d’autres sites
setup-other-sites-text = La page d’un titre peut afficher les fils de forum, d’autres noms et des détails depuis AniList, ainsi que le dernier chapitre et les groupes depuis MangaUpdates. Pour les trouver, Mangarove envoie les noms de tes titres à ces sites.
setup-ready = Prêt
setup-ready-text = C’est tout. Ajoute des sources sous Parcourir pour trouver des titres, et regarde dans Paramètres pour les téléchargements à l’avance, les messages sur les nouveaux chapitres et plus encore.
setup-back = Retour
setup-next = Suivant
setup-finish = Commencer à lire

## Background work: a line in the menu, and pages that wait for it

work-dismiss = Masquer ce message
work-refreshing-one = Actualisation de { $title }
work-refreshing = Actualisation des titres : { $done } sur { $total }
work-refreshed = { $count ->
    [one] Un titre actualisé
   *[other] { $count } titres actualisés
}
work-refresh-failed = { $count ->
    [one] Un sur { $total } non actualisé : { $reason }
   *[other] { $count } sur { $total } non actualisés : { $reason }
}
work-refresh-failed-one = Non actualisé : { $reason }
work-refresh-failed-named = Non actualisé : { $title }. { $reason }
work-moving = Déplacement de { $title }
work-moving-a-title = Déplacement d’un titre
work-moved = Déplacé vers la nouvelle source
work-move-failed = Non déplacé : { $reason }
work-looking = Demande de nouvelles sources aux dépôts
work-looked = La liste des sources est à jour
work-look-failed = Les dépôts n’ont pas répondu : { $reason }
work-downloading = Téléchargement des chapitres : { $done } sur { $total }
work-downloaded = Téléchargements terminés
work-wait-details = Récupération des détails et des chapitres depuis { $source }
work-wait-chapters = Récupération des chapitres depuis { $source }
work-wait-note = Cela continue si tu quittes la page, et le menu affiche l’avancement.
