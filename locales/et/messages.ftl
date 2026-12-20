# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove on ühendatud. Uued peatükid ilmuvad sellesse vestlusesse.
message-telegram-test = Mangarove jõuab sinuni siin. Uued peatükid ilmuvad sellesse vestlusesse.
# The first line of a message about new chapters.
message-telegram-heading = Uued peatükid
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count } peatükki, { $first } kuni { $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = ja veel { $count } teost: { $link }
message-telegram-updates = Uuendused
message-telegram-private = { $count ->
    [one] { $count } uus peatükk privaatsetes kategooriates
   *[other] { $count } uut peatükki privaatsetes kategooriates
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (pole salvestatud)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
    [one] { $count } uus peatükk
   *[other] { $count } uut peatükki
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = Uued peatükid
message-push-test = Teavitused töötavad selles seadmes.
# New chapters of titles that are only counted.
message-push-private = Privaatsetes kategooriates
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } ja { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } ja veel { $count }

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = Uued peatükid
message-event-download-failed = Allalaadimine ebaõnnestus
message-event-downloads-finished = Allalaadimised lõpetatud
message-event-check-finished = Uute peatükkide kontroll lõppes
message-event-failing = Teos või allikas ebaõnnestub korduvalt
message-event-read-to-end = Teos loeti lõpuni
message-event-test = Test
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove: { $event }
# The first line of a call.
message-event-test-summary = Mangarove jõuab selle aadressini.
message-event-check-done = { $titles ->
    [one] Uute peatükkide kontroll lõppes: { $titles } teos, { $failed } ei õnnestunud kontrollida
   *[other] Uute peatükkide kontroll lõppes: { $titles } teost, { $failed } ei õnnestunud kontrollida
}
message-event-titles-failing = Neid teoseid ei õnnestunud kontrollida
message-event-downloads-failed = { $count ->
    [one] Allalaadimine ebaõnnestus
   *[other] { $count } allalaadimist ebaõnnestus
}
# A title with some of its new chapters.
message-webhook-title = { $title }: { $chapters }
message-webhook-title-more = { $title }: { $chapters } ja veel { $count }
message-webhook-private = { $count } privaatsetes kategooriates

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = Allikas { $source } ebaõnnestub korduvalt: { $why }
message-source-no-answer = Vastust ei tulnud { $seconds } s jooksul

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = Ketas on peaaegu täis: vaba on { $free }.
message-limit-reached = Mangarove'i allalaaditud peatükkide piirang ({ $limit }) on täis.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } ei vastanud: { $why }
message-scanner-key-refused = { $server } ei võtnud API võtit vastu
message-scanner-status = { $server } vastas olekukoodiga { $status }
message-scanner-unexpected = { $server } ei vastanud ootuspäraselt
message-scanner-unexpected-because = { $server } ei vastanud ootuspäraselt: { $why }
message-scanner-no-library = { $server } ei leia selliste nimedega kogu
