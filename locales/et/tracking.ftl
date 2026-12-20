# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = Sisselogimine
tracking-signing-in = Login sisse…
tracking-trackers = Jälgijad
tracking-settings-intro = Hoiab sinu lugemisnimekirjad nendel saitidel lugemise ajal ajakohasena. Seo teos nendega teose lehel jaotises Muu.
tracking-no-tracker-list = Suwayomi ei öelnud, millised jälgijad tal on. Proovi hiljem uuesti.
tracking-none = Sellel Suwayomil pole jälgijaid.
tracking-expired = Sisselogimine on aegunud. Logi uuesti sisse.
tracking-signed-in = Sisse logitud
tracking-not-signed-in = Pole sisse logitud
tracking-sign-out = Logi välja
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = Logi sisse saidil { $tracker }
# The name to sign in with, as a hint in the field.
tracking-name = Kasutajanimi
tracking-name-on = Kasutajanimi saidil { $tracker }
tracking-password = Parool
tracking-password-on = Parool saidil { $tracker }
tracking-sign-in = Logi sisse
tracking-kept-by-suwayomi = Kasutajanimed, paroolid ja sisselogimised lähevad Suwayomile, mis neid hoiab. Mangarove neid ei hoia.
tracking-sign-in-refused = Jälgija ei võtnud sisselogimist vastu
tracking-password-refused = Jälgija ei võtnud kasutajanime või parooli vastu

## A title's links, on its page under Other

tracking-heading = Jälgimine
tracking-not-reached = See ei jõudnud jälgijani. Proovi hiljem uuesti.
tracking-no-records = Suwayomi ei öelnud, mida jälgitakse. Proovi hiljem uuesti.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = Hoia oma lugemisnimekiri AniListis ja teistel saitidel ajakohasena: logi neisse sisse siin: { $link }.
tracking-sign-in-first-link = Seaded, jaotis Jälgijad
tracking-find-on = Otsi saidilt { $tracker }
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, peatükk { $chapter }
tracking-summary-of = { $status }, peatükk { $chapter }/{ $total }
tracking-summary-score = { $status }, peatükk { $chapter }, hinne { $score }
tracking-summary-of-score = { $status }, peatükk { $chapter }/{ $total }, hinne { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = Sisselogimine saidile { $tracker } on aegunud, seega edenemine ootab. { $link }.
tracking-sign-in-again = Logi uuesti sisse
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = Saidile { $tracker } pole sisse logitud, seega edenemine ootab. { $link }.
tracking-behind = Siin on loetud kuni peatükini { $chapter }, aga { $tracker } pole seda veel vastu võtnud.
tracking-send-now = Saada kohe
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker } on kaugemal, peatükil { $chapter }.
tracking-take-over = Märgi need siin loetuks
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [one] Märgib peatüki { $first } siin loetuks.
   *[other] Märgib siin loetuks { $count } peatükki, peatükid { $first } kuni { $last }.
}
tracking-change = Muuda
tracking-status = Olek
tracking-last-chapter = Viimati loetud peatükk
tracking-score = Hinne
# No score given.
tracking-score-none = Puudub
# Dates of reading.
tracking-started = Alustatud
tracking-finished = Lõpetatud
tracking-private-on = Privaatne saidil { $tracker }
tracking-save = Salvesta
tracking-read-again = Loe uuesti saidilt { $tracker }
tracking-unlink = Eemalda seos

## Finding a title on a tracker

tracking-find = Otsi
tracking-keep-private = Hoia saidil { $tracker } privaatsena
tracking-no-answer = { $tracker } ei vastanud. Proovi hiljem uuesti.
tracking-nothing-found = Midagi ei leitud. Proovi teist nime.
tracking-pick = Vali see, mis on just see teos. Midagi ei seota enne, kui oled valinud.
tracking-best-match = Parim vaste
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
    [one] { $count } peatükk
   *[other] { $count } peatükki
}
tracking-see-on = Vaata saidil { $tracker }
tracking-link = Seo

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = Järg
anilist-relation-prequel = Eellugu
anilist-relation-parent = Põhilugu
anilist-relation-side-story = Kõrvallugu
anilist-relation-spin-off = Harulugu
anilist-relation-alternative = Teine versioon
anilist-relation-character = Samad tegelased
anilist-relation-summary = Kokkuvõte
anilist-relation-compilation = Kogumik
anilist-relation-contains = Selle osa
anilist-relation-source = Põhineb teosel
anilist-relation-adaptation = Adaptsioon
anilist-relation-other = Seotud
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = lõpetatud
anilist-status-releasing = veel ilmub
anilist-status-not-yet-released = pole veel ilmunud
anilist-status-cancelled = tühistatud
anilist-status-hiatus = pausil
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = Lõpetatud
anilist-status-releasing-alone = Veel ilmub
anilist-status-not-yet-released-alone = Pole veel ilmunud
anilist-status-cancelled-alone = Tühistatud
anilist-status-hiatus-alone = Pausil
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = Romaan
anilist-kind-one-shot = Üksiklugu
anilist-kind-manhwa = Manhwa
anilist-kind-manhua = Manhua
anilist-kind-manga = Manga
