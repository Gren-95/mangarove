# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = Masuk
tracking-signing-in = Sedang masuk…
tracking-trackers = Pelacak
tracking-settings-intro = Menjaga daftar bacaanmu di situs-situs ini tetap terbaru saat kamu membaca. Tautkan judul ke situs itu di halamannya, di Lainnya.
tracking-no-tracker-list = Suwayomi tidak memberi tahu pelacak apa saja yang ada. Coba lagi nanti.
tracking-none = Suwayomi ini tidak punya pelacak.
tracking-expired = Sesi masuk sudah kedaluwarsa. Masuk lagi.
tracking-signed-in = Sudah masuk
tracking-not-signed-in = Belum masuk
tracking-sign-out = Keluar
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = Masuk di { $tracker }
# The name to sign in with, as a hint in the field.
tracking-name = Nama
tracking-name-on = Nama di { $tracker }
tracking-password = Kata sandi
tracking-password-on = Kata sandi di { $tracker }
tracking-sign-in = Masuk
tracking-kept-by-suwayomi = Nama, kata sandi, dan sesi masuk dikirim ke Suwayomi, yang menyimpannya. Mangarove tidak menyimpannya.
tracking-sign-in-refused = Pelacak tidak menerima proses masuk
tracking-password-refused = Pelacak tidak menerima nama atau kata sandi

## A title's links, on its page under Other

tracking-heading = Pelacakan
tracking-not-reached = Itu tidak sampai ke pelacak. Coba lagi nanti.
tracking-no-records = Suwayomi tidak memberi tahu apa yang dilacak. Coba lagi nanti.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = Jaga daftar bacaanmu di AniList dan situs lain tetap terbaru: masuk ke situs itu di { $link }.
tracking-sign-in-first-link = Pengaturan, di Pelacak
tracking-find-on = Cari di { $tracker }
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, bab { $chapter }
tracking-summary-of = { $status }, bab { $chapter } dari { $total }
tracking-summary-score = { $status }, bab { $chapter }, skor { $score }
tracking-summary-of-score = { $status }, bab { $chapter } dari { $total }, skor { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = Sesi masuk ke { $tracker } sudah kedaluwarsa, jadi progres menunggu. { $link }.
tracking-sign-in-again = Masuk lagi
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = Belum masuk ke { $tracker }, jadi progres menunggu. { $link }.
tracking-behind = Di sini sudah dibaca sampai bab { $chapter }, tapi { $tracker } belum mencatatnya.
tracking-send-now = Kirim sekarang
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker } lebih jauh, di bab { $chapter }.
tracking-take-over = Tandai sudah dibaca di sini
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [1] Menandai bab { $first } sudah dibaca di sini.
   *[other] Menandai { $count } bab sudah dibaca di sini, bab { $first } sampai { $last }.
}
tracking-change = Ubah
tracking-status = Status
tracking-last-chapter = Bab terakhir dibaca
tracking-score = Skor
# No score given.
tracking-score-none = Tidak ada
# Dates of reading.
tracking-started = Mulai
tracking-finished = Selesai
tracking-private-on = Privat di { $tracker }
tracking-save = Simpan
tracking-read-again = Baca ulang dari { $tracker }
tracking-unlink = Lepas tautan

## Finding a title on a tracker

tracking-find = Cari
tracking-keep-private = Jadikan privat di { $tracker }
tracking-no-answer = { $tracker } tidak merespons. Coba lagi nanti.
tracking-nothing-found = Tidak ada hasil. Coba nama lain.
tracking-pick = Pilih yang merupakan judul ini. Belum ada yang ditautkan sampai kamu memilih.
tracking-best-match = Paling cocok
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
   *[other] { $count } bab
}
tracking-see-on = Lihat di { $tracker }
tracking-link = Tautkan

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = Sekuel
anilist-relation-prequel = Prekuel
anilist-relation-parent = Cerita utama
anilist-relation-side-story = Cerita sampingan
anilist-relation-spin-off = Spin-off
anilist-relation-alternative = Versi lain
anilist-relation-character = Karakter yang sama
anilist-relation-summary = Ringkasan
anilist-relation-compilation = Kumpulan
anilist-relation-contains = Bagian darinya
anilist-relation-source = Berdasarkan
anilist-relation-adaptation = Adaptasi
anilist-relation-other = Terkait
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = tamat
anilist-status-releasing = masih terbit
anilist-status-not-yet-released = belum terbit
anilist-status-cancelled = dibatalkan
anilist-status-hiatus = sedang rehat
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = Tamat
anilist-status-releasing-alone = Masih terbit
anilist-status-not-yet-released-alone = Belum terbit
anilist-status-cancelled-alone = Dibatalkan
anilist-status-hiatus-alone = Sedang rehat
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = Novel
anilist-kind-one-shot = One-shot
anilist-kind-manhwa = Manhwa
anilist-kind-manhua = Manhua
anilist-kind-manga = Manga
