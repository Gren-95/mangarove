# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = Otomatisasi
automation-intro = Disimpan di server, untuk semua perangkat: apa yang dikerjakannya sendiri.
# The two choices of many settings here.
automation-off = Mati
automation-on = Nyala
# Opens the longer explanation under a setting.
automation-more = Selengkapnya

## Downloads

automation-downloads = Unduhan
automation-ahead = Saat membaca, unduh terus bab-bab berikutnya
automation-ahead-help = Berlaku untuk judul di pustaka kamu.
automation-clean = Hapus bab itu setelah dibaca
automation-keep = Simpan
automation-delete = Hapus
automation-clean-help = Bab yang kamu unduh sendiri atau markahi tidak pernah dihapus.
automation-download-new = Unduh bab baru sebelum memberi tahu
automation-download-new-help = Bab baru di kategori yang dipilih di Bab baru, atau di seluruh pustaka. Pesan menunggu hingga setengah jam, lalu menyebutkan mana yang tidak tersimpan. Bab ini juga ikut dihapus setelah dibaca.
automation-new-most = Maksimal bab baru per judul, setiap pengecekan
automation-new-most-help = Supaya judul yang baru dipindahkan tidak mengunduh ratusan bab.
automation-limit = Maksimal bab yang disimpan Mangarove dari unduhannya sendiri
automation-no-limit = Tanpa batas
automation-at-limit = Saat batas tercapai
automation-at-limit-stop = Berhenti dan beri tahu
automation-at-limit-oldest = Hapus yang paling lama sudah dibaca
automation-at-limit-help = Hanya unduhannya sendiri yang dihitung dan dihapus. Saat disk hampir penuh, ia tetap berhenti, kalau bisa melihat disk-nya (DOWNLOADS_DIR).

## Chapters

automation-chapters = Bab
automation-notes = Abaikan catatan di antara bab
automation-notes-only = Hanya catatan
automation-notes-all = Semuanya
automation-notes-help = Bab seperti 45.5, dan bab 0, sering kali hanya catatan: jeda, penundaan, cuplikan. Begitu bab berikutnya terbit, atau judulnya tamat, bab itu tidak lagi dihitung belum dibaca dan dilewati saat lanjut membaca. Hanya catatan mengabaikan yang pendek dan yang dinamai sebagai catatan, dan tetap menyimpan cerita sampingan. Tidak ada yang ditandai sudah dibaca, dan setiap judul bisa tetap menampilkannya.

## Sources

automation-sources = Sumber
automation-source-checks = Tanyakan ke setiap sumber apakah masih merespons
# How often sources are asked.
automation-every-hours = { $count ->
    [1] Setiap jam
   *[other] Setiap { $count } jam
}
automation-daily = Setiap hari
automation-source-checks-help = Satu sumber setiap kali, untuk halaman pertama daftar populernya. Hasilnya tampil sebagai titik di sebelah setiap sumber.

## Other sites

automation-other-sites = Situs lain
automation-anilist = Info lebih tentang judul dari AniList
automation-anilist-help = Menampilkan skor, ulasan, dan utas forum dari AniList, dan untuk judul yang tertaut di sana juga nama lain, detail, dan judul terkait. Nama lain juga membantu menemukan judul di sumber lain dan judul yang ada dua kali di pustaka kamu. Saat kamu mencari judul di sana, namanya dikirim ke AniList, perusahaan lain; setelah itu hanya nomor AniList-nya. Tidak perlu akun.
automation-mangaupdates = Bab terbaru dan grup dari MangaUpdates
automation-mangaupdates-help = Menampilkan di halaman judul bab terbaru yang diketahui MangaUpdates, jadi kamu tahu kapan sumbermu tertinggal, dan grup mana yang menerjemahkannya. Saat kamu mencari judul di sana, namanya dikirim ke MangaUpdates, perusahaan lain; setelah itu hanya nomor MangaUpdates-nya, setiap beberapa hari. Tidak perlu akun.

## Komga and Kavita

automation-scanners = Komga dan Kavita
automation-scan-after = Pindai setelah unduhan
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = Kalau Komga atau Kavita juga membaca unduhan Suwayomi, Mangarove bisa memintanya memindai begitu bab diunduh atau dihapus. Atur di server: { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = memindai setelah unduhan berikutnya.
# $ago is a time such as "3 min ago".
automation-scan-last = pemindaian terakhir diminta { $ago }.
automation-scan-now = Pindai sekarang
automation-read-sync = Tandai bab sudah dibaca di sana juga
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = belum ada yang dikirim.
automation-read-sync-last = terakhir dikirim { $ago }.
automation-read-sync-waiting = { $count ->
   *[other] { $count } bab menunggu.
}
automation-read-sync-help = Bab yang kamu baca di Mangarove juga ditandai sudah dibaca di Komga dan Kavita. Bab dicocokkan lewat file-nya, jadi hanya bab yang diunduh sebagai CBZ yang dihitung. Bab yang belum terlihat di server menunggu pemindaian berikutnya, paling lama seminggu, dan tidak ada yang hilang saat server sedang tidak aktif. Membaca di Komga atau Kavita tidak mengubah Mangarove.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = baru saja
automation-ago-minutes = { $count } mnt lalu
automation-ago-hours = { $count } jam lalu
automation-ago-days = { $count } hari lalu

## New chapters: messages and notifications

automation-new-chapters = Bab baru
automation-notify = Beri tahu saya soal bab baru
automation-notify-help = Sebagai notifikasi di perangkat yang dinyalakan di bawah, dan di Telegram kalau sudah terhubung. Satu pesan per pengecekan, begitu bab benar-benar bisa dibuka.
automation-categories = Hanya untuk kategori ini
automation-categories-help = Jangan centang apa pun untuk seluruh pustaka.
automation-quiet = Jangan ganggu
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = Dari
automation-quiet-to = sampai
automation-quiet-help = Pesan menunggu sampai waktu itu, dan bab yang masuk selama itu datang dalam satu pesan. Waktunya mengikuti server.
automation-private = Kategori privat
automation-private-count = Hanya hitung
automation-private-names = Sebutkan judulnya
automation-private-help = Tanpa nama, pesannya berbunyi "1 bab baru di kategori privat".
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = Bahasa pesan
automation-language-default = Bawaan (English)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (belum selesai)
automation-language-help = Untuk Telegram, notifikasi di perangkat, dan webhook, yang dikirim tanpa perangkat untuk diambil bahasanya.

## Notifications on this device

automation-push = Notifikasi di perangkat ini
automation-push-no-key = Server tidak bisa membuat kunci untuk notifikasi. Alasannya ada di log-nya.
automation-push-looking = Mencari…
automation-push-switch-on = Nyalakan
automation-push-test = Kirim notifikasi tes
automation-push-help = Bab baru, sesuai pengaturan di atas, juga saat Mangarove ditutup. Di iPhone atau iPad, tambahkan Mangarove ke layar utama dulu. Notifikasi lewat layanan push pembuat browser kamu (Google, Mozilla, Apple, atau Microsoft), tapi tidak membawa judul: saat notifikasi tiba, aplikasi menanyakan ke Mangarove apa yang baru.
automation-push-devices = Perangkat
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , sejak { $day }
automation-push-some-time = beberapa waktu
automation-push-remove = Hapus
automation-push-remove-label = Hapus { $device }
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $browser } di { $system }
automation-push-device-unknown = Sebuah browser
automation-push-unknown = Layanan push browser ini tidak dikenal Mangarove
automation-push-not-on = Perangkat ini belum dinyalakan

## Telegram

automation-telegram-refused = Telegram menolak pesan terakhir secara permanen: { $why }. Bot-nya mungkin diblokir, atau tokennya diganti.
automation-telegram-test = Kirim pesan tes
automation-telegram-unset = Atur TELEGRAM_BOT_TOKEN dan TELEGRAM_CHAT_ID di server untuk menerima pesan soal bab baru.
automation-telegram-server = Diatur di server dengan TELEGRAM_BOT_TOKEN dan TELEGRAM_CHAT_ID, jadi tidak bisa diubah di sini.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = Terhubung: { $bot } mengirim pesan ke { $chat }.
automation-telegram-token-end = Token berakhiran …{ $end }
automation-telegram-disconnect = Putuskan
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = Buat bot: di Telegram, buka { $botfather }, kirim { $command }, lalu pilih nama dan nama pengguna yang berakhiran bot. Ia akan membalas dengan token.
automation-telegram-step-token = Tempel token di sini. Token tetap di server, dan hanya empat karakter terakhirnya yang ditampilkan.
automation-telegram-token-label = Token bot
automation-telegram-check = Cek
# $open is a button that opens the bot.
automation-telegram-step-start = Buka bot dan tekan Start: { $open }
automation-telegram-open = Buka @{ $bot }
automation-telegram-group = Untuk grup, tambahkan bot ke grup itu dan kirim { $code } di sana. Kode ini berlaku sekali, selama sepuluh menit.
automation-telegram-waiting = Menunggu kamu menekan Start…
automation-telegram-chat-example = ID chat, misalnya 123456789
automation-telegram-chat-label = ID chat
automation-telegram-connect = Hubungkan
# Why a bot could not be connected.
automation-telegram-on-server = Telegram sudah diatur di server
automation-telegram-not-token = Ini tidak terlihat seperti token bot. Token berisi titik dua, misalnya 123456:ABC-DEF…
automation-telegram-token-refused = Telegram tidak menerima token ini. Salin lagi dari @BotFather.
automation-telegram-webhook = Bot ini meneruskan pesannya ke program lain (webhook), jadi Mangarove tidak bisa melihat kodenya. Ketik ID chat saja.
automation-telegram-other-reader = Program lain membaca pesan bot ini, jadi Mangarove tidak bisa melihat kodenya. Ketik ID chat saja.
automation-telegram-expired = Kodenya kedaluwarsa. Mulai lagi.
automation-telegram-not-chat = ID chat adalah angka, misalnya 123456789 atau -1001234567890, atau nama channel seperti @mychannel
automation-telegram-token-first = Tempel token bot dulu
# $why is Telegram's answer.
automation-telegram-no-welcome = Pesan sambutan tidak sampai: { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = chat kamu

## Webhooks

automation-webhooks = Webhook
automation-webhooks-intro = Mangarove memanggil alamat-alamat ini saat sesuatu terjadi: untuk Home Assistant, ntfy, Discord, n8n, dan lainnya. Setiap panggilan ditandatangani dengan secret webhook; docs/automation.md di repositori Mangarove menjelaskan cara mengeceknya. Judul dari kategori privat hanya dihitung, seperti di pesan.
automation-webhook-test = Tes
automation-webhook-copy-title = Salin secret yang menandatangani panggilannya
automation-webhook-copy = Salin secret
automation-webhook-remove-label = Hapus webhook
automation-webhook-remove = Hapus
automation-webhook-local = Di mesin ini atau jaringanmu sendiri: pastikan ini alamat yang kamu maksud.
automation-webhook-switch-on = Nyalakan
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = Gagal sejak { $since }. Akan dicoba lagi beberapa kali, dan dimatikan setelah tiga hari.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $day } { $mon } { $time } UTC
automation-webhook-address = Alamat
# The kind of message a webhook gets.
automation-webhook-form = Form
automation-webhook-json = JSON (Home Assistant, n8n, dan lainnya)
# Which events call the webhook.
automation-webhook-when = Kapan
automation-webhook-categories = Hanya judul di
automation-webhook-categories-help = Jangan centang apa pun untuk seluruh pustaka.
automation-webhook-add = Tambah webhook
automation-webhook-choose-event = Pilih setidaknya satu peristiwa
automation-webhook-most = Maksimal { $count } webhook
automation-webhook-none = Webhook itu tidak ada
automation-webhook-not-address = Pakai alamat yang diawali http:// atau https://
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = Dimatikan setelah gagal selama tiga hari: { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = tidak ada jawaban dalam 10 detik
automation-webhook-redirect = { $status }: pengalihan ke alamat lain tidak diikuti
automation-webhook-status = penerima menjawab { $status }

## Scripts on the Automation settings

js-automation-failed = Itu tidak berhasil. Silakan coba lagi.
js-automation-saved = Tersimpan
js-automation-sent-telegram = Terkirim. Cek Telegram.
js-automation-push-ios = Di iPhone atau iPad, tambahkan Mangarove ke layar utama, lalu nyalakan notifikasi di sana.
js-automation-push-none = Browser ini tidak bisa menerima notifikasi.
js-automation-push-blocked = Notifikasi diblokir untuk situs ini. Izinkan di pengaturan browser untuk situs ini, lalu kembali.
js-automation-push-switch-off = Matikan
js-automation-push-switch-on = Nyalakan
js-automation-push-on = Nyala untuk perangkat ini.
js-automation-push-off = Mati untuk perangkat ini.
# $why is what went wrong.
js-automation-failed-because = Itu tidak berhasil: { $why }
js-automation-push-sent = Terkirim. Sebentar lagi seharusnya muncul.
# On the button after copying a secret.
js-automation-copied = Tersalin
js-automation-webhook-remove = Hapus webhook ini?
js-automation-webhook-remove-yes = Hapus
js-automation-webhook-sent = Terkirim. Penerima menjawab.
js-automation-webhook-failed = Tidak sampai: { $why }
js-automation-telegram-stop = Berhenti mengirim pesan ke Telegram? Bot-nya sendiri tetap seperti semula.
js-automation-telegram-stop-yes = Berhenti

## Favourites

automation-favourites-heading = Favorit
automation-favourites = Favorit
automation-favourites-help = Bintang untuk judul yang paling kamu suka, baris dan filter untuknya di pustaka, dan halaman sendiri. Judul tetap di kategorinya.
automation-favourite-ahead = Bab yang tetap diunduh untuk favorit
automation-favourite-ahead-same = Sama seperti lainnya
automation-favourite-ahead-help = Untuk favorit, menggantikan angka di atas, jadi judul yang paling sering kamu ikuti selalu siap.
automation-favourites-only = Hanya soal favorit
automation-favourites-only-help = Pesan dan notifikasi hanya memberi tahu soal bab baru dari favorit, di kategori yang dipilih.
