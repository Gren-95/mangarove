# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = Automaatika
automation-intro = Hoitakse serveris, kõigi seadmete jaoks: mida see ise teeb.
# The two choices of many settings here.
automation-off = Väljas
automation-on = Sees
# Opens the longer explanation under a setting.
automation-more = Lähemalt

## Downloads

automation-downloads = Allalaadimised
automation-ahead = Lugemise ajal hoia järgmised peatükid alla laaditud
automation-ahead-help = Töötab sinu kogus olevate teoste puhul.
automation-clean = Kustuta need peatükid pärast lugemist
automation-keep = Hoia alles
automation-delete = Kustuta
automation-clean-help = Peatükke, mille laadisid ise alla või lisasid järjehoidjatesse, ei kustutata kunagi.
automation-download-new = Laadi uued peatükid alla enne neist teatamist
automation-download-new-help = Uued peatükid jaotises Uued peatükid valitud kategooriates või kogu kogus. Teade ootab neid kuni pool tundi ja ütleb siis, millised jäid salvestamata. Pärast lugemist koristamine hõlmab ka neid.
automation-new-most = Ühe teose uusi peatükke kontrolli kohta kõige rohkem
automation-new-most-help = Et äsja üle viidud teos ei laadiks alla sadu peatükke.
automation-limit = Peatükke, mida Mangarove ise alla laaditult hoiab, kõige rohkem
automation-no-limit = Piiranguta
automation-at-limit = Kui see täis saab
automation-at-limit-stop = Peatu ja teata sellest
automation-at-limit-oldest = Eemalda vanimad loetud
automation-at-limit-help = Arvesse lähevad ja eemaldatakse ainult tema enda allalaadimised. Kui ketas on peaaegu täis, peatub ta igal juhul, kui ta ketast näeb (DOWNLOADS_DIR).

## Chapters

automation-chapters = Peatükid
automation-notes = Jäta peatükkide vahelised märkused välja
automation-notes-only = Ainult märkused
automation-notes-all = Kõik need
automation-notes-help = Peatükid nagu 45.5 ja peatükk 0 on sageli vaid märkus: paus, viivitus, eelvaade. Kui hilisem peatükk on ilmunud või teos on lõpetatud, ei loeta neid enam lugemata peatükkideks ja edasi lugedes jäetakse need vahele. Ainult märkused jätab välja lühikesed ja nii nimetatud peatükid ning hoiab kõrvallood alles. Midagi ei märgita loetuks ja iga teos võib need alles hoida.

## Sources

automation-sources = Allikad
automation-source-checks = Küsi igalt allikalt, kas see veel vastab
# How often sources are asked.
automation-every-hours = { $count ->
    [one] Iga tund
   *[other] Iga { $count } tunni järel
}
automation-daily = Iga päev
automation-source-checks-help = Üks allikas korraga, populaarsete loendi esimese lehekülje kohta. Tulemus on näha täpina iga allika kõrval.

## Other sites

automation-other-sites = Teised saidid
automation-anilist = Rohkem teavet teoste kohta AniListist
automation-anilist-help = Näitab AniListi hindeid, arvustusi ja foorumilõimi ning sinna seotud teose puhul selle teisi nimesid, üksikasju ja seotud teoseid. Teised nimed aitavad ka leida teost teistest allikatest ja sinu kogus topelt olevaid teoseid. Kui otsid teost sealt, saadetakse selle nimi AniListile, teisele ettevõttele; pärast seda ainult selle AniListi number. Kontot pole vaja.
automation-mangaupdates = Uusimad peatükid ja grupid MangaUpdatesist
automation-mangaupdates-help = Näitab teose lehel uusimat peatükki, mida MangaUpdates teab, nii et näed, kui sinu allikas maha jääb, ja millised grupid seda tõlgivad. Kui otsid teost sealt, saadetakse selle nimi MangaUpdatesile, teisele ettevõttele; pärast seda ainult selle MangaUpdatesi number, iga paari päeva tagant. Kontot pole vaja.

## Komga and Kavita

automation-scanners = Komga ja Kavita
automation-scan-after = Skanni pärast allalaadimisi
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = Kui Komga või Kavita loeb samuti Suwayomi allalaadimisi, saab Mangarove paluda tal skannida kohe, kui peatükid on alla laaditud või kustutatud. Seadista see serveris: { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = skannib pärast järgmisi allalaadimisi.
# $ago is a time such as "3 min ago".
automation-scan-last = viimane skannimine telliti { $ago }.
automation-scan-now = Skanni kohe
automation-read-sync = Märgi peatükid ka seal loetuks
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = midagi pole veel saadetud.
automation-read-sync-last = viimati saadetud { $ago }.
automation-read-sync-waiting = { $count ->
    [one] { $count } peatükk ootab.
   *[other] { $count } peatükki ootab.
}
automation-read-sync-help = Mangarove'is loetud peatükk märgitakse loetuks ka Komgas ja Kavitas. Need leitakse failide järgi, seega lähevad arvesse ainult CBZ-na alla laaditud peatükid. Peatükk, mida server veel ei näita, ootab selle järgmist skannimist, kõige rohkem nädala, ja serveri eemaloleku ajal ei lähe midagi kaduma. Komgas või Kavitas lugemine Mangarove'i ei muuda.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = äsja
automation-ago-minutes = { $count } min eest
automation-ago-hours = { $count } h eest
automation-ago-days = { $count } päeva eest

## New chapters: messages and notifications

automation-new-chapters = Uued peatükid
automation-notify = Teata mulle uutest peatükkidest
automation-notify-help = Teavitustena allpool sisse lülitatud seadmetes ja Telegramis, kui see on ühendatud. Üks teade kontrolli kohta, kui peatükid tõesti avanevad.
automation-categories = Ainult nende kategooriate jaoks
automation-categories-help = Ära märgi ühtegi, et kuulda kogu kogust.
automation-quiet = Ära sega
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = Kell
automation-quiet-to = kuni
automation-quiet-help = Teated ootavad seni ja vahepeal tulnud peatükid saabuvad ühes teates. Kellaajad on serveri omad.
automation-private = Privaatsed kategooriad
automation-private-count = Ainult loenda
automation-private-names = Nimeta teosed
automation-private-help = Nimedeta ütleb teade „1 uus peatükk privaatsetes kategooriates”.
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = Teadete keel
automation-language-default = Vaikimisi (English)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (pooleli)
automation-language-help = Telegrami, seadmete teavituste ja webhookide jaoks, mis lähevad välja ilma seadmeta, millelt keelt võtta.

## Notifications on this device

automation-push = Teavitused selles seadmes
automation-push-no-key = Server ei suutnud teavituste jaoks oma võtit luua. Selle logi ütleb, miks.
automation-push-looking = Otsin…
automation-push-switch-on = Lülita sisse
automation-push-test = Saada testteavitus
automation-push-help = Uued peatükid, nagu ülal seatud, ka siis, kui Mangarove on suletud. iPhone'is või iPadis lisa Mangarove kõigepealt avakuvale. Teavitused liiguvad sinu brauseri tootja (Google, Mozilla, Apple või Microsoft) tõuketeenuse kaudu, kuid ei sisalda pealkirju: kui teavitus saabub, küsib rakendus Mangarove'ilt, mis on uut.
automation-push-devices = Seadmed
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , lisatud { $day }
automation-push-some-time = millalgi
automation-push-remove = Eemalda
automation-push-remove-label = Eemalda { $device }
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $browser }, { $system }
automation-push-device-unknown = Brauser
automation-push-unknown = Selle brauseri tõuketeenus pole Mangarove'ile tuttav
automation-push-not-on = See seade pole sisse lülitatud

## Telegram

automation-telegram-refused = Telegram keeldus viimasest teatest lõplikult: { $why }. Bot võib olla blokeeritud või selle token asendatud.
automation-telegram-test = Saada testteade
automation-telegram-unset = Uute peatükkide teadete saamiseks määra serveris TELEGRAM_BOT_TOKEN ja TELEGRAM_CHAT_ID.
automation-telegram-server = Määratud serveris TELEGRAM_BOT_TOKEN ja TELEGRAM_CHAT_ID abil, seega siin seda muuta ei saa.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = Ühendatud: { $bot } saadab teateid. Saaja: { $chat }.
automation-telegram-token-end = Token, mis lõpeb …{ $end }
automation-telegram-disconnect = Katkesta ühendus
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = Loo bot: ava Telegramis { $botfather }, saada { $command } ning vali nimi ja kasutajanimi, mis lõpeb sõnaga bot. See vastab tokeniga.
automation-telegram-step-token = Kleebi token siia. See jääb serverisse ja näidatakse ainult selle nelja viimast märki.
automation-telegram-token-label = Boti token
automation-telegram-check = Kontrolli
# $open is a button that opens the bot.
automation-telegram-step-start = Ava bot ja vajuta Start: { $open }
automation-telegram-open = Ava @{ $bot }
automation-telegram-group = Grupi jaoks lisa bot gruppi ja saada seal { $code }. Kood töötab ühe korra, kümme minutit.
automation-telegram-waiting = Ootan, et vajutaksid Start…
automation-telegram-chat-example = Vestluse ID, näiteks 123456789
automation-telegram-chat-label = Vestluse ID
automation-telegram-connect = Ühenda
# Why a bot could not be connected.
automation-telegram-on-server = Telegram on serveris seadistatud
automation-telegram-not-token = See ei näe välja nagu boti token. Selles on koolon, näiteks 123456:ABC-DEF…
automation-telegram-token-refused = Telegram ei võtnud seda tokenit vastu. Kopeeri see uuesti @BotFatherilt.
automation-telegram-webhook = See bot annab oma teated üle teisele programmile (webhook), seega Mangarove ei näe koodi. Sisesta selle asemel vestluse ID.
automation-telegram-other-reader = Teine programm loeb selle boti teateid, seega Mangarove ei näe koodi. Sisesta selle asemel vestluse ID.
automation-telegram-expired = Kood aegus. Alusta uuesti.
automation-telegram-not-chat = Vestluse ID on number, näiteks 123456789 või -1001234567890, või kanali nimi, näiteks @mychannel
automation-telegram-token-first = Kleebi kõigepealt boti token
# $why is Telegram's answer.
automation-telegram-no-welcome = Tervitussõnum ei jõudnud kohale: { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = sinu vestlus

## Webhooks

automation-webhooks = Webhookid
automation-webhooks-intro = Mangarove pöördub nende aadresside poole, kui midagi juhtub: Home Assistanti, ntfy, Discordi, n8n ja teiste jaoks. Iga pöördumine allkirjastatakse webhooki salavõtmega; kuidas seda kontrollida, näitab Mangarove'i repositooriumis fail docs/automation.md. Privaatsete kategooriate teoseid ainult loendatakse, nagu teadetes.
automation-webhook-test = Testi
automation-webhook-copy-title = Kopeeri salavõti, mis selle pöördumisi allkirjastab
automation-webhook-copy = Kopeeri salavõti
automation-webhook-remove-label = Eemalda webhook
automation-webhook-remove = Eemalda
automation-webhook-local = Selles masinas või sinu enda võrgus: kontrolli, et see on aadress, mida mõtled.
automation-webhook-switch-on = Lülita sisse
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = Ebaõnnestub alates: { $since }. Seda proovitakse veel mõned korrad ja kolme päeva pärast lülitatakse välja.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $day }. { $mon } { $time } UTC
automation-webhook-address = Aadress
# The kind of message a webhook gets.
automation-webhook-form = Vorm
automation-webhook-json = JSON (Home Assistant, n8n ja teised)
# Which events call the webhook.
automation-webhook-when = Millal
automation-webhook-categories = Ainult teosed kategooriates
automation-webhook-categories-help = Ära märgi ühtegi, et hõlmata kogu kogu.
automation-webhook-add = Lisa webhook
automation-webhook-choose-event = Vali vähemalt üks sündmus
automation-webhook-most = Kõige rohkem { $count } webhooki
automation-webhook-none = Sellist webhooki pole
automation-webhook-not-address = Kasuta aadressi, mis algab http:// või https://
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = Lülitati välja pärast kolm päeva kestnud ebaõnnestumisi: { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = 10 sekundi jooksul vastust ei tulnud
automation-webhook-redirect = { $status }: ümbersuunamist teisele aadressile ei järgitud
automation-webhook-status = vastuvõtja vastas { $status }

## Scripts on the Automation settings

js-automation-failed = See ei õnnestunud. Palun proovi uuesti.
js-automation-saved = Salvestatud
js-automation-sent-telegram = Saadetud. Vaata Telegrami.
js-automation-push-ios = iPhone'is või iPadis lisa Mangarove avakuvale ja lülita teavitused seal sisse.
js-automation-push-none = See brauser ei saa teavitusi vastu võtta.
js-automation-push-blocked = Teavitused on sellel saidil blokeeritud. Luba need brauseri selle saidi seadetes ja tule siis tagasi.
js-automation-push-switch-off = Lülita välja
js-automation-push-switch-on = Lülita sisse
js-automation-push-on = Selles seadmes sees.
js-automation-push-off = Selles seadmes väljas.
# $why is what went wrong.
js-automation-failed-because = See ei õnnestunud: { $why }
js-automation-push-sent = Saadetud. See peaks kohe ilmuma.
# On the button after copying a secret.
js-automation-copied = Kopeeritud
js-automation-webhook-remove = Kas eemaldada see webhook?
js-automation-webhook-remove-yes = Eemalda
js-automation-webhook-sent = Saadetud. Vastuvõtja vastas.
js-automation-webhook-failed = See ei jõudnud kohale: { $why }
js-automation-telegram-stop = Kas lõpetada teadete saatmine Telegrami? Bot ise jääb nii, nagu on.
js-automation-telegram-stop-yes = Lõpeta

## Favourites

automation-favourites-heading = Lemmikud
automation-favourites = Lemmikud
automation-favourites-help = Täht teostel, mis sulle kõige rohkem meeldivad, nende jaoks rida ja filter kogus ning oma lehekülg. Teosed jäävad oma kategooriatesse.
automation-favourite-ahead = Lemmikute jaoks alla laaditud peatükid
automation-favourite-ahead-same = Nagu teistel
automation-favourite-ahead-help = Lemmikutele ülaltoodud arvu asemel, et teosed, mida sa kõige rohkem jälgid, oleksid alati valmis.
automation-favourites-only = Ainult lemmikutest
automation-favourites-only-help = Teated ja teavitused räägivad ainult lemmikute uutest peatükkidest valitud kategooriates.
