# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $day } { $month }
# 1 Dec
date-day-mon = { $day } { $mon }
# 1 Dec, 14:05
date-day-mon-time = { $day } { $mon }, { $time }
# Tue 1 Dec
date-wd-day-mon = { $wd }, { $day } { $mon }
# 1 December 2026
date-day-month-year = { $day } { $month } { $year }
# 1 Dec 2026
date-day-mon-year = { $day } { $mon } { $year }
# December 2026
date-month-year = { $month } { $year }
# Tuesday, 1 December
date-weekday-day-month = { $weekday }, { $day } { $month }

month-1 = Januari
month-2 = Februari
month-3 = Maret
month-4 = April
month-5 = Mei
month-6 = Juni
month-7 = Juli
month-8 = Agustus
month-9 = September
month-10 = Oktober
month-11 = November
month-12 = Desember
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = Januari
month-alone-2 = Februari
month-alone-3 = Maret
month-alone-4 = April
month-alone-5 = Mei
month-alone-6 = Juni
month-alone-7 = Juli
month-alone-8 = Agustus
month-alone-9 = September
month-alone-10 = Oktober
month-alone-11 = November
month-alone-12 = Desember
month-short-1 = Jan
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Apr
month-short-5 = Mei
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Agu
month-short-9 = Sep
month-short-10 = Okt
month-short-11 = Nov
month-short-12 = Des

# Monday is 1.
weekday-1 = Senin
weekday-2 = Selasa
weekday-3 = Rabu
weekday-4 = Kamis
weekday-5 = Jumat
weekday-6 = Sabtu
weekday-7 = Minggu
weekday-short-1 = Sen
weekday-short-2 = Sel
weekday-short-3 = Rab
weekday-short-4 = Kam
weekday-short-5 = Jum
weekday-short-6 = Sab
weekday-short-7 = Min

## Words shared by many pages

common-library = Pustaka
common-settings = Pengaturan
common-to-top = Kembali ke atas
common-about = Tentang
common-signed-in = Masuk sebagai { $user }.
common-sign-out = Keluar
common-cancel = Batal
common-ok = OK
common-show = Tampilkan
common-close = Tutup
common-try-again = Coba lagi
common-go-to-library = Ke pustaka
common-titles = { $count ->
   *[other] { $count } judul
}
common-minutes = { $count ->
   *[other] { $count } menit
}
common-hours = { $count } jam
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
# Short, to fit the band on a small cover ("belum dibaca" wraps).
common-unread = { $count } baru

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = Langsung ke konten
# Names the menu for screen readers.
common-nav-main = Utama
common-show-categories = Tampilkan kategori
common-show-categories-title = Tampilkan atau sembunyikan kategori
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = { $waiting } menunggu, { $failed } gagal
common-downloads-failed = { $count } gagal
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = Lainnya

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = Jelajahi
place-updates = Pembaruan
place-history = Riwayat
place-bookmarks = Markah
place-downloads = Unduhan
place-device = Di perangkat ini
place-device-short = Perangkat
place-calendar = Kalender
place-stats = Statistik
place-favourites = Favorit

## Private categories and blurred covers, switched in the menu

common-hide-private = Sembunyikan privat
common-hide-private-title = Sembunyikan lagi kategori privat
common-show-private = Tampilkan privat
common-show-private-title = Tampilkan kategori privat
common-blur-switch = Buramkan sampul
common-blur-switch-title = Buramkan semua sampul, atau tampilkan lagi
# The dialog that shows private categories: for how long.
common-show-private-for = Selama
common-show-private-visit = Kunjungan ini
# A title from a private category, opened while those are out of sight.
common-out-of-sight = Disembunyikan
common-out-of-sight-text = Judul ini ada di kategori privat. Tampilkan kategori privat untuk membukanya.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = Siapa pun yang bisa mengakses alamat ini bisa memakai Mangarove.
common-open-warning = { $first } Atur AUTH_USER dan AUTH_PASSWORD_HASH untuk login bawaannya, atau pasang proxy yang meminta login di depannya. Caranya ada di docs/reverse-proxy.md di repositori Mangarove.
common-open-warning-ok = Saya tahu

## Filter menus. $menu is the name of the menu.

common-filters = Filter
common-filters-clear = Hapus filter
common-filter-any = Semua
common-filter-only = Hanya ini
common-filter-hide = Sembunyikan
common-filter-show = Tampilkan
common-filter-hidden = { $name }: disembunyikan
common-filter-remove = Hapus filter: { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = Bawaan
common-filter-descending = { $name }, menurun
common-filter-ascending = { $name }, menaik

## Keys, as About and the reader list them

common-key-right = Panah kanan
common-key-left = Panah kiri
common-key-down = Panah bawah
common-key-up = Panah atas
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } atau { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - dan +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = Cari di pustaka
common-shortcut-next = Bab berikutnya
common-shortcut-previous = Bab sebelumnya
common-shortcut-scroll = Gulir otomatis, atau berhenti
common-shortcut-speed = Lebih lambat dan lebih cepat saat menggulir
common-shortcut-leave = Keluar dari pembaca
common-letters-off = Tombol satu huruf atau tanda dimatikan di pengaturan. Panah, Space, Page Up, Page Down, dan Esc tetap berfungsi.

## About, in Settings

common-about-text = Pembaca web yang cepat untuk pustaka Suwayomi kamu.
common-about-keyboard = Keyboard
common-about-website = Situs web
# What changed in this version.
common-about-new = Apa yang baru
common-about-source = Kode sumber
common-about-report = Laporkan masalah
common-about-donate = Dukung Mangarove
common-about-license = Perangkat lunak bebas dengan lisensi GPL-3.0.
# In place of Suwayomi's version.
common-about-not-answering = Tidak merespons
common-about-untested = Mangarove diuji dengan build Suwayomi { $oldest } sampai { $newest }, bukan { $version }. Sebagian besar fitur seharusnya berfungsi; kalau ada yang gagal, tolong laporkan.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi tidak memahami: { $fields }. API-nya berubah; tolong laporkan.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = Belum dicek
common-dot-answering = Merespons
common-dot-slow = Merespons lambat
common-dot-unsure = Sekali tidak merespons
common-dot-failing = Tidak merespons
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, dalam { $seconds } dtk
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }: { $error }
common-dot-checked = { $state }. Dicek { $date }

## Pages that did not load

common-failure-title = Halaman ini gagal dimuat
common-failure-unreachable = Mangarove tidak bisa menghubungi Suwayomi
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove membaca semuanya lewat Suwayomi, dan sudah menghubunginya di { $address } tanpa jawaban. Biasanya:
common-failure-down-starting = Suwayomi tidak berjalan, atau masih memulai: itu bisa makan waktu semenit.
common-failure-down-address = SUWAYOMI_URL mengarah ke tempat lain. Di dalam container, localhost adalah container itu sendiri: pakai nama atau alamat container Suwayomi.
common-failure-down-login = Suwayomi meminta login: atur SUWAYOMI_AUTH, SUWAYOMI_USER, dan SUWAYOMI_PASSWORD.

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi tidak merespons
common-why-down-advice = Mangarove membaca semuanya lewat Suwayomi, yang mungkin sedang memulai ulang. Coba lagi sebentar lagi.
common-why-login = Suwayomi menolak login
common-why-login-advice = Suwayomi meminta login, dan tidak menerima login yang dipakai Mangarove. Cek SUWAYOMI_AUTH, SUWAYOMI_USER, dan SUWAYOMI_PASSWORD di server, lalu mulai ulang Mangarove.
common-why-unknown = Bab ini sudah tidak ada
common-why-unknown-advice = Daftar bab judul ini berubah sejak tautan ini dibuat. Buka judulnya untuk mencari bab itu lagi.
common-why-gone = Bab ini sudah hilang di sumbernya
common-why-gone-advice = Sumbernya menghapus atau mengganti nomornya. Menyegarkan daftar bab biasanya menemukannya lagi, dengan nomor baru.
common-why-source = Sumber sedang bermasalah
common-why-source-advice = Coba lagi nanti, atau pindahkan judul ke sumber lain.
common-said-uninstalled = Ekstensinya tidak terpasang lagi. Pasang lagi di Jelajahi, atau pindahkan judul ke sumber lain.
common-said-slow = Situs terlalu lama menjawab.
common-said-busy = Situs meminta jeda: terlalu banyak kunjungan dalam waktu singkat.
common-said-blocked = Situs menolak kunjungan, sering kali untuk memeriksa robot.
common-said-login = Situs meminta kamu masuk. Itu dilakukan di pengaturan sumber.
common-said-gone = Situs tidak lagi memiliki ini.
common-said-broken = Situsnya sendiri sedang mengalami gangguan.
common-said-unreachable = Situs tidak ditemukan atau tidak bisa dijangkau. Mungkin sedang mati atau sudah pindah.
common-said-empty = Sumber tidak punya bab untuk judul ini.
common-said-changed = Situs berubah dan ekstensi tidak bisa membacanya. Biasanya pembaruan ekstensi memperbaikinya.
common-said-unclear = Ada yang salah di sumber.
common-said-details = Detail teknis

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = Bab baru

## Texts for scripts

js-common-ok = OK
js-common-cancel = Batal
js-common-failed = Itu tidak berhasil. Silakan coba lagi.
js-common-pin-wrong = PIN itu salah.
js-common-pin-too-many = Terlalu banyak percobaan yang salah. Tunggu beberapa menit.
# Under a search field: the searches made before on this device.
js-common-recent = Pencarian terakhir
js-common-recent-clear = Hapus
js-common-recent-remove = Hapus { $search } dari pencarian terakhir

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = Pustaka manga kamu

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = Masuk
common-login-user = Nama
common-login-password = Kata sandi
common-login-button = Masuk
common-login-wrong = Nama dan kata sandi itu tidak cocok.
common-login-resting = { $minutes ->
   *[other] Terlalu banyak percobaan. Coba lagi dalam { $minutes } menit.
}
# The form was sent from another site.
common-login-elsewhere = Masuk dari halaman Mangarove sendiri.
common-login-failed = Gagal masuk: server tidak bisa menyimpan sesi. Lihat log-nya.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = Masuk dulu.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = Masuk dengan { $provider }
common-login-oidc-down = { $provider } tidak merespons, jadi masuk lewat layanan itu tidak bisa sekarang. Coba lagi nanti.
common-login-oidc-refused = { $provider } tidak mengizinkan kamu masuk, atau proses masuk dihentikan.
common-login-oidc-stale = Proses masuk itu dimulai di tempat lain atau sudah terlalu lama. Mulai lagi di sini.
common-login-oidc-token = { $provider } merespons, tapi jawabannya tidak lolos pemeriksaan. Alasannya ada di log server.
common-login-oidc-group = Kamu sudah masuk di sana, tapi tidak berada di grup yang boleh memakai Mangarove.
# On the login page after signing out.
common-login-signed-out = Kamu sudah keluar.
common-updates-fresh = { $count } judul punya bab baru
common-find = Cari semuanya
common-find-what = Judul, halaman, dan setelan
js-common-find-sources = Cari “{ $text }” di semua sumber
