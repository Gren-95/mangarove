# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $day }. { $month }
# 1 Dec
date-day-mon = { $day }. { $mon }
# 1 Dec, 14:05
date-day-mon-time = { $day }. { $mon }, { $time }
# Tue 1 Dec
date-wd-day-mon = { $wd } { $day }. { $mon }
# 1 December 2026
date-day-month-year = { $day }. { $month } { $year }
# 1 Dec 2026
date-day-mon-year = { $day }. { $mon } { $year }
# December 2026
date-month-year = { $month } { $year }
# Tuesday, 1 December
date-weekday-day-month = { $weekday }, { $day }. { $month }

month-1 = jaanuar
month-2 = veebruar
month-3 = märts
month-4 = aprill
month-5 = mai
month-6 = juuni
month-7 = juuli
month-8 = august
month-9 = september
month-10 = oktoober
month-11 = november
month-12 = detsember
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = jaanuar
month-alone-2 = veebruar
month-alone-3 = märts
month-alone-4 = aprill
month-alone-5 = mai
month-alone-6 = juuni
month-alone-7 = juuli
month-alone-8 = august
month-alone-9 = september
month-alone-10 = oktoober
month-alone-11 = november
month-alone-12 = detsember
month-short-1 = jaan
month-short-2 = veebr
month-short-3 = märts
month-short-4 = apr
month-short-5 = mai
month-short-6 = juuni
month-short-7 = juuli
month-short-8 = aug
month-short-9 = sept
month-short-10 = okt
month-short-11 = nov
month-short-12 = dets

# Monday is 1.
weekday-1 = esmaspäev
weekday-2 = teisipäev
weekday-3 = kolmapäev
weekday-4 = neljapäev
weekday-5 = reede
weekday-6 = laupäev
weekday-7 = pühapäev
weekday-short-1 = E
weekday-short-2 = T
weekday-short-3 = K
weekday-short-4 = N
weekday-short-5 = R
weekday-short-6 = L
weekday-short-7 = P

## Words shared by many pages

common-library = Kogu
common-settings = Seaded
common-to-top = Üles tagasi
common-about = Teave
common-signed-in = Sisse logitud kui { $user }.
common-sign-out = Logi välja
common-cancel = Loobu
common-ok = OK
common-show = Näita
common-close = Sulge
common-try-again = Proovi uuesti
common-go-to-library = Mine kogusse
common-titles = { $count ->
    [one] { $count } teos
   *[other] { $count } teost
}
common-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minutit
}
common-hours = { $count ->
    [one] { $count } tund
   *[other] { $count } tundi
}
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = { $count } lugemata

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = Mine sisu juurde
# Names the menu for screen readers.
common-nav-main = Peamenüü
common-show-categories = Näita kategooriaid
common-show-categories-title = Näita või peida kategooriad
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = { $waiting } ootel, { $failed } ebaõnnestus
common-downloads-failed = { $count } ebaõnnestus
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = Veel

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = Sirvi
place-updates = Uuendused
place-history = Ajalugu
place-bookmarks = Järjehoidjad
place-downloads = Allalaadimised
place-device = Selles seadmes
place-device-short = Seade
place-calendar = Kalender
place-stats = Statistika
place-favourites = Lemmikud

## Private categories and blurred covers, switched in the menu

common-hide-private = Peida privaatsed
common-hide-private-title = Peida privaatsed kategooriad jälle ära
common-show-private = Näita privaatseid
common-show-private-title = Näita privaatseid kategooriaid
common-blur-switch = Hägusta kaaned
common-blur-switch-title = Hägusta kõik kaaned või näita neid jälle
# The dialog that shows private categories: for how long.
common-show-private-for = Kui kauaks
common-show-private-visit = Selleks külastuseks
# A title from a private category, opened while those are out of sight.
common-out-of-sight = Peidetud
common-out-of-sight-text = See on privaatses kategoorias. Selle avamiseks näita privaatseid kategooriaid.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = Igaüks, kes selle aadressini jõuab, saab Mangarove'i kasutada.
common-open-warning = { $first } Määra oma sisselogimiseks AUTH_USER ja AUTH_PASSWORD_HASH või pane selle ette proksi, mis sisselogimist küsib. Kuidas, seda kirjeldab Mangarove'i repositooriumis fail docs/reverse-proxy.md.
common-open-warning-ok = Tean

## Filter menus. $menu is the name of the menu.

common-filters = Filtrid
common-filters-clear = Tühjenda filtrid
common-filter-any = Kõik
common-filter-only = Ainult
common-filter-hide = Peida
common-filter-show = Näita
common-filter-hidden = { $name }: peidetud
common-filter-remove = Eemalda filter: { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = Vaikimisi
common-filter-descending = { $name }, kahanevalt
common-filter-ascending = { $name }, kasvavalt

## Keys, as About and the reader list them

common-key-right = Nool paremale
common-key-left = Nool vasakule
common-key-down = Nool alla
common-key-up = Nool üles
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } või { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - ja +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = Otsi kogust
common-shortcut-next = Järgmine peatükk
common-shortcut-previous = Eelmine peatükk
common-shortcut-scroll = Keri ise või peata
common-shortcut-speed = Aeglasemalt ja kiiremini kerimise ajal
common-shortcut-leave = Lahku lugejast
common-letters-off = Ühetähelised ja ühemärgilised klahvid on seadetes välja lülitatud. Nooled, tühik, Page Up, Page Down ja Esc töötavad endiselt.

## About, in Settings

common-about-text = Kiire veebilugeja sinu Suwayomi kogu jaoks.
common-about-keyboard = Klaviatuur
common-about-website = Veebileht
# What changed in this version.
common-about-new = Mis on uut
common-about-source = Lähtekood
common-about-report = Teata probleemist
common-about-donate = Toeta Mangarove'i
common-about-license = Vaba tarkvara GPL-3.0 litsentsi all.
# In place of Suwayomi's version.
common-about-not-answering = Ei vasta
common-about-untested = Mangarove'i on testitud Suwayomi versioonidega { $oldest } kuni { $newest }, mitte versiooniga { $version }. Enamik asju peaks töötama; kui midagi ei tööta, palun teata sellest.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi ei saanud aru: { $fields }. Selle API on muutunud; palun teata sellest.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = Pole veel kontrollitud
common-dot-answering = Vastab
common-dot-slow = Vastab aeglaselt
common-dot-unsure = Ühel korral ei vastanud
common-dot-failing = Ei vasta
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, { $seconds } s
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }: { $error }
common-dot-checked = { $state }. Kontrollitud: { $date }

## Pages that did not load

common-failure-title = See lehekülg ei laadinud
common-failure-unreachable = Mangarove ei saa Suwayomiga ühendust
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove loeb kõike Suwayomi kaudu ja pöördus selle poole aadressil { $address }, kuid vastust ei tulnud. Tavaliselt:
common-failure-down-starting = Suwayomi ei tööta või alles käivitub: see võib võtta minuti.
common-failure-down-address = SUWAYOMI_URL osutab mujale. Konteineri sees on localhost konteiner ise: kasuta Suwayomi konteineri nime või aadressi.
common-failure-down-login = Suwayomi küsib sisselogimist: määra SUWAYOMI_AUTH, SUWAYOMI_USER ja SUWAYOMI_PASSWORD.

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi ei vastanud
common-why-down-advice = Mangarove loeb kõike Suwayomi kaudu ja see võib parasjagu taaskäivituda. Proovi hetke pärast uuesti.
common-why-login = Suwayomi keeldus sisselogimisest
common-why-login-advice = Suwayomi küsib sisselogimist ega võtnud vastu Mangarove'i oma. Kontrolli serveris SUWAYOMI_AUTH, SUWAYOMI_USER ja SUWAYOMI_PASSWORD väärtusi ning taaskäivita siis Mangarove.
common-why-unknown = Seda peatükki enam pole
common-why-unknown-advice = Selle teose peatükkide loend on pärast selle lingi loomist muutunud. Ava teos, et peatükk uuesti üles leida.
common-why-gone = See peatükk on allikast kadunud
common-why-gone-advice = Allikas eemaldas selle või nummerdas ümber. Peatükkide loendi värskendamine leiab selle tavaliselt uue numbri all üles.
common-why-source = Allikal on probleem
common-why-source-advice = Proovi hiljem uuesti või vii teos teise allikasse.
common-said-uninstalled = Selle laiendus pole enam paigaldatud. Paigalda see sirvimise lehel uuesti või vii teos teise allikasse.
common-said-slow = Sait ei vastanud piisavalt kiiresti.
common-said-busy = Sait palub pausi: lühikese aja jooksul oli liiga palju külastusi.
common-said-blocked = Sait lükkas külastuse tagasi, sageli robotite kontrollimiseks.
common-said-login = Sait nõuab sisselogimist. Seda saab teha allika seadetes.
common-said-gone = Saidil seda enam pole.
common-said-broken = Saidil endal on praegu rike.
common-said-unreachable = Saiti ei leita või sellega ei saa ühendust. See võib olla maas või kolinud.
common-said-empty = Allikas ei paku sellele teosele ühtegi peatükki.
common-said-changed = Sait on muutunud ja laiendus ei oska seda lugeda. Tavaliselt aitab laienduse uuendamine.
common-said-unclear = Allikas läks midagi valesti.
common-said-details = Tehnilised üksikasjad

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = Uued peatükid

## Texts for scripts

js-common-ok = OK
js-common-cancel = Loobu
js-common-failed = See ei õnnestunud. Palun proovi uuesti.
js-common-pin-wrong = See PIN pole õige.
js-common-pin-too-many = Liiga palju valesid katseid. Palun oota mõni minut.
# Under a search field: the searches made before on this device.
js-common-recent = Hiljutised otsingud
js-common-recent-clear = Tühjenda
js-common-recent-remove = Eemalda hiljutistest otsingutest: { $search }

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = Sinu mangakogu

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = Logi sisse
common-login-user = Nimi
common-login-password = Parool
common-login-button = Logi sisse
common-login-wrong = Nimi ja parool ei klapi.
common-login-resting = { $minutes ->
    [one] Liiga palju katseid. Proovi uuesti { $minutes } minuti pärast.
   *[other] Liiga palju katseid. Proovi uuesti { $minutes } minuti pärast.
}
# The form was sent from another site.
common-login-elsewhere = Logi sisse Mangarove'i enda lehel.
common-login-failed = Sisselogimine ei õnnestunud: server ei saanud seanssi salvestada. Vaata selle logi.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = Logi esmalt sisse.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = Logi sisse: { $provider }
common-login-oidc-down = { $provider } ei vastanud, seega selle kaudu sisse logida praegu ei saa. Proovi hiljem uuesti.
common-login-oidc-refused = { $provider } ei lasknud sind sisse või sisselogimine katkestati.
common-login-oidc-stale = See sisselogimine alustati mujal või liiga ammu. Alusta siin uuesti.
common-login-oidc-token = { $provider } vastas, kuid vastus ei olnud korras. Serveri logi ütleb, miks.
common-login-oidc-group = Oled seal sisse logitud, aga mitte grupis, mis tohib Mangarove'i kasutada.
# On the login page after signing out.
common-login-signed-out = Oled välja logitud.
common-updates-fresh = { $count ->
    [one] Ühel teosel on uusi peatükke
   *[other] { $count } teosel on uusi peatükke
}
common-find = Otsi kõigest
common-find-what = Teosed, lehed ja seaded
js-common-find-sources = Otsi kõigist allikatest: „{ $text }“
