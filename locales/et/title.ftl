# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = Tagasi
# The cover; it opens a larger view.
title-larger-cover = Suurem kaas
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = Alusta: { $chapter }
title-continue = Jätka: { $chapter }
# Every chapter is read: from the last one again.
title-reread = Loe uuesti: { $chapter }
title-in-library = Kogus
title-remove = Eemalda
title-remove-question = Kas eemaldada see teos sinu kogust?
title-add = Lisa kogusse
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = See paistab juba sinu kogus olevat:
# After a title in that list: the source it is read from.
title-already-from = allikast { $source }
title-source-not-installed = allikas pole paigaldatud
title-compare = Võrdle
title-refresh = Värskenda
title-refresh-hint = Küsi allikalt uusi peatükke
title-share = Jaga
title-share-hint = Jaga või kopeeri link
title-source-gone = Selle teose allikas pole enam paigaldatud, seega uusi peatükke ei tule. Vali Vii üle, et valida teine allikas.

## Tabs: About, Comments, Other

title-tabs = Veel selle teose kohta
title-tab-about = Teave
title-tab-comments = Kommentaarid
title-tab-other = Muu
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status }, allikas { $source }
title-no-tags = Silte veel pole.
title-tag-in-library = Sildiga { $tag } teosed sinu kogus
# A small search button after a tag.
title-tag-in-source = { $tag } selles allikas
title-tag-in-source-hint = Otsi seda sellest allikast
# Unfolds the tags; $count is how many there are.
title-show-all = Näita kõiki ({ $count })
title-show-fewer = Näita vähem
# Unfold and fold a long text.
title-more = Rohkem
title-less = Vähem
title-no-description = Allikas ei anna kirjeldust.
title-loading = Laadin…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = Hinded, arvustused ja foorumilõimed võivad tulla AniListist. Lülita see sisse siin: { $link }.
title-comments-off-link = Seaded, jaotis Automaatika
title-move = Vii teise allikasse
title-open-at-source = Ava allika saidil
title-new-cover = Uus kaas
title-new-cover-hint = Too kaas, mis allikal praegu on
title-categories = Kategooriad
title-note = Märkus
title-note-hint = Sinu enda märkus selle teose kohta
title-edit-note = Muuda
title-add-note = Lisa märkus
title-note-example = Näiteks: jäin turniiri juures pooleli
title-note-kept = Hoitakse Suwayomis, seega näitavad seda kõik seadmed. Kogu otsing otsib ka märkustest.
title-cancel = Loobu
title-save = Salvesta
title-done = Valmis
# The larger cover.
title-cover-of = Kaas: { $title }
# The name of the file when the cover is saved.
title-cover-file = { $title } kaas

## Where the text comes from, such as "From AniList"

title-from = Allikas: { $source }

## AniList: names and facts in the About tab

title-also-called = Tuntud ka kui
title-all-names = Kõik nimed
title-fewer-names = Vähem nimesid
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $kind } aastast { $year }, { $status }
    [ky] { $kind } aastast { $year }
    [ks] { $kind }, { $status }
    [ys] Aastast { $year }, { $status }
    [y] Aastast { $year }
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = Lugu ja joonistus: { $names }
title-facts-story-and-art = Lugu: { $story }, joonistus: { $art }
title-facts-story = Lugu: { $names }
title-facts-art = Joonistus: { $names }
title-more-from-anilist = Veel AniListist
title-description = Kirjeldus
title-tags = Sildid
title-related = Seotud teosed
title-similar = Sarnased teosed
title-search-sources = Otsi oma allikatest
title-name-opens-search = Nimi avab otsingu sinu allikates.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = Selle teose hinded, arvustused ja foorumilõimed. Otsimisel saadetakse teose nimi AniListile.
title-find-on-anilist = Otsi AniListist
title-mu-ask = Uusim kuskil ilmunud peatükk ja millised grupid seda teost tõlgivad. Otsimisel saadetakse teose nimi MangaUpdatesile.
title-find-on-mu = Otsi MangaUpdatesist
# $name is the name that was looked for.
title-anilist-none = AniList ei tunne teost nimega { $name }.
title-mu-none = MangaUpdates ei tunne teost nimega { $name }.
title-which = Milline neist see on?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
    [one] { $count } peatükk
   *[other] { $count } peatükki
}
# After a title found: other names it has.
title-candidate-also = ka { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $kind } aastast { $year }
title-this-one = See
title-another-name = Teine nimi, mida otsida
title-another-name-mu = Teine nimi, mida MangaUpdatesist otsida
title-look-for-name = Otsi seda nime
title-not-on-anilist = Seda pole AniListis
title-not-on-mu = Seda pole MangaUpdatesis
title-open-on-anilist = Ava AniListis
title-open-on-mu = Ava MangaUpdatesis
title-not-this = Pole see teos?
title-marked-not-on-anilist = Märgitud, et AniListis pole.
title-marked-not-on-mu = Märgitud, et MangaUpdatesis pole.
title-look-again = Otsi uuesti
title-anilist-down = AniList ei vastanud. Ülejäänud Mangarove töötab tavapäraselt; proovi hiljem uuesti.
title-mu-down = MangaUpdates ei vastanud. Ülejäänud Mangarove töötab tavapäraselt; proovi hiljem uuesti.
title-try-again = Proovi uuesti

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = Keskmine hinne { $score }
title-readers = Lugejaid: { $count }
title-reviews = Arvustused
title-review = { $score }/100, autor { $user }
title-review-helpful = { $score }/100, autor { $user }, kasulikuks pidas { $helpful }/{ $rated }
title-forum = Foorum
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
    [one] { $replies } vastus, viimane { $when }
   *[other] { $replies } vastust, viimane { $when }
}
title-ago-today = täna
title-ago-yesterday = eile
title-ago-days = { $count ->
    [one] { $count } päev tagasi
   *[other] { $count } päeva tagasi
}
title-ago-months = { $count ->
    [one] { $count } kuu tagasi
   *[other] { $count } kuud tagasi
}
title-no-discussion = Arvustusi ega lõimi veel pole.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = Uusim ilmunud peatükk: { $number }.
title-mu-newest-complete = Uusim ilmunud peatükk: { $number }, lõpetatud.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, sellel on { $newest }.
title-mu-behind-by = Sinu allikas jääb { $count } peatüki võrra maha
title-mu-has-it = Sinu allikal on see olemas.
title-mu-no-number = MangaUpdates ei tea veel peatüki numbrit.
# $groups is the list of groups.
title-mu-translated-by = Tõlkinud: { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (enam mitte)
title-mu-releases = Viimased väljalasked
title-mu-release = Peatükk { $chapter }
title-mu-release-by = Peatükk { $chapter }, tõlkinud { $groups }

## A chapter with no web page

title-not-on-web = Pole veebis
title-no-web-page = Sellel peatükil pole veebilehte
title-no-web-address = Selle allikas ei anna veebiaadressi.
title-back-to-chapter = Tagasi peatüki juurde

## The chapter list

title-chapter-count = { $count ->
    [one] { $count } peatükk
   *[other] { $count } peatükki
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count } näidatud
title-newest-first = Uusimad eespool
title-oldest-first = Vanimad eespool
title-groups = Grupid
title-groups-hint = Vali ja järjesta grupid, kes seda teost tõlgivad
title-next-5 = Järgmised 5
title-next-5-hint = Laadi alla järgmised 5 lugemata peatükki
title-all-unread = Kõik lugemata
title-all-unread-hint = Laadi alla kõik lugemata peatükid
title-no-chapters = Allikas ei tagastanud ühtegi peatükki. Vajuta Värskenda, et uuesti küsida.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
    [one] { $count } peidetud grupi peatükk pole loendis.
   *[other] { $count } peidetud gruppide peatükki pole loendis.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
    [one] { $count } teise grupi koopia pole loendis.
   *[other] { $count } teiste gruppide koopiat pole loendis.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
    [one] { $count } peatükkide vaheline märkus on välja jäetud.
   *[other] { $count } peatükkide vahelist märkust on välja jäetud.
}
title-show-notes = Näita neid
title-keep-notes = Näita neid siin alati
title-notes-kept = Selle teose puhul näidatakse peatükkide vahelisi märkusi alati.
title-leave-notes-out = Jäta need seadete järgi välja
title-all-read = Oled kõik peatükid läbi lugenud.
title-none-match = Ükski peatükk ei vasta neile filtritele.
# Where a chapter is missing.
title-look-elsewhere = Otsi teistest allikatest

## Order and filters of the chapter list

title-order = Järjekord
title-order-by = Järjesta
title-by-source = Allika järjekorras
title-by-number = Numbri järgi
title-by-date = Üleslaadimise kuupäeva järgi
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = Lugemata
title-filter-bookmarked = Järjehoidjaga
title-filter-downloaded = Alla laaditud
title-filter-device = Selles seadmes
title-select = Vali
title-select-hint = Vali mitu peatükki, et neid korraga muuta
title-where-stopped = Kus pooleli jäin
title-where-stopped-hint = Keri järgmisena loetava peatükini
# Short for chapter, in the field for a chapter number.
title-chapter-short = Ptk
title-go-to-number = Mine peatüki numbrile
title-go-to = Mine peatükki

## A chapter in the list

title-stopped-at-page = Pooleli leheküljel { $page }
title-bookmarked = Järjehoidjaga
title-on-device = Selles seadmes
title-on-server = Serveris
# A button that marks the chapter read or unread.
title-read-chapter = Loetud: { $chapter }
title-read-or-unread = Loetud või lugemata
title-more-for = Veel: { $chapter }

## Choosing several chapters

title-selected = Valitud peatükid
title-all-shown = Kõik näidatud
title-all-shown-hint = Vali kõik näidatud peatükid
title-read = Loetud
title-mark-read = Märgi loetuks
title-unread = Lugemata
title-mark-unread = Märgi lugemata
title-bookmark = Järjehoidja
title-unbookmark = Eemalda järjehoidja
title-remove-bookmarks = Eemalda järjehoidjad
title-download = Laadi alla
title-download-to-server = Laadi alla serverisse
title-keep-here = Hoia siin
title-keep-on-device = Hoia selles seadmes
title-delete = Kustuta
title-delete-from-server = Kustuta serverist

## The groups of a title

title-groups-about = Kui peatükk tuleb mitmelt grupilt, jätkub lugemine viimati loetud grupiga. Kui sellel pole koopiat, valitakse selle loendi esimene grupp. Peidetud grupid jäetakse loendist, lugemisest ja loenditest välja.
# Chapters with no group named by the source.
title-no-group = Grupp nimetamata
title-group-up = Liiguta üles: { $group }
title-group-down = Liiguta alla: { $group }
title-reset = Lähtesta

## The menu of a chapter

title-chapter = Peatükk
title-remove-bookmark = Eemalda järjehoidja
title-keep-next-5 = Hoia see ja järgmised 4 selles seadmes
title-drop-from-device = Eemalda sellest seadmest
title-read-before = Märgi kõik varasemad peatükid loetuks

## In scripts

js-title-show-notes = Näita neid
js-title-hide-notes = Peida need
js-title-failed = See ei õnnestunud. Palun proovi uuesti.
js-title-added = Kogusse lisatud.
js-title-removed = Kogust eemaldatud.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }: märgitud loetuks
js-title-done-unread = { $name }: märgitud lugemata
js-title-done-bookmark = { $name }: lisatud järjehoidjatesse
js-title-done-unbookmark = { $name }: järjehoidja eemaldatud
js-title-done-delete = { $name }: serverist kustutatud
js-title-done-download = { $name }: lisatud allalaadimise järjekorda
js-title-marked-read = { $n ->
    [one] { $n } peatükk märgitud loetuks
   *[other] { $n } peatükki märgitud loetuks
}
js-title-no-such-chapter = Sellist peatükki siin pole.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
    [one] { $n } peatükk
   *[other] { $n } peatükki
}
js-title-delete-question = { $n ->
    [one] Kas kustutada { $n } peatükk serverist?
   *[other] Kas kustutada { $n } peatükki serverist?
}
js-title-delete = Kustuta
js-title-download-question = { $n ->
    [one] Kas laadida { $n } peatükk serverisse?
   *[other] Kas laadida { $n } peatükki serverisse?
}
js-title-download = Laadi alla
js-title-edit-note = Muuda
js-title-add-note = Lisa märkus
js-title-note-saved = Märkus salvestatud
js-title-note-removed = Märkus eemaldatud
js-title-link-copied = Link kopeeritud
js-title-copy-link = Kopeeri link:
js-title-done = Valmis
js-title-new-cover = Kaas on uus
js-title-discussion-failed = Arutelu ei laadinud.
js-title-mu-failed = MangaUpdatesi teave ei laadinud.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = Märgi need loetuks
js-title-unlink-question = Kas eemaldada selle teose seos jälgijaga { $name }? Edenemist sinna enam ei saadeta.
js-title-unlink = Eemalda seos
js-title-remove-there-question = Kas eemaldada see ka sinu nimekirjast saidil { $name }?
js-title-remove-there = Eemalda ka seal
js-title-keep-there = Hoia seal alles

## Favourites

title-favourite = Lemmik
title-favourite-hint = Märgi see teos lemmikuks või eemalda märge. See jääb oma kategooriatesse.
