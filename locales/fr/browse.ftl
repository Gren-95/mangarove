# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = Parcourir
# The label of the search buttons, for screen readers.
browse-search = Chercher
browse-back = Retour
# The button that opens the page of installed sources.
browse-manage = Gérer les sources
browse-manage-hint = Ajouter des sources, les activer et désactiver, modifier leurs paramètres, ou les supprimer
browse-search-all = Chercher dans toutes les sources
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = Titres récents
browse-latest-hint = Ce que vos sources ont ajouté ou mis à jour en dernier
browse-latest-none = Aucune de vos sources ne liste ses titres récents, ou aucune ne répond pour l’instant.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = Masquer pour adultes
browse-hide-mature-hint = Laisser de côté les sources réservées aux adultes
browse-hide-source = Laisser { $source } hors des titres récents
browse-saved = Recherches enregistrées
browse-no-sources = Aucune source pour l’instant
browse-no-sources-text = Les sources sont les sites d’où viennent les titres. Chacune est fournie dans une extension, et les extensions viennent d’un dépôt.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
    [one] { $count } source ne répond pas
   *[other] { $count } sources ne répondent pas
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = On demande de temps en temps à chacune si elle répond encore.
browse-only-answering = Seulement celles qui répondent
browse-checking = Vérification…
browse-check-now = Vérifier maintenant
# While a search through every source runs; the page counts up as they answer.
browse-searching = Recherche dans { $count } sources

## Source updates, at the top of Browse

browse-up-to-date = Les sources sont à jour.
browse-updates = { $count ->
    [one] { $count } mise à jour de source
   *[other] { $count } mises à jour de sources
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = Recherche effectuée le { $when }.
browse-not-looked = Aucune recherche de mises à jour depuis le démarrage de Mangarove.
browse-look-hint = Demander les nouvelles versions aux dépôts d’extensions
browse-look-now = Chercher maintenant
browse-update-all = Tout mettre à jour
# The state of one source update.
browse-update-waiting = En attente
browse-update-running = Mise à jour…
browse-update-failed = Échec
browse-try-again = Réessayer
browse-update-available = Mise à jour disponible
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi est resté occupé avec cette source ; réessaie plus tard
browse-obsolete = { $count ->
    [one] { $count } extension ne reçoit plus de mises à jour
   *[other] { $count } extensions ne reçoivent plus de mises à jour
}
browse-obsolete-text = Quand leurs sites changent, elles cessent de fonctionner pour de bon. Déplace leurs titres vers une autre source.
browse-move-all = Tout déplacer
browse-move = Déplacer
browse-obsolete-unused = Aucun titre de ta bibliothèque ne l’utilise.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = Correspondances
browse-exact = Correspondances exactes
browse-all-results = Tous les résultats
browse-in-library = Dans ta bibliothèque
browse-show = Afficher
browse-show-all = Tous
browse-show-owned = Dans la bibliothèque
browse-show-not-owned = Hors bibliothèque
browse-elsewhere = Dans ta bibliothèque depuis une autre source
browse-hide = Masquer en parcourant
browse-hide-title = Masquer { $title } en parcourant
browse-hide-dupes = Masquer les doublons
browse-hide-dupes-hint = Écarter les titres que tu as déjà d’une autre source
browse-show-hidden = Afficher les masqués
# Under a title found under another of its names.
browse-other-name = Un autre nom, selon AniList
browse-saved-remove = Supprimer la recherche enregistrée { $name }
browse-remove = Supprimer

## One source

browse-check = Vérifier
browse-check-hint = Demander maintenant à cette source si elle répond
browse-move-source = Déplacer tous les titres
browse-move-source-hint = Déplacer chaque titre de ta bibliothèque de cette source vers d’autres
# For screen readers: the tabs Popular and Latest.
browse-lists = Listes
browse-popular = Populaires
browse-latest = Récents
browse-search-source = Chercher dans { $source }
browse-filters = Filtres
browse-filters-count = Filtres ({ $count })
browse-save-search = Enregistrer la recherche
browse-save-search-hint = Garder cette recherche et ses filtres sous un nom, pour tous les appareils
# $filters are the names of the filters, as the source calls them.
browse-lost = Cette source n’a plus certains filtres de la recherche enregistrée, ils ont donc été ignorés : { $filters }.
browse-asking = Demande des titres à { $source }
browse-no-exact-page = Aucune correspondance exacte sur cette page. { $count } résultats approchants sont dans Tous les résultats.
browse-nothing = Rien trouvé. Essaie avec moins de mots.
browse-nothing-here = Cette source n’a rien à afficher ici.
# For screen readers: the links to other pages of results.
browse-pages = Pages
browse-previous = Précédente
browse-more = Plus de titres
browse-next = Suivante
browse-loading = Chargement
browse-clear = Effacer
browse-show-results = Afficher les résultats

## Sources: installed extensions, adding them, and repositories

sources-title = Sources
sources-tab-installed = Installées
sources-add = Ajouter des sources
sources-repos = Dépôts
sources-browse = Parcourir
sources-settings = Paramètres
sources-remove = Supprimer
sources-cancel = Annuler
sources-no-extensions = Aucune extension n’est encore installée. Les sources sont fournies dans des extensions.
sources-installed-text = Chaque extension contient une source ou plus. Une source désactivée reste installée, mais quitte Parcourir.
sources-titles = { $count ->
    [0] Aucun titre dans ta bibliothèque
    [one] { $count } titre dans ta bibliothèque
   *[other] { $count } titres dans ta bibliothèque
}
# $repo is the name or address of a repository.
sources-from = Depuis { $repo }
sources-obsolete = Ne reçoit plus de mises à jour
# Opens the list of sources of one extension.
sources-own = { $count ->
    [one] Sa source
   *[other] { $count } sources
}
sources-switch-on = Activer { $source }
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] Aucun titre
    [one] { $count } titre
   *[other] { $count } titres
}
sources-remove-warning = { $titles } de ta bibliothèque utilisent { $extension }. Sans elle, ils ne reçoivent plus de nouveaux chapitres, et les chapitres non téléchargés ne s’ouvrent pas. Déplace-les d’abord vers une autre source.
sources-move-first = Les déplacer d’abord
sources-remove-anyway = Supprimer quand même
sources-in-use = { $count ->
    [one] { $count } titre de ta bibliothèque l’utilise. Déplace-le d’abord, ou supprime-la quand même.
   *[other] { $count } titres de ta bibliothèque l’utilisent. Déplace-les d’abord, ou supprime-la quand même.
}
sources-remove-failed = Elle n’a pas été supprimée. Suwayomi a répondu : { $cause }
sources-failed = Ça n’a pas marché. Suwayomi a répondu : { $cause }

## Adding sources

sources-need-repo = Il faut d’abord un dépôt
sources-need-repo-text = Les sources sont fournies dans des extensions, et les extensions viennent de dépôts : des listes tenues par d’autres personnes. Ajoutes-en un, et ce qu’il propose s’affichera ici.
sources-add-repo = Ajouter un dépôt
sources-search = Chercher des extensions
sources-language = Langue
sources-languages-in-use = Langues que tu utilises
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = Langues que tu utilises ({ $languages })
sources-all-languages = Toutes les langues
sources-found = { $count ->
    [one] { $count } extension
   *[other] { $count } extensions
}
sources-found-left-out = { $count ->
    [one] { $count } extension
   *[other] { $count } extensions
}. { $left } avec un avertissement de contenu ignorées.
sources-hide-warned = Masquer les avertissements de contenu
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = Les dépôts n’ont pas répondu à l’instant, cette liste est donc peut-être ancienne. { $cause }
sources-look-timeout = pas de réponse en 30 secondes
sources-nothing-offered = Les dépôts ne proposent encore rien. Regarde à nouveau plus tard, ou vérifie leurs adresses sous Dépôts.
sources-nothing-fits = Rien ne correspond. Essaie avec moins de mots, ou Toutes les langues.
sources-page = Page { $page } sur { $pages }
sources-warning = Avertissement de contenu
sources-warning-adults = Ses titres sont réservés aux adultes
sources-warning-some-adults = Certains de ses titres sont réservés aux adultes
# That an extension is installed.
sources-installed = Installée
sources-install = Installer
sources-install-failed = Elle ne s’est pas installée. Suwayomi a répondu : { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi ne l’a pas installée. Son dépôt ne l’a peut-être plus : cherche de nouvelles versions et réessaie.
sources-install-unread = Elle a été installée, mais ses sources n’ont pas pu être lues : { $cause }
sources-languages-question = Installée. Elle a des sources en { $count } langues. Lesquelles veux-tu ?
sources-languages-others = Les autres restent installées mais désactivées. Tu peux changer cela plus tard sous Installées.
sources-switch-on-chosen = Activer
sources-browse-popular = Parcourir les populaires
sources-open = Ouvrir
sources-choose-language = Choisis au moins une langue.

## The settings of one source

sources-settings-text = Paramètres de cette source, conservés dans Suwayomi. Chaque modification est enregistrée aussitôt.
sources-no-settings = Cette source n’a pas de paramètres.
sources-not-saved = Non enregistré. Suwayomi a répondu : { $cause }

## Repositories

sources-repo-warning = Les sources sont fournies dans des extensions, et les extensions viennent de dépôts. Une extension est du code écrit par d’autres personnes, et elle s’exécute sur le serveur, là où se trouve Suwayomi. N’ajoute qu’un dépôt en qui tu as confiance.
sources-repo-no-suggestions = Mangarove n’en suggère aucun. L’adresse d’un dépôt se termine généralement par index.min.json.
sources-repo-before = Avant d’en ajouter un
sources-repo-used = { $count ->
    [0] Aucune de tes extensions n’en vient
    [one] { $count } de tes extensions en vient
   *[other] { $count } de tes extensions en viennent
}
sources-repo-remove-hint = Supprimer ce dépôt
sources-repo-what = Qu’est-ce qu’un dépôt ?
sources-repo-add-label = Ajouter un dépôt par son adresse
sources-repo-add = Ajouter
sources-repo-understood = Je comprends que les extensions sont du code d’autres personnes, qui s’exécute sur le serveur.
sources-repo-not-address = Ce n’est pas une adresse web. Une adresse de dépôt commence par https://
sources-repo-added-already = Ce dépôt est déjà ajouté.
sources-repo-unreadable = Suwayomi n’a pas pu lire de dépôt à cette adresse. Il a répondu : { $cause }

## Names of the languages of extensions

sources-lang-many = Plusieurs langues
sources-lang-en = Anglais
sources-lang-es = Espagnol
sources-lang-es-419 = Espagnol (Amérique latine)
sources-lang-fr = Français
sources-lang-de = Allemand
sources-lang-it = Italien
sources-lang-pt = Portugais
sources-lang-pt-br = Portugais (Brésil)
sources-lang-ru = Russe
sources-lang-uk = Ukrainien
sources-lang-pl = Polonais
sources-lang-tr = Turc
sources-lang-ar = Arabe
sources-lang-ja = Japonais
sources-lang-ko = Coréen
sources-lang-zh = Chinois
sources-lang-zh-hans = Chinois (simplifié)
sources-lang-zh-hant = Chinois (traditionnel)
sources-lang-id = Indonésien
sources-lang-vi = Vietnamien
sources-lang-th = Thaï

## Moving one title to another source

moving-title = Déplacer vers une autre source
# $title is the title being moved.
moving-heading = Déplacer { $title }
moving-text = Choisis le même titre dans une autre source. Les chapitres lus, les marque-pages et les catégories suivent.
moving-look-for = Titre à chercher
# $names are other names of the title, from AniList.
moving-other-names = Là où ce nom ne trouve rien, cherche aussi { $names }.
moving-to-itself = Un titre ne peut pas être déplacé vers lui-même
moving-no-chapters-short = La nouvelle source n’a aucun chapitre
moving-confirm = Déplacer ce titre ?
# Above the old and the new title.
moving-from = De
moving-to = Vers
moving-not-installed = Source non installée
moving-chapters = { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
}
moving-plan-read = Chapitres à marquer comme lus : { $count }. Lus dans l’ancienne source : { $read }.
moving-plan-started = Chapitres commencés qui gardent leur page : { $count }.
moving-plan-bookmarks = Marque-pages qui suivent : { $count }.
moving-plan-leaves = L’ancien titre quitte ta bibliothèque. Les chapitres déjà téléchargés depuis lui restent sur le serveur.
moving-no-chapters = La nouvelle source n’a aucun chapitre pour ce titre, il ne peut donc pas y être déplacé.
moving-use-in-list = Utiliser celui-ci dans la liste de déplacement
moving-move = Déplacer le titre

## Moving many titles at once

moving-many-title = Déplacer des titres
moving-many-heading = { $count ->
    [one] Déplacer { $count } titre vers d’autres sources
   *[other] Déplacer { $count } titres vers d’autres sources
}
moving-many-none = Aucun titre à déplacer.
# $titles are the first five titles.
moving-titles-and-more = { $titles } et { $count } de plus
moving-sources-order = Chercher dans ces sources, dans cet ordre
moving-sources-order-text = Chaque titre est cherché dans la première source ; s’il n’y est pas, dans la suivante. Rien n’est déplacé avant que tu l’acceptes.
moving-source-up = Monter { $source }
moving-source-down = Descendre { $source }
moving-look = Les chercher
moving-list-title = Déplacement de titres
moving-list-empty = Rien n’est en cours de déplacement. Choisis des titres dans la bibliothèque et sélectionne Déplacer.
moving-list-count = { $count ->
    [one] { $count } titre.
   *[other] { $count } titres.
}
moving-list-looking = Encore { $count } en recherche.
moving-list-summary = { $moved } déplacés, { $check } à vérifier, { $missing } introuvables, { $failed } en échec, { $skipped } ignorés.
moving-accept-sure = Accepter { $count } correspondances exactes qui gardent tous les chapitres
moving-clear = Vider la liste
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, { $chapters } chapitres, { $read } lus
moving-looking = Recherche…
moving-did-not-move = Non déplacé : { $why }
moving-skipped = Ignoré
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, { $chapters } chapitres
moving-candidate-author = { $source }, { $chapters } chapitres, { $author }
moving-similar = Un nom similaire
moving-missing = { $count ->
    [one] { $count } chapitre manquant
   *[other] { $count } chapitres manquants
}
moving-other-matches = { $count ->
    [one] { $count } autre correspondance
   *[other] { $count } autres correspondances
}
moving-moving = Déplacement…
moving-moved = Déplacé
moving-no-match = Aucune correspondance
moving-accept = Accepter
moving-choose-another = En choisir un autre
moving-by-hand = Chercher à la main
moving-skip = Ignorer
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = Introuvable. { $errors }
moving-not-in-sources = Aucun titre de ce nom dans les sources choisies
moving-gone = Le titre a disparu de Suwayomi
moving-source-no-answer = { $source } : pas de réponse

## Texts for scripts

js-browse-failed = Ça n’a pas marché. Réessaie.
js-browse-loading = Chargement d’autres titres
js-browse-the-end = Plus aucun titre
js-browse-hidden = Masqué en parcourant. Il reste proposé quand tu déplaces un titre.
js-browse-source-hidden = Laissée hors des titres récents. Afficher les masqués la fait revenir.
js-browse-searched = { $done } sources sur { $total } interrogées
js-browse-found-in = Trouvé dans { $count } sources sur { $total }
js-browse-no-exact = Aucune correspondance exacte
js-browse-nothing = Rien trouvé. Essaie avec moins de mots.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
    [one] { $count } résultat approchant est dans Tous les résultats
   *[other] { $count } résultats approchants sont dans Tous les résultats
}
js-browse-no-answer = { $count ->
    [one] { $count } n’a pas répondu
   *[other] { $count } n’ont pas répondu
}
js-browse-no-filters = Cette source n’a pas de filtres.
js-browse-filters-failed = Les filtres ne se sont pas chargés. Ferme ceci et réessaie.
js-browse-checking = Vérification…
js-browse-save-as = Enregistrer cette recherche sous :
js-browse-save = Enregistrer
js-browse-updating = Mise à jour…
js-browse-installing = Installation…
js-browse-installed = Installée
js-browse-try-again = Réessayer
js-browse-choose-language = Choisis au moins une langue.
js-browse-remove-extension = Supprimer { $name } ?
js-browse-remove = Supprimer
js-browse-saving = Enregistrement…
js-browse-saved = Enregistré
js-browse-adding = Ajout…
js-browse-add = Ajouter
js-browse-remove-repo = Supprimer ce dépôt ?
js-browse-remove-repo-used = { $count ->
    [one] Supprimer ce dépôt ? L’extension qui en vient reste, mais ne reçoit plus de mises à jour.
   *[other] Supprimer ce dépôt ? Les { $count } extensions qui en viennent restent, mais ne reçoivent plus de mises à jour.
}
js-browse-choose-source = Choisis au moins une source.
