# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = Uuendused
lists-updates-none-unread = Siin pole lugemata peatükke.
lists-updates-none = Uusi peatükke veel pole. Vajuta Kontrolli kohe, et neid otsida.
lists-show-older = Näita vanemaid
lists-unread-only = Ainult lugemata
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (loetud)
# After the chapters shown of a title: how many more there are.
lists-more = veel { $count }
lists-titles = { $count ->
    [one] { $count } teos
   *[other] { $count } teost
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first } kuni { $last }
lists-all-chapters = { $count ->
    [one] { $count } peatükk
   *[other] Kõik { $count } peatükki
}
lists-read = Loe
lists-read-again = Loe uuesti
# Headings of the days in Updates and History.
lists-today = Täna
lists-yesterday = Eile

## Checking for new chapters, at the top of Updates

lists-checking = Kontrollin { $finished }/{ $total }
lists-stuck = { $time } edenemiseta: ootab teost { $title } ({ $source }).
lists-stuck-unknown = { $time } edenemiseta.
lists-stuck-hint = Allikas, mis ei vasta, hoiab kinni ka oma teised teosed ja Suwayomi ei loobu sellest. Peata kontroll; kui see kordub, taaskäivita Suwayomi.
# $date is like "1 Dec, 14:05".
lists-last-checked = Viimati kontrollitud: { $date }
lists-not-checked = Pole veel kontrollitud
lists-check-now = Kontrolli kohe
lists-check-stop = Peata
lists-failed = { $count ->
    [one] { $count } teost ei õnnestunud kontrollida
   *[other] { $count } teost ei õnnestunud kontrollida
}
lists-failed-move-all = Vii kõik üle
lists-failed-move = Vii üle

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = Mida ja kui tihti kontrollitakse
# Next to the heading above, after a dot.
lists-checked-never = mitte kunagi ise
lists-checked-every = iga { $hours } tunni järel
# $date is like "1 Dec, 14:05".
lists-checked-every-next = iga { $hours } tunni järel, järgmine umbes { $date }
lists-checked-in-suwayomi = Need on Suwayomi seaded, seega kehtivad need ka seal.
lists-check-by-itself = Kontrolli ise
# Choices for how often Suwayomi checks.
lists-check-never = Mitte kunagi
lists-check-daily = Iga päev
lists-check-weekly = Iga nädal
lists-check-every = Iga { $hours } tunni järel
lists-leave-out = Jäta välja teosed, mis on
lists-leave-out-completed = Lõpetatud
lists-leave-out-not-started = Alustamata
lists-leave-out-unread = Veel lugemata peatükkidega
lists-categories = Kategooriad
# A button next to each category.
lists-check-category = Kontrolli
lists-check-only = Kontrolli kohe ainult kategooriat { $category }
lists-skipped = Viimasest kontrollist välja jäetud
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = kategoorias { $category }, mida kunagi ei kontrollita
lists-skipped-completed = lõpetatud
lists-skipped-not-started = alustamata
lists-skipped-unread = on lugemata peatükke
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = Pole kogus
lists-skipped-by-suwayomi = Suwayomi jättis välja

## History and Bookmarks

lists-history = Ajalugu
lists-history-none = Siin on näha peatükid, mida loed.
lists-continue = Jätka: { $title }
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, lehekülg { $page }
lists-bookmarks = Järjehoidjad
lists-bookmarks-none = Lisa peatükk järjehoidjatesse selle menüüst või lugejast, et see siit üles leida.

## Scripts on these pages

js-lists-failed = See ei õnnestunud. Palun proovi uuesti.

## Statistics

stats-title = Statistika
# Under the big numbers at the top; $count is that number.
stats-this-week = peatükki sel nädalal
stats-this-month = sel kuul
stats-last-week = { $count } eelmisel nädalal
stats-last-month = { $count } eelmisel kuul
stats-total = loetud kokku
stats-finished = { $count ->
    [one] lõpetatud teos
   *[other] lõpetatud teost
}
stats-streak = Lugesid midagi { $count } päeva järjest.
stats-chart-days = Iga päev loetud peatükid, viimased { $days } päeva
stats-chart-weeks = Iga nädal loetud peatükid, viimased { $weeks } nädalat
stats-chart-months = Iga kuu loetud peatükid, viimased { $months } kuud
stats-group-by = Rühmita
stats-by-day = Päev
stats-by-week = Nädal
stats-by-month = Kuu
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }: { $count ->
    [one] { $count } peatükk
   *[other] { $count } peatükki
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = Nädal ({ $date }): { $count ->
    [one] { $count } peatükk
   *[other] { $count } peatükki
}
# $from and $to are like "14:00".
stats-bar-hour = { $from } kuni { $to }: { $count ->
    [one] { $count } peatükk
   *[other] { $count } peatükki
}
stats-today = Täna
stats-nothing-in-time = Selle aja jooksul pole veel midagi loetud.
stats-as-table = Näita tabelina
# Column headings of the tables under the charts.
stats-column-chapters = Peatükid
stats-column-hour = Tund
stats-by-hour = Kellaaja järgi
stats-by-weekday = Nädalapäeva järgi
stats-top-titles = Enim loetud
stats-top-sources = Enim loetud allikad
stats-top-tags = Enim loetud sildid
stats-nothing-yet = Midagi pole veel loetud.
stats-only-last-reading = Suwayomi hoiab iga peatüki kohta ainult viimast lugemiskorda. Uuesti loetud peatükk läheb arvesse sellel hilisemal päeval ja varasemaid lugemisi ei arvestata.
stats-marked-together = Korraga loetuks märgitud peatükid on kogusummades ja loendites, aga mitte diagrammidel, sest pole teada, millal neid loeti.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = Kalender
calendar-which-titles = Millised teosed
calendar-whole-library = Kogu kogu
calendar-estimated = Allikad ei avalda kuupäevi, seega hinnatakse tulevasi peatükke varasemate põhjal.
# $time is like "14:05".
calendar-worked-out = Arvutatud kell { $time }.
calendar-legend = Kuidas kaasi lugeda
calendar-legend-sure = peab oma päevast kinni
calendar-legend-rough = umbes siis
calendar-legend-out = ilmunud
calendar-this-week = See nädal
calendar-earlier-this-week = Varem sel nädalal
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = Nädalad
calendar-previous-week = Eelmine nädal
calendar-next-week = Järgmine nädal
calendar-week-range = { $from } kuni { $to }
calendar-week-empty = Sel nädalal ei ilmunud midagi ega oodata midagi.
# Over today's column, in place of the weekday.
calendar-today-heading = Täna
calendar-nothing-due = Midagi pole oodata
calendar-nothing = Ükski teos ei ilmu veel piisavalt regulaarselt, et hinnata. Teostel peab enne olema mõni väljalase.
calendar-late = Oodati varem
calendar-days-late = { $count ->
    [one] { $count } päev hiljaks
   *[other] { $count } päeva hiljaks
}
# What is expected of a title.
calendar-chapter = Peatükk { $number }
calendar-next-chapter = Järgmine peatükk
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
    [one] { $count } peatükk
   *[other] { $count } peatükki
}
# A chapter that came out, for screen readers.
calendar-out = ilmunud

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = umbes siis
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = { $day ->
    [1] esmaspäeviti
    [2] teisipäeviti
    [3] kolmapäeviti
    [4] neljapäeviti
    [5] reedeti
    [6] laupäeviti
    [7] pühapäeviti
   *[other] { $weekday }, iga nädal
}
calendar-every-weeks = iga { $count } nädala järel
calendar-every-days = iga { $count } päeva järel
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }, iga { $count } päeva järel
calendar-around-day = umbes { $day }
calendar-today = täna
calendar-tomorrow = homme
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = Järgmine peatükk: { $when }
calendar-next-late = Järgmine peatükk: oodati varem, { $day }

## On this device

offline-title = Selles seadmes
# After the reason there is no connection, such as "This device has no network."
offline-still-works = Saad lugeda seda, mida siin hoitakse; sinu edenemine saadetakse hiljem.
offline-try-again = Proovi uuesti
offline-lost-title = Ühendus puudub
offline-lost-waiting = Leht avaneb ise, kui server vastab. Varem avatud lehed on menüüst endiselt nähtavad sellisena, nagu nad viimati olid.
offline-empty = Siin pole veel midagi. Ava peatüki menüü ja vali Hoia selles seadmes.
offline-remove-read = Eemalda loetud peatükid
offline-remove = Eemalda sellest seadmest
offline-space = Ruum selles seadmes
offline-limit = Hoia kõige rohkem
offline-no-limit = Piiranguta
offline-when-full = Kui see täis saab
offline-full-stop = Peatu ja teata sellest
offline-full-oldest = Eemalda vanimad loetud
offline-drop-read = Eemalda peatükk sellest seadmest, kui see on loetud

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove on kolinud
offline-moved-heading = Mangarove'il on uus aadress
offline-moved-text = Viin sind kohe sinna. Selles seadmes hoitud peatükid jäävad vanale aadressile; salvesta need seal uuesti.
offline-moved-go = Mine kohe

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = Selles seadmes pole selle salvestamiseks enam ruumi. Eemalda mõned seal hoitud peatükid.
js-lists-device-full = Selles seadmes pole enam ruumi.
# While a chapter is saved: $done of $total pages.
js-lists-saving = Salvestan: { $name }, { $done }/{ $total }
js-lists-cannot-keep = See brauser ei saa peatükke hoida.
js-lists-limit-reached = Selle seadme piirang on täis. Muuda seda jaotises Selles seadmes.
js-lists-limit-reached-some = Selle seadme piirang on täis: salvestati { $kept } peatükki { $count }-st. Muuda seda jaotises Selles seadmes.
js-lists-saved = { $n ->
    [one] Salvestatud selles seadmes
   *[other] { $n } peatükki salvestatud selles seadmes
}
js-lists-saving-stopped = Salvestamine peatus. Salvestati { $kept } peatükki { $count }-st.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
    [one] { $count } peatükk, { $size }
   *[other] { $count } peatükki, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = Hoitud: { $kept }.
js-lists-space-limit = Hoitud: { $kept }, kõige rohkem { $limit }.
js-lists-space-left = Hoitud: { $kept }, sellele saidile jääb veel { $left }.
js-lists-space-limit-left = Hoitud: { $kept }, kõige rohkem { $limit }, sellele saidile jääb veel { $left }.
# Why the page asked for could not be loaded.
js-lists-offline-network = Selles seadmes pole võrku.
js-lists-offline-unreachable = Server pole kättesaadav. Kodust eemal võib VPN olla välja lülitatud.
js-lists-offline-down = Server vastab, kuid Mangarove ei tööta.
js-lists-offline-slow = Server vastab liiga kaua.
js-lists-copy = Selline oli leht: { $when }.
js-lists-try-again = Proovi uuesti
js-lists-lost-kept = Loe siin hoitut ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = Võrku pole. Selles seadmes hoitud peatükid avanevad endiselt.
js-lists-connection-unreachable = Serveriga ei saa ühendust. Selles seadmes hoitud peatükid avanevad endiselt.
js-lists-connection-suwayomi = Suwayomi ei vasta. Juba avatud leheküljed töötavad endiselt.
js-lists-connection-signin = Sinu sisselogimine on lõppenud.
js-lists-sign-in = Logi sisse
js-lists-connection-ok = Mangarove ja Suwayomi vastavad.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = Ühendus, kontrollitud kell { $time }: { $state }

## Categories, a section of Settings

categories-title = Kategooriad
categories-kept-in-suwayomi = Hoitakse Suwayomis, kõigi seadmete jaoks.
categories-new = Uus kategooria
categories-add = Lisa
categories-none = Lisa kategooria, et oma kogu sorteerida.
categories-choose-icon = Vali ikoon
categories-is-private = Privaatne: selle teosed jäävad peidetuks, kuni neid näidatakse
categories-make-private = Muuda privaatseks
categories-order = Järjekord: { $category }
categories-order-hint = Lohista või kasuta üles- ja allanoolt
categories-more = Rohkem: { $category }
categories-not-private = Lõpeta privaatsus
categories-use-finished = Kasuta lõpuni loetud teoste jaoks
categories-not-finished = Ära kasuta enam lõpuni loetud teoste jaoks
categories-is-finished = Lõpuni loetud teoste jaoks
categories-rename = Nimeta ümber
categories-delete = Kustuta
# The dialog for choosing the icon of a category.
categories-icon = Ikoon
categories-icon-where = Näidatakse menüüs kategooria kõrval.
categories-no-icon = Ikoonita
js-lists-category-new-name = Kategooria { $name } uus nimi
js-lists-category-rename = Nimeta ümber
js-lists-category-delete-sure = Kas kustutada „{ $name }”? Selle teosed jäävad sinu kogusse.
js-lists-category-delete = Kustuta
js-lists-category-icon-for = Kategooria { $name } ikoon

## Private categories, a section of Settings

privacy-title = Privaatsed kategooriad
privacy-about = Privaatse kategooria teosed ei ole näha kogus, uuendustes, ajaloos, järjehoidjates, allalaadimistes, voogudes ega teadetes, kuni valid menüüs Näita privaatseid. Märgi kategooria privaatseks jaotises Kategooriad selle kõrval oleva lukuga.
privacy-no-protection = See hoiab asju jagatud ekraanil silma alt ära. See ei ole kaitse: kui teosed on näidatud, saadetakse need tavapäraselt ja Suwayomi ise näitab kõike.
privacy-change-pin = Muuda PIN-i
privacy-ask-pin = Küsi enne nende näitamist PIN-i
privacy-new-pin = Uus PIN
privacy-pin = PIN
privacy-save = Salvesta
privacy-no-pin = PIN-ita
privacy-show-first = Selle muutmiseks näita kõigepealt privaatseid kategooriaid.
js-lists-category-moved = { $name } on nüüd kohal { $place }
