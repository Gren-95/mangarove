# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [one] Peatükk { $first } puudub
   *[other] Peatükid { $first } kuni { $last } puuduvad
}

## Saved searches, under Browse

other-search-needs-name = Salvestatud otsingul peab olema nimi
other-searches-at-most = Salvestada saab kõige rohkem { $most } otsingut

## Favourites

favourites-title = Lemmikud
favourites-shown-as = Näita lemmikuid
favourites-by-category = Kategooriate kaupa
favourites-together = Kõik koos
favourites-none = Lemmikuid veel pole. Märgi teos tema lehel tähega või vali kogus nupuga Vali mitu korraga.
favourites-suwayomi-note = Lemmikuid hoiab Mangarove. Suwayomi ja teised selle rakendused neid ei näita.

## The setup walkthrough, on a first start

setup-title = Mangarove'i seadistamine
setup-step = Samm { $step } / { $steps }
setup-welcome = Tere tulemast Mangarove'i
setup-welcome-text = Mõned valikud enne alustamist. Igaühe jaoks on valik juba tehtud ja kõiki saab hiljem seadetes muuta.
setup-device-note = Keelt ja teemat hoitakse selles seadmes, nii et igal telefonil või arvutil võib olla oma.
setup-favourites = Lemmikud
setup-favourites-text = Märgi teosed, mis sulle kõige rohkem meeldivad, tähega. Need saavad igas kategoorias oma rea, filtri ja lehe, mis kogub need kõigist kategooriatest kokku, uued peatükid eespool. Teos jääb oma kategooriatesse.
setup-other-sites = Andmed teistelt saitidelt
setup-other-sites-text = Teose lehel saab näidata arutelu, teisi nimesid ja andmeid AniListist ning uusimat peatükki ja gruppe MangaUpdatesist. Nende leidmiseks saadab Mangarove sinu teoste nimed neile saitidele.
setup-ready = Valmis
setup-ready-text = See on kõik. Teoste leidmiseks lisa allikaid jaotises Sirvi ning vaata seadetest ette allalaadimist, teateid uute peatükkide kohta ja muud.
setup-back = Tagasi
setup-next = Edasi
setup-finish = Hakka lugema

## Background work: a line in the menu, and pages that wait for it

work-dismiss = Peida see teade
work-refreshing-one = Värskendan teost { $title }
work-refreshing = Värskendan teoseid: { $done }/{ $total }
work-refreshed = { $count ->
    [one] Üks teos värskendatud
   *[other] { $count } teost värskendatud
}
work-refresh-failed = { $count ->
    [one] Üks teos { $total }-st jäi värskendamata: { $reason }
   *[other] { $count } teost { $total }-st jäi värskendamata: { $reason }
}
work-refresh-failed-one = Jäi värskendamata: { $reason }
work-refresh-failed-named = Jäi värskendamata: { $title }. { $reason }
work-moving = Viin teost { $title } üle
work-moving-a-title = Viin teost üle
work-moved = Viidud uude allikasse
work-move-failed = Üle ei viidud: { $reason }
work-looking = Küsin repositooriumidelt uusi allikaid
work-looked = Allikate loend on ajakohane
work-look-failed = Repositooriumid ei vastanud: { $reason }
work-downloading = Laadin peatükke alla: { $done }/{ $total }
work-downloaded = Allalaadimised valmis
work-wait-details = Toon allikast { $source } andmed ja peatükid
work-wait-chapters = Toon allikast { $source } peatükid
work-wait-note = See jätkub ka siis, kui lehelt lahkud, ja menüü näitab, kui kaugel see on.
