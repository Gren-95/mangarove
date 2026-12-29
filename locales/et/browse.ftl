# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = Sirvi
# The label of the search buttons, for screen readers.
browse-search = Otsi
browse-back = Tagasi
# The button that opens the page of installed sources.
browse-manage = Halda allikaid
browse-manage-hint = Lisa allikaid, lülita neid sisse ja välja, muuda nende seadeid või eemalda neid
browse-search-all = Otsi kõigist allikatest
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = Uusimad teosed
browse-latest-hint = Mida sinu allikad viimati lisasid või uuendasid
browse-latest-none = Ükski sinu allikas ei näita uusimaid teoseid või ükski ei vasta praegu.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = Peida täiskasvanute omad
browse-hide-mature-hint = Jäta välja ainult täiskasvanutele mõeldud allikad
browse-hide-source = Jäta { $source } uusimatest teostest välja
browse-saved = Salvestatud otsingud
browse-no-sources = Allikaid veel pole
browse-no-sources-text = Allikad on saidid, kust teosed pärinevad. Iga allikas tuleb laienduses ja laiendused tulevad repositooriumist.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
    [one] { $count } allikas ei vasta
   *[other] { $count } allikat ei vasta
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = Igaühelt neist küsitakse aeg-ajalt, kas see veel vastab.
browse-only-answering = Ainult need, mis vastavad
browse-checking = Kontrollin…
browse-check-now = Kontrolli kohe
# While a search through every source runs; the page counts up as they answer.
browse-searching = Otsin { $count } allikast

## Source updates, at the top of Browse

browse-up-to-date = Allikad on ajakohased.
browse-updates = { $count ->
    [one] { $count } allika uuendus
   *[other] { $count } allika uuendust
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = Viimati vaadatud: { $when }.
browse-not-looked = Uuendusi pole pärast Mangarove'i käivitamist vaadatud.
browse-look-hint = Küsi laienduste poodidelt uusi versioone
browse-look-now = Vaata kohe
browse-update-all = Uuenda kõik
# The state of one source update.
browse-update-waiting = Ootel
browse-update-running = Uuendan…
browse-update-failed = Ebaõnnestus
browse-try-again = Proovi uuesti
browse-update-available = Uuendus saadaval
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi oli selle allikaga hõivatud; proovi hiljem uuesti
browse-obsolete = { $count ->
    [one] { $count } laiendus ei saa enam uuendusi
   *[other] { $count } laiendust ei saa enam uuendusi
}
browse-obsolete-text = Kui nende saidid muutuvad, lähevad need jäädavalt katki. Vii nende teosed teise allikasse.
browse-move-all = Vii kõik üle
browse-move = Vii üle
browse-obsolete-unused = Ükski sinu kogu teos ei kasuta seda.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = Vasted
browse-exact = Täpsed vasted
browse-all-results = Kõik tulemused
browse-in-library = Sinu kogus
browse-show = Näita
browse-show-all = Kõik
browse-show-owned = Kogus
browse-show-not-owned = Pole kogus
browse-elsewhere = Sinu kogus teisest allikast
browse-hide = Peida sirvimisel
browse-hide-title = Peida { $title } sirvimisel
browse-hide-dupes = Peida korduvad
browse-hide-dupes-hint = Jäta välja teosed, mis sul on teisest allikast
browse-show-hidden = Näita peidetuid
# Under a title found under another of its names.
browse-other-name = Teine nimi, ütleb AniList
browse-saved-remove = Eemalda salvestatud otsing { $name }
browse-remove = Eemalda

## One source

browse-check = Kontrolli
browse-check-hint = Küsi sellelt allikalt kohe, kas see vastab
browse-move-source = Vii kõik teosed üle
browse-move-source-hint = Vii kõik sinu kogu teosed sellest allikast teistesse
# For screen readers: the tabs Popular and Latest.
browse-lists = Loendid
browse-popular = Populaarsed
browse-latest = Uusimad
browse-search-source = Otsi allikast { $source }
browse-filters = Filtrid
browse-filters-count = Filtrid ({ $count })
browse-save-search = Salvesta otsing
browse-save-search-hint = Hoia see otsing koos filtritega nime all alles, kõigi seadmete jaoks
# $filters are the names of the filters, as the source calls them.
browse-lost = Sellel allikal pole enam mõnda salvestatud otsingu filtrit, seega jäeti need välja: { $filters }.
browse-asking = Küsin allikalt { $source } teoseid
browse-no-exact-page = Sellel leheküljel pole täpset vastet. Ligikaudseid tulemusi on jaotises Kõik tulemused: { $count }.
browse-nothing = Midagi ei leitud. Proovi vähemate sõnadega.
browse-nothing-here = Sellel allikal pole siin midagi näidata.
# For screen readers: the links to other pages of results.
browse-pages = Leheküljed
browse-previous = Eelmine
browse-more = Veel teoseid
browse-next = Järgmine
browse-loading = Laadin
browse-clear = Tühjenda
browse-show-results = Näita tulemusi

## Sources: installed extensions, adding them, and repositories

sources-title = Allikad
sources-tab-installed = Paigaldatud
sources-add = Lisa allikaid
sources-repos = Repositooriumid
sources-browse = Sirvi
sources-settings = Seaded
sources-remove = Eemalda
sources-cancel = Loobu
sources-no-extensions = Laiendusi pole veel paigaldatud. Allikad tulevad laiendustes.
sources-installed-text = Iga laiendus sisaldab ühte või mitut allikat. Välja lülitatud allikas jääb paigaldatuks, kuid kaob sirvimisest.
sources-titles = { $count ->
    [0] Sinu kogus pole teoseid
    [one] { $count } teos sinu kogus
   *[other] { $count } teost sinu kogus
}
# $repo is the name or address of a repository.
sources-from = Repositoorium: { $repo }
sources-obsolete = Ei saa enam uuendusi
# Opens the list of sources of one extension.
sources-own = { $count ->
    [one] Selle allikas
   *[other] { $count } allikat
}
sources-switch-on = Lülita sisse: { $source }
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] 0 teost
    [one] { $count } teos
   *[other] { $count } teost
}
sources-remove-warning = Laiendust { $extension } kasutab sinu kogus { $titles }. Ilma selleta ei saa need uusi peatükke ja alla laadimata peatükid ei avane. Vii need kõigepealt teise allikasse.
sources-move-first = Vii need kõigepealt üle
sources-remove-anyway = Eemalda siiski
sources-in-use = { $count ->
    [one] Sinu kogus kasutab seda { $count } teos. Vii see kõigepealt üle või eemalda siiski.
   *[other] Sinu kogus kasutab seda { $count } teost. Vii need kõigepealt üle või eemalda siiski.
}
sources-remove-failed = Seda ei eemaldatud. Suwayomi ütles: { $cause }
sources-failed = See ei õnnestunud. Suwayomi ütles: { $cause }

## Adding sources

sources-need-repo = Kõigepealt on vaja repositooriumi
sources-need-repo-text = Allikad tulevad laiendustes ja laiendused tulevad repositooriumidest: teiste inimeste hoitud loenditest. Lisa üks ja see, mida see pakub, ilmub siia.
sources-add-repo = Lisa repositoorium
sources-search = Otsi laiendusi
sources-language = Keel
sources-languages-in-use = Sinu kasutatavad keeled
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = Sinu kasutatavad keeled ({ $languages })
sources-all-languages = Kõik keeled
sources-found = { $count ->
    [one] { $count } laiendus
   *[other] { $count } laiendust
}
sources-found-left-out = { $count ->
    [one] { $count } laiendus
   *[other] { $count } laiendust
}. Sisuhoiatusega laiendusi jäeti välja: { $left }.
sources-hide-warned = Peida sisuhoiatused
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = Repositooriumid ei vastanud praegu, seega võib see loend olla vana. { $cause }
sources-look-timeout = 30 sekundi jooksul vastust ei tulnud
sources-nothing-offered = Repositooriumid ei paku veel midagi. Vaata hiljem uuesti või kontrolli nende aadresse jaotises Repositooriumid.
sources-nothing-fits = Midagi ei sobi. Proovi vähemate sõnadega või vali Kõik keeled.
sources-page = Lehekülg { $page }/{ $pages }
sources-warning = Sisuhoiatus
sources-warning-adults = Selle teosed on ainult täiskasvanutele
sources-warning-some-adults = Mõned selle teosed on ainult täiskasvanutele
# That an extension is installed.
sources-installed = Paigaldatud
sources-install = Paigalda
sources-install-failed = Paigaldamine ei õnnestunud. Suwayomi ütles: { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi ei paigaldanud seda. Selle repositooriumis ei pruugi seda enam olla: otsi uusi versioone ja proovi uuesti.
sources-install-unread = See paigaldati, kuid selle allikaid ei õnnestunud lugeda: { $cause }
sources-languages-question = Paigaldatud. Sellel on allikaid { $count } keeles. Milliseid soovid?
sources-languages-others = Ülejäänud jäävad paigaldatuks, kuid välja lülitatuks. Saad seda hiljem jaotises Paigaldatud muuta.
sources-switch-on-chosen = Lülita sisse
sources-browse-popular = Sirvi populaarseid
sources-open = Ava
sources-choose-language = Vali vähemalt üks keel.

## The settings of one source

sources-settings-text = Selle allika seaded, hoitakse Suwayomis. Iga muudatus salvestatakse kohe.
sources-no-settings = Sellel allikal pole seadeid.
sources-not-saved = Ei salvestatud. Suwayomi ütles: { $cause }

## Repositories

sources-repo-warning = Allikad tulevad laiendustes ja laiendused tulevad repositooriumidest. Laiendus on teiste inimeste kirjutatud kood ja see töötab serveris, kus on Suwayomi. Lisa ainult repositoorium, mida usaldad.
sources-repo-no-suggestions = Mangarove ei soovita ühtegi. Repositooriumi aadress lõpeb tavaliselt index.min.json.
sources-repo-before = Enne kui lisad
sources-repo-used = { $count ->
    [0] Ükski sinu laiendus pole sealt pärit
    [one] { $count } sinu laiendus on sealt pärit
   *[other] { $count } sinu laiendust on sealt pärit
}
sources-repo-remove-hint = Eemalda see repositoorium
sources-repo-what = Mis on repositoorium?
sources-repo-add-label = Lisa repositoorium selle aadressi järgi
sources-repo-add = Lisa
sources-repo-understood = Saan aru, et laiendused on teiste inimeste kood, mis töötab serveris.
sources-repo-not-address = See pole veebiaadress. Repositooriumi aadress algab https://
sources-repo-added-already = See repositoorium on juba lisatud.
sources-repo-unreadable = Suwayomi ei suutnud sellelt aadressilt repositooriumi lugeda. See ütles: { $cause }

## Names of the languages of extensions

sources-lang-many = Mitu keelt
sources-lang-en = Inglise
sources-lang-es = Hispaania
sources-lang-es-419 = Hispaania (Ladina-Ameerika)
sources-lang-fr = Prantsuse
sources-lang-de = Saksa
sources-lang-it = Itaalia
sources-lang-pt = Portugali
sources-lang-pt-br = Portugali (Brasiilia)
sources-lang-ru = Vene
sources-lang-uk = Ukraina
sources-lang-pl = Poola
sources-lang-tr = Türgi
sources-lang-ar = Araabia
sources-lang-ja = Jaapani
sources-lang-ko = Korea
sources-lang-zh = Hiina
sources-lang-zh-hans = Hiina (lihtsustatud)
sources-lang-zh-hant = Hiina (traditsiooniline)
sources-lang-id = Indoneesia
sources-lang-vi = Vietnami
sources-lang-th = Tai

## Moving one title to another source

moving-title = Vii teise allikasse
# $title is the title being moved.
moving-heading = Vii üle: { $title }
moving-text = Vali sama teos teisest allikast. Loetud peatükid, järjehoidjad ja kategooriad tulevad kaasa.
moving-look-for = Otsitav teos
# $names are other names of the title, from AniList.
moving-other-names = Kui see nimi midagi ei leia, otsitakse ka: { $names }.
moving-to-itself = Teost ei saa üle viia iseendasse
moving-no-chapters-short = Uues allikas pole peatükke
moving-confirm = Kas viia see teos üle?
# Above the old and the new title.
moving-from = Kust
moving-to = Kuhu
moving-not-installed = Allikas pole paigaldatud
moving-chapters = { $count } peatükki
moving-plan-read = Loetuks märgitavaid peatükke: { $count }. Vanas allikas loetud: { $read }.
moving-plan-started = Alustatud peatükke, mis säilitavad oma lehekülje: { $count }.
moving-plan-bookmarks = Kaasa tulevaid järjehoidjaid: { $count }.
moving-plan-leaves = Vana teos lahkub sinu kogust. Sellest juba alla laaditud peatükid jäävad serverisse.
moving-no-chapters = Uues allikas pole selle teose peatükke, seega ei saa seda sinna üle viia.
moving-use-in-list = Kasuta seda ülekandeloendis
moving-move = Vii teos üle

## Moving many titles at once

moving-many-title = Vii teosed üle
moving-many-heading = { $count ->
    [one] Vii { $count } teos teistesse allikatesse
   *[other] Vii { $count } teost teistesse allikatesse
}
moving-many-none = Pole teoseid, mida üle viia.
# $titles are the first five titles.
moving-titles-and-more = { $titles } ja veel { $count }
moving-sources-order = Otsi nendest allikatest, selles järjekorras
moving-sources-order-text = Iga teost otsitakse esimesest allikast; kui seda seal pole, siis järgmisest. Midagi ei viida üle enne, kui oled sellega nõus.
moving-source-up = Liiguta üles: { $source }
moving-source-down = Liiguta alla: { $source }
moving-look = Otsi neid
moving-list-title = Teoste ülekandmine
moving-list-empty = Midagi ei kanta üle. Vali kogus teosed ja vajuta Vii üle.
moving-list-count = { $count ->
    [one] { $count } teos.
   *[other] { $count } teost.
}
moving-list-looking = Otsin veel: { $count }.
moving-list-summary = Üle viidud: { $moved }, kontrollida: { $check }, ei leitud: { $missing }, ebaõnnestus: { $failed }, vahele jäetud: { $skipped }.
moving-accept-sure = Nõustu { $count } täpse vastega, mis säilitavad kõik peatükid
moving-clear = Tühjenda loend
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, { $chapters } peatükki, { $read } loetud
moving-looking = Otsin…
moving-did-not-move = Ei viidud üle: { $why }
moving-skipped = Vahele jäetud
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, { $chapters } peatükki
moving-candidate-author = { $source }, { $chapters } peatükki, { $author }
moving-similar = Sarnane nimi
moving-missing = { $count } peatükki puudu
moving-other-matches = { $count ->
    [one] { $count } muu vaste
   *[other] { $count } muud vastet
}
moving-moving = Viin üle…
moving-moved = Üle viidud
moving-no-match = Vastet pole
moving-accept = Nõustu
moving-choose-another = Vali teine
moving-by-hand = Otsi käsitsi
moving-skip = Jäta vahele
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = Ei leitud. { $errors }
moving-not-in-sources = Valitud allikates pole selle nimega teost
moving-gone = Teos on Suwayomist kadunud
moving-source-no-answer = { $source }: vastust pole

## Texts for scripts

js-browse-failed = See ei õnnestunud. Palun proovi uuesti.
js-browse-loading = Laadin veel teoseid
js-browse-the-end = Rohkem teoseid pole
js-browse-hidden = Sirvimisel peidetud. Teose üleviimisel on see ikka näha.
js-browse-source-hidden = Uusimatest teostest välja jäetud. Peidetute näitamine toob selle tagasi.
js-browse-searched = Otsitud { $done }/{ $total } allikast
js-browse-found-in = Leitud { $count }/{ $total } allikast
js-browse-no-exact = Täpset vastet pole
js-browse-nothing = Midagi ei leitud. Proovi vähemate sõnadega.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
    [one] { $count } ligikaudne tulemus on jaotises Kõik tulemused
   *[other] { $count } ligikaudset tulemust on jaotises Kõik tulemused
}
js-browse-no-answer = { $count } ei vastanud
js-browse-no-filters = Sellel allikal pole filtreid.
js-browse-filters-failed = Filtrid ei laadinud. Sulge see ja proovi uuesti.
js-browse-checking = Kontrollin…
js-browse-save-as = Salvesta see otsing nimega:
js-browse-save = Salvesta
js-browse-updating = Uuendan…
js-browse-installing = Paigaldan…
js-browse-installed = Paigaldatud
js-browse-try-again = Proovi uuesti
js-browse-choose-language = Vali vähemalt üks keel.
js-browse-remove-extension = Kas eemaldada { $name }?
js-browse-remove = Eemalda
js-browse-saving = Salvestan…
js-browse-saved = Salvestatud
js-browse-adding = Lisan…
js-browse-add = Lisa
js-browse-remove-repo = Kas eemaldada see repositoorium?
js-browse-remove-repo-used = { $count ->
    [one] Kas eemaldada see repositoorium? Sealt pärit laiendus jääb alles, kuid ei saa enam uuendusi.
   *[other] Kas eemaldada see repositoorium? Sealt pärit { $count } laiendust jäävad alles, kuid ei saa enam uuendusi.
}
js-browse-choose-source = Vali vähemalt üks allikas.
