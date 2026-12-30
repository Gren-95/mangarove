# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = Kogu
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
    [one] Otsi { $count } teose seast
   *[other] Otsi { $count } teose seast
}
library-search-label = Otsi teoseid
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = Kõik
library-categories = Kategooriad
library-edit-categories = Muuda kategooriaid
library-select = Vali
library-select-hint = Vali mitu teost, et neid korraga muuta
library-favourites = Lemmikud
library-other-titles = Muud teosed
library-favourite = Lemmik
library-favourite-hint = Märgi kõik valitud teosed lemmikuks
library-unfavourite = Pole lemmik
library-unfavourite-hint = Eemalda kõigilt valitud teostelt lemmiku märge
library-unread = Lugemata
library-not-started = Alustamata
library-downloaded = Alla laaditud
# Name of the filter menu of publishing status.
library-status = Olek
# Name of the filter menu of sources.
library-source = Allikas
library-tags = Sildid
library-sort-by = Sorteeri
library-sort-recent = Viimati loetud
library-sort-unread = Enim lugemata
library-sort-added = Lisatud
library-sort-title = Pealkiri

## The covers

library-duplicates = { $count ->
    [one] Üks teos võib olla sinu kogus kaks korda
   *[other] { $count } teost võivad olla sinu kogus kaks korda
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count } alla laaditud
library-tags-hint = Puuduta üks kord sildiga teoste jaoks, uuesti ilma sildita teoste jaoks.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = Valitud teosed
library-select-all = Vali kõik näidatud teosed
library-all-shown = Kõik näidatud
library-mark-read-hint = Märgi kõik peatükid loetuks
library-mark-read = Loetud
library-mark-unread-hint = Märgi kõik peatükid lugemata
library-mark-unread = Lugemata
library-download-hint = Laadi alla lugemata peatükid
library-download = Laadi alla
library-delete-downloads-hint = Kustuta alla laaditud peatükid
library-delete-downloads = Kustuta allalaadimised
library-refresh-hint = Küsi allikatelt uusi peatükke
library-refresh = Värskenda
library-move-hint = Vii teistesse allikatesse
library-move = Vii üle
library-compare-hint = Võrdle kahte kuni kuut teost kõrvuti
library-compare = Võrdle
library-remove-hint = Eemalda kogust
library-remove = Eemalda
library-done = Valmis
library-categories-hint = Kõigile valitud teostele. Pooleldi märgitud kast: ainult mõnel on see.
library-download-text = Iga valitud teose järgmised lugemata peatükid.
library-next-5 = Järgmised 5
library-next-10 = Järgmised 10
library-all-unread = Kõik lugemata

## An empty library, and searches that find nothing

library-empty = Sinu kogu on tühi
library-empty-text = Leia oma allikatest teoseid ja lisa need või too tagasi varasem kogu.
library-find = Leia teoseid sirvimisest
library-restore = Oli sul varem kogu? Taasta Suwayomi varukoopia Suwayomi enda lehel jaotises Settings, Backup.
library-none-filtered = Ükski teos ei vasta neile filtritele.
library-none = Ükski teos ei vasta. Proovi vähemate sõnadega või teist kategooriat.

## Publishing status of a title, from its source

status-ongoing = Käimas
status-completed = Lõpetatud
status-hiatus = Pausil
status-cancelled = Tühistatud
status-licensed = Litsentseeritud
status-unknown = Tundmatu olek

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = Lugemata
library-chapters-bookmarked = Järjehoidjaga
library-chapters-downloaded = Alla laaditud
library-chapters-device = Selles seadmes
library-chapters-by-source = Allika järjekord
library-chapters-by-number = Number
library-chapters-by-date = Üleslaadimise kuupäev

## Texts the library's script fills in

js-library-selected = { $n } valitud
js-library-undo = Võta tagasi
js-library-undo-failed = Tagasivõtmine ei õnnestunud.
js-library-failed = See ei õnnestunud. Palun proovi uuesti.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
    [one] { $count } teost ei õnnestunud muuta: { $reason }
   *[other] { $count } teost ei õnnestunud muuta: { $reason }
}
js-library-not-refreshed = { $count ->
    [one] { $count } teost ei õnnestunud värskendada: { $reason }
   *[other] { $count } teost ei õnnestunud värskendada: { $reason }
}
js-library-not-removed = { $count ->
    [one] { $count } teost ei õnnestunud eemaldada: { $reason }
   *[other] { $count } teost ei õnnestunud eemaldada: { $reason }
}
js-library-not-queued = { $count ->
    [one] { $count } teost ei õnnestunud järjekorda lisada: { $reason }
   *[other] { $count } teost ei õnnestunud järjekorda lisada: { $reason }
}
js-library-mark-read-question = { $count ->
    [one] Kas märkida { $count } teose kõik peatükid loetuks?
   *[other] Kas märkida { $count } teose kõik peatükid loetuks?
}
js-library-mark-read = Märgi loetuks
js-library-mark-unread-question = { $count ->
    [one] Kas märkida { $count } teose kõik peatükid lugemata?
   *[other] Kas märkida { $count } teose kõik peatükid lugemata?
}
js-library-mark-unread = Märgi lugemata
js-library-delete-question = { $count ->
    [one] Kas kustutada { $count } teose alla laaditud peatükid serverist?
   *[other] Kas kustutada { $count } teose alla laaditud peatükid serverist?
}
js-library-delete = Kustuta
js-library-compare-count = Vali võrdlemiseks kaks kuni kuus teost.
js-library-refreshing = { $count ->
    [one] Värskendan taustal üht teost. Menüü näitab, kui kaugel see on.
   *[other] Värskendan taustal { $count } teost. Menüü näitab, kui kaugel see on.
}
js-library-removed = { $count ->
    [one] Kogust eemaldati { $count } teos.
   *[other] Kogust eemaldati { $count } teost.
}
# $name is the category.
js-library-added-to = { $count ->
    [one] Kategooriasse { $name } lisati { $count } teos.
   *[other] Kategooriasse { $name } lisati { $count } teost.
}
js-library-removed-from = { $count ->
    [one] Kategooriast { $name } eemaldati { $count } teos.
   *[other] Kategooriast { $name } eemaldati { $count } teost.
}
js-library-downloading = { $count ->
    [one] Laadin alla { $count } teose jaoks. Vaata allalaadimisi.
   *[other] Laadin alla { $count } teose jaoks. Vaata allalaadimisi.
}
library-continue-reading = Jätka lugemist
library-resume-unread = { $count ->
    [one] Üks lugemata peatükk
   *[other] { $count } lugemata peatükki
}

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = Loetud
finished-title = Lõpuni loetud teosed
finished-count = { $count ->
    [one] { $count } lõpuni loetud teose saab viia kategooriasse { $shelf }
   *[other] { $count } lõpuni loetud teost saab viia kategooriasse { $shelf }
}
finished-explain = Oled need lõpuni lugenud ja need on lõppenud. Need lahkuvad praegustest kategooriatest.
finished-why = Oled kõik läbi lugenud ja teos on lõppenud.
# A hint on the button that moves one title.
finished-leaves = See lahkub praegustest kategooriatest
finished-move = Vii kategooriasse { $shelf }
finished-moved = Viidud kategooriasse { $shelf }.
finished-stay = Jäta siia
finished-stay-all = Jäta kõik oma kohale
