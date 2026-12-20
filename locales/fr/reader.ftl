# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = Retour
reader-chapters = Chapitres
reader-auto = Défilement auto
# Tooltip; (s) is the key for it.
reader-auto-key = Défilement auto (s)
reader-bookmark = Ajouter ce chapitre aux marque-pages
# Tooltip of the bookmark button.
reader-bookmark-short = Marque-page
reader-keep = Garder sur cet appareil
reader-full = Plein écran
# Tooltip; (f) is the key for it.
reader-full-key = Plein écran (f)
reader-settings = Paramètres
reader-previous = Chapitre précédent
reader-next = Chapitre suivant
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = Chapitres et pages
# Tooltip of the page count; (c) is the key for it.
reader-count-key = Chapitres (c)

## At the end of the last chapter

reader-end-finished = Tu as terminé ce titre.
reader-end-latest = C’était le dernier chapitre paru.

## Pages and chapters that did not load

reader-failed-page = Page non chargée
reader-try-again = Réessayer
reader-try-all-again = Tout réessayer
reader-stuck = Le chapitre suivant ne s’est pas chargé.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = Défilement auto
reader-auto-stop = Arrêter le défilement
# Tooltips; the key is in brackets.
reader-auto-stop-key = Arrêter (s)
reader-slower = Plus lent
reader-slower-key = Plus lent (-)
reader-faster = Plus rapide
reader-faster-key = Plus rapide (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = Lire ici
reader-hint-bars = Touche la page pour afficher ou masquer les barres.
reader-hint-count = Touche le compteur de pages pour voir les chapitres.
reader-hint-gear = La roue dentée contient les paramètres et permet de garder des chapitres sur cet appareil.
reader-hints-done = Compris

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = Aller à une page, l’enregistrer ou la partager (g)
reader-page = Page
reader-close = Fermer
reader-go-to-page = Aller à la page
reader-go = OK
reader-save-page = Enregistrer cette page
reader-share-page = Partager cette page
reader-page-error = La page n’a pas pu être récupérée. Réessaie.

## Keyboard shortcuts, the list opened with ?

reader-keys = Raccourcis clavier
reader-key-next = Chapitre suivant
reader-key-previous = Chapitre précédent
reader-key-turn = En mode pages : tourner la page
reader-key-down = Défiler vers le bas
reader-key-zoom = Zoom avant, arrière, réinitialiser
reader-key-auto = Défilement auto, ou arrêt
reader-key-speed = Pendant le défilement auto : plus rapide, plus lent
reader-key-chapters = Chapitres
reader-key-page = Aller à une page
reader-key-full = Plein écran
reader-key-bookmark = Ajouter le chapitre aux marque-pages
reader-key-back = Retour au titre
reader-key-list = Cette liste
reader-zoom-note = Zoome aussi avec deux doigts, un double appui, ou Ctrl et la molette de la souris.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = Aucun groupe indiqué
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = Aussi chez
# Description of a page picture for screen readers.
reader-page-alt = Page { $page } sur { $total }
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = Le chapitre { $first } manque dans cette source.
reader-gap-many = Les chapitres { $first } à { $last } manquent dans cette source.
reader-other-sources = Chercher dans d’autres sources

## A chapter that did not open

reader-source-said = La source a répondu : { $cause }
reader-update-offer = Une mise à jour de cette source est disponible. Elle corrige souvent ce problème.
reader-update = Mettre à jour
reader-refresh = Actualiser la liste des chapitres
reader-open-title = Ouvrir le titre
reader-move = Déplacer vers une autre source
# Back to the title's page.
reader-title = Titre
reader-library = Aller à la bibliothèque
reader-skip = Passer au chapitre suivant
reader-refresh-on-title = Actualiser la liste des chapitres sur la page du titre

## Texts the reader's script fills in

js-reader-page-retrying = La page { $n } ne s’est pas chargée. Nouvel essai…
js-reader-page-failed = La page { $n } ne s’est pas chargée
js-reader-page-loading = Chargement de la page { $n }…
js-reader-not-on-device = Le chapitre suivant n’est pas sur cet appareil.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown } : page { $page } sur { $total }, chapitres
js-reader-count-pair = { $shown } : pages { $first } et { $second } sur { $total }, chapitres
js-reader-bookmarked = Ajouté aux marque-pages
js-reader-bookmark-removed = Marque-page retiré
js-reader-failed = Ça n’a pas marché. Réessaie.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/min
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, page { $page } sur { $total }
js-reader-go-to-page = Aller à la page (1 à { $total })
