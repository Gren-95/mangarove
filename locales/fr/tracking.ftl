# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = Connexion
tracking-signing-in = Connexion…
tracking-trackers = Services de suivi
tracking-settings-intro = Tient tes listes de lecture sur ces sites à jour pendant que tu lis. Associe-leur un titre sur sa page, sous Autre.
tracking-no-tracker-list = Suwayomi n’a pas indiqué quels services de suivi il propose. Réessaie plus tard.
tracking-none = Ce Suwayomi n’a aucun service de suivi.
tracking-expired = La connexion a expiré. Reconnecte-toi.
tracking-signed-in = Connecté
tracking-not-signed-in = Non connecté
tracking-sign-out = Se déconnecter
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = Se connecter sur { $tracker }
# The name to sign in with, as a hint in the field.
tracking-name = Nom
tracking-name-on = Nom sur { $tracker }
tracking-password = Mot de passe
tracking-password-on = Mot de passe sur { $tracker }
tracking-sign-in = Se connecter
tracking-kept-by-suwayomi = Les noms, mots de passe et connexions vont à Suwayomi, qui les conserve. Mangarove, non.
tracking-sign-in-refused = Le service de suivi n’a pas accepté la connexion
tracking-password-refused = Le service de suivi n’a pas accepté le nom ou le mot de passe

## A title's links, on its page under Other

tracking-heading = Suivi
tracking-not-reached = Ça n’a pas atteint le service de suivi. Réessaie plus tard.
tracking-no-records = Suwayomi n’a pas indiqué ce qui est suivi. Réessaie plus tard.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = Garde ta liste de lecture à jour sur AniList et d’autres sites : connecte-toi à eux dans { $link }.
tracking-sign-in-first-link = Paramètres, sous Services de suivi
tracking-find-on = Chercher sur { $tracker }
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, chapitre { $chapter }
tracking-summary-of = { $status }, chapitre { $chapter } sur { $total }
tracking-summary-score = { $status }, chapitre { $chapter }, note { $score }
tracking-summary-of-score = { $status }, chapitre { $chapter } sur { $total }, note { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = La connexion à { $tracker } a expiré, la progression attend donc. { $link }.
tracking-sign-in-again = Se reconnecter
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = Non connecté à { $tracker }, la progression attend donc. { $link }.
tracking-behind = Lu ici jusqu’au chapitre { $chapter }, mais { $tracker } ne l’a pas encore pris en compte.
tracking-send-now = Envoyer maintenant
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker } est plus loin, au chapitre { $chapter }.
tracking-take-over = Les marquer comme lus ici
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [one] Marque le chapitre { $first } comme lu ici.
   *[other] Marque { $count } chapitres comme lus ici, les chapitres { $first } à { $last }.
}
tracking-change = Modifier
tracking-status = Statut
tracking-last-chapter = Dernier chapitre lu
tracking-score = Note
# No score given.
tracking-score-none = Aucune
# Dates of reading.
tracking-started = Commencé
tracking-finished = Terminé
tracking-private-on = Privé sur { $tracker }
tracking-save = Enregistrer
tracking-read-again = Reprendre la lecture depuis { $tracker }
tracking-unlink = Dissocier

## Finding a title on a tracker

tracking-find = Chercher
tracking-keep-private = Le garder privé sur { $tracker }
tracking-no-answer = { $tracker } n’a pas répondu. Réessaie plus tard.
tracking-nothing-found = Rien trouvé. Essaie un autre nom.
tracking-pick = Choisis celui qui correspond à ce titre. Rien n’est associé tant que tu ne l’as pas fait.
tracking-best-match = Meilleure correspondance
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
    [one] { $count } chapitre
   *[other] { $count } chapitres
}
tracking-see-on = Voir sur { $tracker }
tracking-link = Associer

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = Suite
anilist-relation-prequel = Préquelle
anilist-relation-parent = Histoire principale
anilist-relation-side-story = Histoire parallèle
anilist-relation-spin-off = Spin-off
anilist-relation-alternative = Autre version
anilist-relation-character = Mêmes personnages
anilist-relation-summary = Résumé
anilist-relation-compilation = Recueil
anilist-relation-contains = En fait partie
anilist-relation-source = Basé sur
anilist-relation-adaptation = Adaptation
anilist-relation-other = Lié
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = terminé
anilist-status-releasing = en cours de parution
anilist-status-not-yet-released = pas encore paru
anilist-status-cancelled = annulé
anilist-status-hiatus = en pause
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = Terminé
anilist-status-releasing-alone = En cours de parution
anilist-status-not-yet-released-alone = Pas encore paru
anilist-status-cancelled-alone = Annulé
anilist-status-hiatus-alone = En pause
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = Roman
anilist-kind-one-shot = One shot
anilist-kind-manhwa = Manhwa
anilist-kind-manhua = Manhua
anilist-kind-manga = Manga
