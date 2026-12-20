# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = Hooldus
# Link back to the Settings page.
maintenance-back = Seaded
maintenance-intro = Suwayomi ja Mangarove'i hooldus. Enamikku sellest on harva vaja.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = Jaotised
# The row of links to the parts of the page.
maintenance-nav-backups = Varukoopiad
maintenance-nav-clearing = Puhastamine
maintenance-nav-version = Versioon
maintenance-nav-covers = Kaaned
maintenance-nav-attention = Vajab tähelepanu
maintenance-nav-errors = Vead

## Maintenance: backups

maintenance-backup-heading = Suwayomi varukoopiad
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = Varukoopia sisaldab sinu kogu, kategooriaid, loetut ja seadeid. { $warning } See laaditakse otse sellesse seadmesse ja seda ei hoita kusagil mujal.
maintenance-backup-intro-warning = See võib sisaldada ka jälgijate sisselogimisi, seega hoia seda kindlas kohas ja ära jaga seda.
# Opens the list of what goes into a backup.
maintenance-backup-choose = Vali, mis sisse läheb
maintenance-backup-manga = Kogu teosed
maintenance-backup-categories = Kategooriad
maintenance-backup-chapters = Peatükid ja loetu
maintenance-backup-history = Lugemise ajalugu
maintenance-backup-tracking = Jälgijad
maintenance-backup-tracking-hint = Võib sisaldada jälgijasaitide sisselogimisi.
maintenance-backup-client-data = Rakenduste (nt Mangarove) andmed
maintenance-backup-client-data-hint = Märkused, peidetud grupid ja muud Suwayomis hoitavad seaded.
maintenance-backup-server-settings = Suwayomi seaded
maintenance-backup-make = Tee varukoopia
maintenance-backup-unreadable = See fail pole varukoopia, mida Suwayomi lugeda suudab. See võib olla rikutud, poolik või teisest rakendusest.
maintenance-restore-heading = Kontrolli või taasta varukoopia
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = Vali varukoopia fail. Kõigepealt seda kontrollitakse; midagi ei muutu enne, kui selle taastad. Kuni { $most } MB.
maintenance-restore-choose = Vali varukoopia fail
maintenance-restore-start = Taasta see varukoopia
maintenance-restore-dialog-title = Kas taastada see varukoopia?
maintenance-restore-dialog-adds = Varukoopias olevad teosed, kategooriad ja loetu lisatakse sellele, mis Suwayomil praegu on.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }, samuti rakenduste (nt Mangarove) andmed: märkused, peidetud grupid ja muu selline.
maintenance-restore-dialog-replace = Varukoopias olevad seaded asendavad need, mis Suwayomil praegu on
maintenance-restore-dialog-undo = Seda ei saa tagasi võtta. Tee kõigepealt varukoopia, kui võid tahta asju tagasi nii, nagu need praegu on.
maintenance-restore-cancel = Loobu
maintenance-restore-confirm = Taasta

## Maintenance: clearing

maintenance-clearing-heading = Puhastamine
maintenance-clear-images-heading = Vahemällu salvestatud pildid
maintenance-clear-images-hint = Aitab, kui leheküljed või kaaned paistavad katki või aegunud, või et vabastada serveris ruumi.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = Tühjenda
maintenance-clear-images-confirm = Kas tühjendada vahemällu salvestatud pildid? Sirvimisest hoitud leheküljed ja kaaned eemaldatakse ning vajadusel tuuakse uuesti allikatest. Alla laaditud peatükid ja sinu kogu kaaned jäävad alles.
maintenance-clear-images = Tühjenda piltide vahemälu
maintenance-clear-browser-heading = Sisseehitatud brauseri küpsised ja vahemälu
maintenance-clear-browser-hint = Suwayomi avab mõned saidid oma brauseris. Selle tühjendamine aitab, kui allikas kukub pidevalt saidi kontrollist läbi või palub ikka ja jälle uuesti sisse logida.
maintenance-clear-browser-confirm = Kas tühjendada sisseehitatud brauseri küpsised ja vahemälu? Allikate sisselogimised ja läbitud saidikontrollid unustatakse.
maintenance-clear-browser = Tühjenda küpsised ja vahemälu

## Maintenance: the version of Suwayomi

maintenance-version-heading = Suwayomi versioon
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = Otsi uuemat versiooni
maintenance-version-install = Uue versiooni paigaldamine on serveri haldaja otsustada.
maintenance-version-unknown = Suwayomi ei vasta, seega selle versioon pole teada.

## Maintenance: covers

maintenance-covers-heading = Kaaned
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
    [one] Hoitud { $count } kaas, { $size }.
   *[other] Hoitud { $count } kaant, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = Alla laaditud peatükid: { $size }. { $link }
maintenance-downloads-see = Vaata allalaadimisi
maintenance-covers-explain = Mangarove hoiab igast kaanest jäädavalt väikest koopiat, seega allika uus kaas ei ilmu iseenesest. Ühe teose uue kaane saamiseks vajuta selle lehel jaotises Muu nuppu Uus kaas.
# The button that confirms, in the question before it.
maintenance-covers-again-yes = Tee uuesti
maintenance-covers-again-confirm = Kas teha kõik kaaned uuesti? Need tehakse Suwayomist sirvimise käigus uuesti, mis on mõnda aega aeglasem.
maintenance-covers-again = Tee kõik kaaned uuesti

## Maintenance: titles that need attention

maintenance-attention-heading = Tähelepanu vajavad teosed
# $cause is an error, often in English.
maintenance-attention-unread = Viimast kontrolli ei õnnestunud lugeda: { $cause }
maintenance-attention-none = Miski ei vaja tähelepanu.
maintenance-attention-hint = Vii teos teise allikasse või värskenda seda, et selle allikalt uuesti küsida.
maintenance-attention-move = Vii üle
maintenance-attention-refresh = Värskenda
# Under a title, why it needs attention.
maintenance-trouble-no-source = Selle allikas pole paigaldatud
maintenance-trouble-no-chapters = Sellel pole peatükke
maintenance-trouble-failed-check = See ebaõnnestus viimases uute peatükkide kontrollis

## Maintenance: the last errors

maintenance-errors-heading = Viimased vead
maintenance-errors-none = Pärast Mangarove'i käivitamist pole vigu olnud.
maintenance-errors-count = { $count ->
    [one] { $count } viga pärast Mangarove'i käivitamist
   *[other] { $count } viga pärast Mangarove'i käivitamist
}
maintenance-errors-hint = Aadressid, võtmed ja tokenid jäetakse välja, seega võib neid veateates jagada.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }, { $place }, { $times } korda
# When the time of an error is not known.
maintenance-some-time = millalgi
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = privaatne teos

## Saved files that could not be read, shown in Settings

maintenance-file-newer = Faili { $file } kirjutas uuem Mangarove (vorming { $found }, see versioon tunneb vormingut { $known }). Kasutatakse seda, millest see versioon aru saab; algne fail on hoitud nimega { $copy }.
# $cause is an error in English.
maintenance-file-damaged = Faili { $file } ei õnnestunud lugeda ({ $cause }), seega käivitus Mangarove ilma selleta.
maintenance-file-damaged-kept = Faili { $file } ei õnnestunud lugeda ({ $cause }), seega käivitus Mangarove ilma selleta. Fail on hoitud nimega { $copy }.

## Maintenance: texts for the page's script

js-maintenance-backup-making = Teen varukoopiat. Suure kogu puhul võib see võtta minuti.
js-maintenance-backup-failed = Varukoopiat ei õnnestunud teha. Suwayomi võib olla hõivatud või maas. Palun proovi uuesti.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = Varukoopia tehtud: { $name }, { $size }. Hoia seda kindlas kohas.
js-maintenance-file-too-big = { $name } on { $size }, see on rohkem, kui varukoopia tohib olla.
js-maintenance-checking = Kontrollin: { $name }…
js-maintenance-not-sent = Faili ei õnnestunud saata. Palun proovi uuesti.
js-maintenance-too-large = See fail on varukoopia jaoks liiga suur.
js-maintenance-no-answer = Suwayomi ei vastanud. Palun proovi uuesti.
js-maintenance-readable = { $name } on varukoopia, mida Suwayomi suudab lugeda.
# $list is a list of names.
js-maintenance-missing-sources = Kasutatud allikad, mis pole paigaldatud: { $list }. Nende teosed tulevad tagasi, kuid ei saa uusi peatükke enne, kui allikas on paigaldatud.
js-maintenance-missing-trackers = Kasutatud jälgijad, kuhu pole sisse logitud: { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = Ootan alustamist
js-maintenance-step-categories = Taastan kategooriaid
js-maintenance-step-manga = Taastan teoseid
js-maintenance-step-meta = Taastan rakenduste andmeid
js-maintenance-step-settings = Taastan seadeid
js-maintenance-step-other = Taastan
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }: { $done }/{ $total }…
js-maintenance-restored = Varukoopia on taastatud.
js-maintenance-restore-failed = Taastamine katkes poole peal. Seni taastatu jääb alles.
js-maintenance-sending = Saadan varukoopiat…
js-maintenance-restore-not-started = Taastamist ei õnnestunud alustada. Palun proovi uuesti.
js-maintenance-cleared-images = Piltide vahemälu on tühjendatud.
js-maintenance-cleared-browser = Sisseehitatud brauseri küpsised ja vahemälu on tühjendatud.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = Otsin…
js-maintenance-version-failed = Uuemat versiooni ei õnnestunud otsida. Suwayomil ei pruugi olla internetiühendust.
js-maintenance-newest = See on uusim versioon.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = Uuem versioon on väljas: { $tag }.{ " " }
js-maintenance-what-is-new = Mis on uut
js-maintenance-covers-again = Kaaned tehakse sirvimise käigus uuesti.

## Downloads: the page

downloads-title = Allalaadimised
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = Automaatika
downloads-stored-heading = Serveris
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove lõpetas ise allalaadimise. { $why } Muuda piirangut jaotises { $link }.
downloads-own = { $count ->
    [one] Mangarove laadis neist { $count } peatüki ise alla.
   *[other] Mangarove laadis neist { $count } peatükki ise alla.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
    [one] Mangarove laadis neist { $count } peatüki ise alla, piirang on { $limit }.
   *[other] Mangarove laadis neist { $count } peatükki ise alla, piirang on { $limit }.
}
# $free and $total are sizes such as 120 GB.
downloads-disk = Kettal on vaba { $free }, kokku { $total }.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = Kettal on vaba { $free }, kokku { $total }, { $warning }.
downloads-disk-nearly-full = peaaegu täis
downloads-stored-none = Ühtegi peatükki pole alla laaditud.
downloads-stored-summary = { $count ->
    [one] { $count } peatükk
   *[other] { $count } peatükki
} { $titles ->
    [one] { $titles } teosest
   *[other] { $titles } teosest
}, neist { $read } loetud.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = Kustuta
downloads-delete-read-confirm = { $count ->
    [one] Kas kustutada { $count } loetud peatükk? Järjehoidjaga peatükid jäävad alles.
   *[other] Kas kustutada { $count } loetud peatükki? Järjehoidjaga peatükid jäävad alles.
}
downloads-delete-read-title = Kustuta loetud peatükid
downloads-delete-read = Kustuta loetud
downloads-delete-all-confirm = { $count ->
    [one] Kas kustutada serverist see { $count } peatükk?
   *[other] Kas kustutada serverist kõik { $count } peatükki?
}
downloads-delete-all-title = Kustuta kõik allalaadimised
downloads-delete-all = Kustuta kõik
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count ->
        [one] { $count } peatükk
       *[other] { $count } peatükki
    }
   *[other] { $count ->
        [one] { $count } peatükk, { $read } loetud
       *[other] { $count } peatükki, { $read } loetud
    }
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = Kas kustutada teose { $title } loetud peatükid?
downloads-title-delete-read-label = Kustuta teose { $title } loetud peatükid
# Short button beside each title, next to its icon.
downloads-title-delete-read = Loetud
downloads-title-delete-all-confirm = Kas kustutada teose { $title } kõik alla laaditud peatükid?
downloads-title-delete-all-label = Kustuta teose { $title } kõik allalaadimised
# Short button beside each title, next to its icon.
downloads-title-delete-all = Kõik

## Downloads: new chapters

downloads-new-heading = Uued peatükid
downloads-new-who = Kes laadib uusi peatükke ise alla
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] Peatükke laadivad ise alla kaks asja. { $suwayomi } saab uusi peatükke alla laadida kohe, kui kontroll need leiab, siin valitud kategooriate jaoks. Need on Suwayomi seaded, seega kehtivad need ka seal. { $mangarove } saab lugemise ajal järgmisi peatükke alla laaditult hoida, jaotises { $link } (praegu väljas).
   *[other] Peatükke laadivad ise alla kaks asja. { $suwayomi } saab uusi peatükke alla laadida kohe, kui kontroll need leiab, siin valitud kategooriate jaoks. Need on Suwayomi seaded, seega kehtivad need ka seal. { $mangarove } hoiab lugemise ajal järgmised { $ahead } peatükki alla laaditult, jaotises { $link }.
}
downloads-new-suwayomi = Suwayomi laadib uued peatükid alla
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = Tavapäraselt
downloads-include-always = Alati
downloads-include-never = Mitte kunagi

## Downloads: the queue

downloads-queue-empty = Midagi pole ootel.
downloads-queue-waiting = { $count } ootel
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count } ootel, { $failed }
downloads-queue-failed = { $count } ebaõnnestus
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. Peatatud.
downloads-queue-pause = Peata
# Starts the paused queue again.
downloads-queue-resume = Jätka
downloads-queue-retry-all = Proovi kõiki uuesti
# The button that confirms, in the question before it.
downloads-queue-clear-yes = Tühjenda
downloads-queue-clear-confirm = { $count ->
    [one] Kas eemaldada { $count } peatükk järjekorrast?
   *[other] Kas eemaldada kõik { $count } peatükki järjekorrast?
}
downloads-queue-clear = Tühjenda
downloads-queue-hint = Ava teos, et peatükke serverisse salvestada.
downloads-queue-first-title = Laadi need esimesena alla
downloads-queue-first = Esimesena
downloads-queue-cancel-title = Tühista kõik selle teose omad
downloads-queue-cancel-label = Tühista teose { $title } kõik allalaadimised
# After the name of a chapter that failed to download.
downloads-item-failed = · ebaõnnestus
downloads-item-failed-after = { $tries ->
    [one] · ebaõnnestus pärast { $tries } katset
   *[other] · ebaõnnestus pärast { $tries } katset
}
downloads-item-retry = Proovi uuesti
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = Varasemaks: { $chapter }
downloads-item-later = Hilisemaks: { $chapter }
downloads-item-cancel = Tühista: { $chapter }

## Downloads: texts for the page's script

js-downloads-not-done = See ei õnnestunud. Palun proovi uuesti.

## Duplicates: the list

duplicates-title = Duplikaadid
duplicates-intro = Teosed, mis on tõenäoliselt sinu kogus kaks korda, tavaliselt kahest allikast. Edenemine on siis jagatud ja mõlemat kontrollitakse uute peatükkide osas. Võrdle neid ja hoia üks alles: loetu tuleb kaasa.
duplicates-none = Ükski teos ei paista olevat sinu kogus kaks korda.
# Why titles are thought to be the same.
duplicates-same-name = Sama nimi
duplicates-by-anilist = Teised nimed ühtivad, ütleb AniList
duplicates-similar = Sarnased nimed, vähem kindel
duplicates-no-source = Allikas pole paigaldatud
duplicates-unread = { $count } lugemata
duplicates-compare = Võrdle
# Marks a group as not being the same title.
duplicates-dismiss = Pole sama

## Duplicates: comparing

duplicates-compare-title = Võrdle
duplicates-nothing-to-compare = Pole midagi võrrelda
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = Vali oma kogust kaks kuni kuus teost lehel { $link }.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = Ava peatükk
duplicates-open-from-each = igaühest
# Labels of the facts about each title.
duplicates-fact-source = Allikas
duplicates-fact-status = Olek
duplicates-fact-author = Autor
duplicates-fact-chapters = Peatükid
duplicates-fact-newest = Uusim
duplicates-fact-missing = Puudu
duplicates-fact-read = Loetud
duplicates-fact-bookmarked = Järjehoidjaga
duplicates-fact-downloaded = Alla laaditud
# The source of a title is not installed.
duplicates-not-installed = Pole paigaldatud
duplicates-author-unknown = Teadmata
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = Puudub
duplicates-more-gaps = ja veel { $count } lünka
duplicates-date-unknown = kuupäev teadmata
duplicates-today = täna
duplicates-yesterday = eile
duplicates-days-ago = { $count ->
    [one] { $count } päev tagasi
   *[other] { $count } päeva tagasi
}
duplicates-months-ago = { $count ->
    [one] { $count } kuu tagasi
   *[other] { $count } kuud tagasi
}
duplicates-years-ago = { $count ->
    [one] { $count } aasta tagasi
   *[other] { $count } aastat tagasi
}
duplicates-open = Ava: { $chapter }
duplicates-no-chapter = Peatükki { $number } siin pole
duplicates-keep-this = Hoia see

## Duplicates: keeping one

duplicates-keep-title = Hoia üks
duplicates-keep-heading = Kas hoida see?
duplicates-keep-counts = { $count ->
    [one] { $count } peatükk, { $read } loetud
   *[other] { $count } peatükki, { $read } loetud
}
# A title merged into the one kept, and its source.
duplicates-from = Teosest { $title } ({ $source })
duplicates-from-no-source = Teosest { $title } (allikas pole paigaldatud)
duplicates-plan-read = Loetuks märgitavaid peatükke: { $count }.
duplicates-plan-started = Alustatud peatükke, mis säilitavad oma lehekülje: { $count }.
duplicates-plan-bookmarked = Kaasa tulevaid järjehoidjaid: { $count }.
duplicates-plan-leaves = Selle kategooriad tulevad kaasa ja see lahkub sinu kogust.
duplicates-plan-nothing-unread = Midagi loetut ei muutu lugemata.
duplicates-keep-no-chapters = Sellel teosel pole peatükke, seega ei saa sellega midagi liita. Hoia mõni teine.
duplicates-delete-downloads = { $count ->
    [one] Kustuta ka teistest alla laaditud { $count } peatükk. Muidu jääb see serverisse.
   *[other] Kustuta ka teistest alla laaditud { $count } peatükki. Muidu jäävad need serverisse.
}

## Duplicates: texts for the page's script

js-duplicates-none = Ükski teos ei paista olevat sinu kogus kaks korda.
