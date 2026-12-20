# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = Tagasi
reader-chapters = Peatükid
reader-auto = Keri ise
# Tooltip; (s) is the key for it.
reader-auto-key = Keri ise (s)
reader-bookmark = Lisa peatükk järjehoidjatesse
# Tooltip of the bookmark button.
reader-bookmark-short = Järjehoidja
reader-keep = Hoia selles seadmes
reader-full = Täisekraan
# Tooltip; (f) is the key for it.
reader-full-key = Täisekraan (f)
reader-settings = Seaded
reader-previous = Eelmine peatükk
reader-next = Järgmine peatükk
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = Peatükid ja leheküljed
# Tooltip of the page count; (c) is the key for it.
reader-count-key = Peatükid (c)

## At the end of the last chapter

reader-end-finished = Lugesid selle teose läbi.
reader-end-latest = See oli viimane peatükk.

## Pages and chapters that did not load

reader-failed-page = Lehekülg, mis ei laadinud
reader-try-again = Proovi uuesti
reader-try-all-again = Proovi kõiki uuesti
reader-stuck = Järgmine peatükk ei laadinud.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = Kerib ise
reader-auto-stop = Peata kerimine
# Tooltips; the key is in brackets.
reader-auto-stop-key = Peata (s)
reader-slower = Aeglasemalt
reader-slower-key = Aeglasemalt (-)
reader-faster = Kiiremini
reader-faster-key = Kiiremini (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = Siin lugemine
reader-hint-bars = Puuduta lehekülge, et ribasid näidata või peita.
reader-hint-count = Puuduta lehekülgede loendurit, et peatükke näha.
reader-hint-gear = Hammasrattas on seaded ja peatükkide hoidmine selles seadmes.
reader-hints-done = Selge

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = Mine leheküljele, salvesta või jaga seda (g)
reader-page = Lehekülg
reader-close = Sulge
reader-go-to-page = Mine leheküljele
reader-go = Mine
reader-save-page = Salvesta see lehekülg
reader-share-page = Jaga seda lehekülge
reader-page-error = Lehekülge ei õnnestunud tuua. Palun proovi uuesti.

## Keyboard shortcuts, the list opened with ?

reader-keys = Kiirklahvid
reader-key-next = Järgmine peatükk
reader-key-previous = Eelmine peatükk
reader-key-turn = Lehekülgede režiimis: pööra lehte
reader-key-down = Keri alla
reader-key-zoom = Suurenda, vähenda, tagasi
reader-key-auto = Keri ise või peata
reader-key-speed = Ise kerimise ajal: kiiremini, aeglasemalt
reader-key-chapters = Peatükid
reader-key-page = Mine leheküljele
reader-key-full = Täisekraan
reader-key-bookmark = Lisa peatükk järjehoidjatesse
reader-key-back = Tagasi teose juurde
reader-key-list = See loend
reader-zoom-note = Suurendada saab ka kahe sõrmega, topeltpuudutusega või Ctrl-klahvi ja hiirerattaga.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = Grupp nimetamata
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = Ka grupilt
# Description of a page picture for screen readers.
reader-page-alt = Lehekülg { $page }, kokku { $total }
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = Peatükk { $first } puudub selles allikas.
reader-gap-many = Peatükid { $first } kuni { $last } puuduvad selles allikas.
reader-other-sources = Otsi teistest allikatest

## A chapter that did not open

reader-source-said = Allikas ütles: { $cause }
reader-update-offer = Sellele allikale on saadaval uuendus. See parandab selle sageli.
reader-update = Uuenda
reader-refresh = Värskenda peatükkide loendit
reader-open-title = Ava teos
reader-move = Vii teise allikasse
# Back to the title's page.
reader-title = Teos
reader-library = Mine kogusse
reader-skip = Jäta vahele, mine järgmisse peatükki
reader-refresh-on-title = Värskenda peatükkide loendit teose lehel

## Texts the reader's script fills in

js-reader-page-retrying = Lehekülg { $n } ei laadinud. Proovin uuesti…
js-reader-page-failed = Lehekülg { $n } ei laadinud
js-reader-page-loading = Laadin lehekülge { $n }…
js-reader-not-on-device = Järgmist peatükki pole selles seadmes.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }: lehekülg { $page }, kokku { $total }, peatükid
js-reader-count-pair = { $shown }: leheküljed { $first } ja { $second }, kokku { $total }, peatükid
js-reader-bookmarked = Lisatud järjehoidjatesse
js-reader-bookmark-removed = Järjehoidja eemaldatud
js-reader-failed = See ei õnnestunud. Palun proovi uuesti.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/min
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, lehekülg { $page }/{ $total }
js-reader-go-to-page = Mine leheküljele (1 kuni { $total })
