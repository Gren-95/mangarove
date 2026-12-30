# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = Pembaruan
lists-updates-none-unread = Tidak ada bab belum dibaca di sini.
lists-updates-none = Belum ada bab baru. Pakai Cek sekarang untuk mencarinya.
lists-show-older = Tampilkan yang lebih lama
lists-unread-only = Hanya belum dibaca
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (sudah dibaca)
# After the chapters shown of a title: how many more there are.
lists-more = { $count } lagi
lists-titles = { $count ->
   *[other] { $count } judul
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first } sampai { $last }
lists-all-chapters = { $count ->
   *[other] Semua { $count } bab
}
lists-read = Baca
lists-read-again = Baca lagi
# Headings of the days in Updates and History.
lists-today = Hari ini
lists-yesterday = Kemarin

## Checking for new chapters, at the top of Updates

lists-checking = Mengecek { $finished } dari { $total }
lists-stuck = Tidak ada kemajuan selama { $time }: menunggu { $title } ({ $source }).
lists-stuck-unknown = Tidak ada kemajuan selama { $time }.
lists-stuck-hint = Sumber yang tidak pernah menjawab menahan judul lain darinya, dan Suwayomi tidak menyerah. Hentikan pemeriksaan; jika terjadi lagi, mulai ulang Suwayomi.
# $date is like "1 Dec, 14:05".
lists-last-checked = Terakhir dicek { $date }
lists-not-checked = Belum dicek
lists-check-now = Cek sekarang
lists-check-stop = Berhenti
lists-failed = { $count ->
   *[other] { $count } judul tidak bisa dicek
}
lists-failed-move-all = Pindahkan semuanya
lists-failed-move = Pindahkan

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = Apa yang dicek, dan seberapa sering
# Next to the heading above, after a dot.
lists-checked-never = tidak pernah otomatis
lists-checked-every = setiap { $hours } jam
# $date is like "1 Dec, 14:05".
lists-checked-every-next = setiap { $hours } jam, berikutnya sekitar { $date }
lists-checked-in-suwayomi = Ini pengaturan Suwayomi, jadi juga berlaku di sana.
lists-check-by-itself = Cek otomatis
# Choices for how often Suwayomi checks.
lists-check-never = Tidak pernah
lists-check-daily = Setiap hari
lists-check-weekly = Setiap minggu
lists-check-every = Setiap { $hours } jam
lists-leave-out = Lewati judul yang
lists-leave-out-completed = Tamat
lists-leave-out-not-started = Belum dimulai
lists-leave-out-unread = Masih punya bab belum dibaca
lists-categories = Kategori
# A button next to each category.
lists-check-category = Cek
lists-check-only = Cek hanya { $category } sekarang
lists-skipped = Dilewati di pengecekan terakhir
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = di { $category }, yang tidak pernah dicek
lists-skipped-completed = tamat
lists-skipped-not-started = belum dimulai
lists-skipped-unread = ada bab belum dibaca
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = Tidak ada di pustaka
lists-skipped-by-suwayomi = Dilewati oleh Suwayomi

## History and Bookmarks

lists-history = Riwayat
lists-history-none = Bab yang kamu baca akan muncul di sini.
lists-continue = Lanjutkan { $title }
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, halaman { $page }
lists-bookmarks = Markah
lists-bookmarks-none = Markahi bab dari menunya atau dari pembaca untuk menemukannya di sini.

## Scripts on these pages

js-lists-failed = Itu tidak berhasil. Silakan coba lagi.

## Statistics

stats-title = Statistik
# Under the big numbers at the top; $count is that number.
stats-this-week = bab minggu ini
stats-this-month = bulan ini
stats-last-week = { $count } minggu lalu
stats-last-month = { $count } bulan lalu
stats-total = dibaca total
stats-finished = { $count ->
   *[other] judul selesai
}
stats-streak = Kamu membaca sesuatu { $count } hari berturut-turut.
stats-chart-days = Bab dibaca per hari, { $days } hari terakhir
stats-chart-weeks = Bab dibaca per minggu, { $weeks } minggu terakhir
stats-chart-months = Bab dibaca per bulan, { $months } bulan terakhir
stats-group-by = Kelompokkan per
stats-by-day = Hari
stats-by-week = Minggu
stats-by-month = Bulan
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }: { $count ->
   *[other] { $count } bab
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = Minggu { $date }: { $count ->
   *[other] { $count } bab
}
# $from and $to are like "14:00".
stats-bar-hour = { $from } sampai { $to }: { $count ->
   *[other] { $count } bab
}
stats-today = Hari ini
stats-nothing-in-time = Belum ada yang dibaca di rentang waktu ini.
stats-as-table = Tampilkan sebagai tabel
# Column headings of the tables under the charts.
stats-column-chapters = Bab
stats-column-hour = Jam
stats-by-hour = Menurut jam
stats-by-weekday = Menurut hari dalam seminggu
stats-top-titles = Paling banyak dibaca
stats-top-sources = Sumber paling banyak dibaca
stats-top-tags = Tag paling banyak dibaca
stats-nothing-yet = Belum ada yang dibaca.
stats-only-last-reading = Suwayomi hanya menyimpan waktu terakhir setiap bab dibaca. Bab yang dibaca ulang dihitung di hari yang lebih akhir itu, dan bacaan sebelumnya tidak dihitung.
stats-marked-together = Bab yang ditandai sudah dibaca sekaligus masuk dalam total dan daftar, tetapi tidak dalam grafik, karena tidak diketahui kapan dibaca.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = Kalender
calendar-which-titles = Judul mana
calendar-whole-library = Seluruh pustaka
calendar-estimated = Sumber tidak mencantumkan tanggal, jadi bab mendatang diperkirakan dari bab sebelumnya.
# $time is like "14:05".
calendar-worked-out = Dihitung pukul { $time }.
calendar-legend = Cara membaca sampul
calendar-legend-sure = tepat di harinya
calendar-legend-rough = sekitar waktu itu
calendar-legend-out = sudah rilis
calendar-this-week = Minggu ini
calendar-earlier-this-week = Awal minggu ini
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = Minggu
calendar-previous-week = Minggu sebelumnya
calendar-next-week = Minggu berikutnya
calendar-week-range = { $from } sampai { $to }
calendar-week-empty = Tidak ada yang terbit atau diperkirakan minggu ini.
# Over today's column, in place of the weekday.
calendar-today-heading = Hari ini
calendar-nothing-due = Tidak ada jadwal
calendar-nothing = Belum ada judul yang cukup teratur rilisnya untuk diperkirakan. Judul perlu beberapa rilis dulu.
calendar-late = Seharusnya lebih awal
calendar-days-late = { $count ->
   *[other] terlambat { $count } hari
}
# What is expected of a title.
calendar-chapter = Bab { $number }
calendar-next-chapter = Bab berikutnya
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
   *[other] { $count } bab
}
# A chapter that came out, for screen readers.
calendar-out = sudah rilis

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = sekitar waktu itu
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = setiap { $weekday }
calendar-every-weeks = setiap { $count } minggu
calendar-every-days = setiap { $count } hari
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }, setiap { $count } hari
calendar-around-day = sekitar { $day }
calendar-today = hari ini
calendar-tomorrow = besok
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = Bab berikutnya: { $when }
calendar-next-late = Bab berikutnya: seharusnya lebih awal, { $day }

## On this device

offline-title = Di perangkat ini
# After the reason there is no connection, such as "This device has no network."
offline-still-works = Kamu bisa membaca yang tersimpan di sini; progresmu dikirim nanti.
offline-try-again = Coba lagi
offline-lost-title = Tidak terhubung
offline-lost-waiting = Halaman akan terbuka sendiri begitu server menjawab. Halaman yang pernah dibuka tetap ada di menu, seperti terakhir kali.
offline-empty = Belum ada apa-apa di sini. Buka menu sebuah bab dan pilih Simpan di perangkat ini.
offline-remove-read = Hapus bab yang sudah dibaca
offline-remove = Hapus dari perangkat ini
offline-space = Ruang di perangkat ini
offline-limit = Simpan paling banyak
offline-no-limit = Tanpa batas
offline-when-full = Saat batas tercapai
offline-full-stop = Berhenti dan beri tahu
offline-full-oldest = Hapus yang paling lama sudah dibaca
offline-drop-read = Hapus bab dari perangkat ini begitu sudah dibaca

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove sudah pindah
offline-moved-heading = Mangarove punya alamat baru
offline-moved-text = Mengantarmu ke sana sekarang. Bab yang disimpan di perangkat ini tetap di alamat lama; simpan lagi di alamat baru.
offline-moved-go = Buka sekarang

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = Perangkat ini tidak punya ruang lagi untuk menyimpannya. Hapus beberapa bab yang tersimpan di sini.
js-lists-device-full = Tidak ada ruang lagi di perangkat ini.
# While a chapter is saved: $done of $total pages.
js-lists-saving = Menyimpan { $name }: { $done } dari { $total }
js-lists-cannot-keep = Browser ini tidak bisa menyimpan bab.
js-lists-limit-reached = Batas untuk perangkat ini sudah tercapai. Ubah di Di perangkat ini.
js-lists-limit-reached-some = Batas untuk perangkat ini sudah tercapai: { $kept } dari { $count } bab tersimpan. Ubah di Di perangkat ini.
js-lists-saved = { $n ->
    [1] Tersimpan di perangkat ini
   *[other] { $n } bab tersimpan di perangkat ini
}
js-lists-saving-stopped = Penyimpanan berhenti. { $kept } dari { $count } bab tersimpan.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
   *[other] { $count } bab, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = { $kept } tersimpan.
js-lists-space-limit = { $kept } tersimpan dari maksimal { $limit }.
js-lists-space-left = { $kept } tersimpan, sisa { $left } untuk situs ini.
js-lists-space-limit-left = { $kept } tersimpan dari maksimal { $limit }, sisa { $left } untuk situs ini.
# Why the page asked for could not be loaded.
js-lists-offline-network = Perangkat ini tidak terhubung ke jaringan.
js-lists-offline-unreachable = Server tidak bisa dihubungi. Saat di luar rumah, VPN mungkin mati.
js-lists-offline-down = Server merespons, tapi Mangarove tidak berjalan.
js-lists-offline-slow = Server terlalu lama merespons.
js-lists-copy = Beginilah halaman ini terakhir kali: { $when }.
js-lists-try-again = Coba lagi
js-lists-lost-kept = Baca yang disimpan di sini ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = Tidak ada jaringan. Bab yang tersimpan di perangkat ini tetap bisa dibuka.
js-lists-connection-unreachable = Tidak bisa menghubungi server. Bab yang tersimpan di perangkat ini tetap bisa dibuka.
js-lists-connection-suwayomi = Suwayomi tidak merespons. Halaman yang sudah terbuka tetap berfungsi.
js-lists-connection-signin = Sesi masukmu sudah berakhir.
js-lists-sign-in = Masuk
js-lists-connection-ok = Mangarove dan Suwayomi merespons.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = Koneksi, dicek pukul { $time }: { $state }

## Categories, a section of Settings

categories-title = Kategori
categories-kept-in-suwayomi = Disimpan di Suwayomi, untuk semua perangkat.
categories-new = Kategori baru
categories-add = Tambah
categories-none = Tambahkan kategori untuk menata pustaka kamu.
categories-choose-icon = Pilih ikon
categories-is-private = Privat: judulnya tetap tersembunyi sampai ditampilkan
categories-make-private = Jadikan privat
categories-order = Urutan { $category }
categories-order-hint = Seret, atau pakai tombol panah atas dan bawah
categories-more = Lainnya untuk { $category }
categories-not-private = Berhenti jadikan privat
categories-use-finished = Pakai untuk judul yang selesai
categories-not-finished = Berhenti memakai untuk judul yang selesai
categories-is-finished = Untuk judul yang selesai
categories-rename = Ganti nama
categories-delete = Hapus
# The dialog for choosing the icon of a category.
categories-icon = Ikon
categories-icon-where = Ditampilkan di sebelah kategori di menu.
categories-no-icon = Tanpa ikon
js-lists-category-new-name = Nama baru untuk { $name }
js-lists-category-rename = Ganti nama
js-lists-category-delete-sure = Hapus "{ $name }"? Judulnya tetap ada di pustaka kamu.
js-lists-category-delete = Hapus
js-lists-category-icon-for = Ikon untuk { $name }

## Private categories, a section of Settings

privacy-title = Kategori privat
privacy-about = Judul di kategori privat tidak muncul di pustaka, Pembaruan, Riwayat, Markah, Unduhan, feed, dan pesan sampai kamu memilih Tampilkan privat di menu. Jadikan kategori privat dengan ikon gembok di sebelahnya di Kategori.
privacy-no-protection = Ini menyembunyikan sesuatu dari layar yang dipakai bersama. Ini bukan perlindungan: begitu ditampilkan, judulnya dikirim seperti biasa, dan Suwayomi sendiri menampilkan semuanya.
privacy-change-pin = Ganti PIN
privacy-ask-pin = Minta PIN sebelum menampilkannya
privacy-new-pin = PIN baru
privacy-pin = PIN
privacy-save = Simpan
privacy-no-pin = Tanpa PIN
privacy-show-first = Tampilkan kategori privat dulu untuk mengubah ini.
js-lists-category-moved = { $name } sekarang nomor { $place }
