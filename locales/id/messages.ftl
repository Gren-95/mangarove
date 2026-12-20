# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove sudah terhubung. Bab baru akan dicantumkan di chat ini.
message-telegram-test = Mangarove bisa menghubungimu di sini. Bab baru akan dicantumkan di chat ini.
# The first line of a message about new chapters.
message-telegram-heading = Bab baru
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count } bab, { $first } sampai { $last }
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = dan { $count } judul lainnya: { $link }
message-telegram-updates = Pembaruan
message-telegram-private = { $count ->
   *[other] { $count } bab baru di kategori privat
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (tidak tersimpan)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
   *[other] { $count } bab baru
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = Bab baru
message-push-test = Notifikasi berfungsi di perangkat ini.
# New chapters of titles that are only counted.
message-push-private = Di kategori privat
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles } dan { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } dan { $count } lainnya

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = Bab baru
message-event-download-failed = Unduhan gagal
message-event-downloads-finished = Unduhan selesai
message-event-check-finished = Pengecekan bab baru selesai
message-event-failing = Judul atau sumber terus gagal
message-event-read-to-end = Judul selesai dibaca sampai akhir
message-event-test = Tes
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove: { $event }
# The first line of a call.
message-event-test-summary = Mangarove bisa menghubungi alamat ini.
message-event-check-done = { $titles ->
   *[other] Pengecekan bab baru selesai: { $titles } judul, { $failed } tidak bisa dicek
}
message-event-titles-failing = Judul-judul ini tidak bisa dicek
message-event-downloads-failed = { $count ->
    [1] Unduhan gagal
   *[other] { $count } unduhan gagal
}
# A title with some of its new chapters.
message-webhook-title = { $title }: { $chapters }
message-webhook-title-more = { $title }: { $chapters } dan { $count } lainnya
message-webhook-private = { $count } di kategori privat

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = Sumber { $source } terus gagal: { $why }
message-source-no-answer = Tidak ada jawaban dalam { $seconds } dtk

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = Disk hampir penuh: sisa { $free }.
message-limit-reached = Batas { $limit } bab yang diunduh oleh Mangarove sudah tercapai.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server } tidak merespons: { $why }
message-scanner-key-refused = { $server } tidak menerima kunci API
message-scanner-status = { $server } merespons dengan status { $status }
message-scanner-unexpected = { $server } tidak merespons seperti yang diharapkan
message-scanner-unexpected-because = { $server } tidak merespons seperti yang diharapkan: { $why }
message-scanner-no-library = { $server } tidak punya pustaka dengan nama itu
