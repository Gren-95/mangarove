# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = Pemeliharaan
# Link back to the Settings page.
maintenance-back = Pengaturan
maintenance-intro = Perawatan Suwayomi dan Mangarove. Sebagian besar jarang diperlukan.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = Bagian
# The row of links to the parts of the page.
maintenance-nav-backups = Cadangan
maintenance-nav-clearing = Pembersihan
maintenance-nav-version = Versi
maintenance-nav-covers = Sampul
maintenance-nav-attention = Perlu perhatian
maintenance-nav-errors = Error

## Maintenance: backups

maintenance-backup-heading = Cadangan Suwayomi
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = Cadangan berisi pustaka, kategori, apa yang sudah dibaca, dan pengaturan kamu. { $warning } Cadangan langsung diunduh ke perangkat ini dan tidak disimpan di tempat lain.
maintenance-backup-intro-warning = Cadangan juga bisa berisi sesi masuk ke pelacak, jadi simpan di tempat aman dan jangan dibagikan.
# Opens the list of what goes into a backup.
maintenance-backup-choose = Pilih isinya
maintenance-backup-manga = Judul di pustaka
maintenance-backup-categories = Kategori
maintenance-backup-chapters = Bab dan apa yang sudah dibaca
maintenance-backup-history = Riwayat baca
maintenance-backup-tracking = Pelacak
maintenance-backup-tracking-hint = Bisa berisi sesi masuk ke situs pelacak.
maintenance-backup-client-data = Data aplikasi seperti Mangarove
maintenance-backup-client-data-hint = Catatan, grup yang disembunyikan, dan pengaturan lain yang disimpan di Suwayomi.
maintenance-backup-server-settings = Pengaturan Suwayomi
maintenance-backup-make = Buat cadangan
maintenance-backup-unreadable = File ini bukan cadangan yang bisa dibaca Suwayomi. Mungkin rusak, terpotong, atau dari aplikasi lain.
maintenance-restore-heading = Cek atau pulihkan cadangan
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = Pilih file cadangan. File dicek dulu; tidak ada yang berubah sampai kamu memulihkannya. Maksimal { $most } MB.
maintenance-restore-choose = Pilih file cadangan
maintenance-restore-start = Pulihkan cadangan ini
maintenance-restore-dialog-title = Pulihkan cadangan ini?
maintenance-restore-dialog-adds = Judul, kategori, dan apa yang sudah dibaca di cadangan ditambahkan ke yang sekarang ada di Suwayomi.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }, begitu juga data aplikasi seperti Mangarove: catatan, grup yang disembunyikan, dan sejenisnya.
maintenance-restore-dialog-replace = Pengaturan di cadangan menggantikan pengaturan Suwayomi yang sekarang
maintenance-restore-dialog-undo = Ini tidak bisa dibatalkan. Buat cadangan dulu kalau kamu mungkin ingin mengembalikan keadaan seperti sekarang.
maintenance-restore-cancel = Batal
maintenance-restore-confirm = Pulihkan

## Maintenance: clearing

maintenance-clearing-heading = Pembersihan
maintenance-clear-images-heading = Gambar dalam cache
maintenance-clear-images-hint = Membantu saat halaman atau sampul terlihat rusak atau usang, atau untuk mengosongkan ruang di server.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = Bersihkan
maintenance-clear-images-confirm = Bersihkan gambar dalam cache? Halaman dan sampul yang tersimpan dari menjelajah dihapus dan diambil lagi dari sumber saat diperlukan. Bab yang diunduh dan sampul pustaka kamu tetap ada.
maintenance-clear-images = Bersihkan gambar dalam cache
maintenance-clear-browser-heading = Cookie dan cache browser bawaan
maintenance-clear-browser-hint = Suwayomi membuka beberapa situs di browser miliknya sendiri. Membersihkannya membantu saat sumber terus gagal di pengecekan situs, atau terus meminta masuk lagi.
maintenance-clear-browser-confirm = Bersihkan cookie dan cache browser bawaan? Sesi masuk di sumber dan pengecekan situs yang sudah lolos akan dilupakan.
maintenance-clear-browser = Bersihkan cookie dan cache

## Maintenance: the version of Suwayomi

maintenance-version-heading = Versi Suwayomi
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = Cari versi yang lebih baru
maintenance-version-install = Memasang versi baru adalah urusan pengelola server.
maintenance-version-unknown = Suwayomi tidak merespons, jadi versinya tidak diketahui.

## Maintenance: covers

maintenance-covers-heading = Sampul
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
   *[other] { $count } sampul tersimpan, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = Bab yang diunduh: { $size }. { $link }
maintenance-downloads-see = Lihat Unduhan
maintenance-covers-explain = Mangarove menyimpan salinan kecil setiap sampul secara permanen, jadi sampul baru di sumber tidak muncul dengan sendirinya. Untuk mengambil sampul baru satu judul, pakai Sampul baru di halamannya, di Lainnya.
# The button that confirms, in the question before it.
maintenance-covers-again-yes = Buat ulang
maintenance-covers-again-confirm = Buat ulang semua sampul? Sampul dibuat ulang dari Suwayomi saat kamu menjelajah, jadi akan lebih lambat untuk sementara.
maintenance-covers-again = Buat ulang semua sampul

## Maintenance: titles that need attention

maintenance-attention-heading = Judul yang perlu perhatian
# $cause is an error, often in English.
maintenance-attention-unread = Pengecekan terakhir tidak bisa dibaca: { $cause }
maintenance-attention-none = Tidak ada yang perlu perhatian.
maintenance-attention-hint = Pindahkan judul ke sumber lain, atau segarkan untuk bertanya lagi ke sumbernya.
maintenance-attention-move = Pindahkan
maintenance-attention-refresh = Segarkan
# Under a title, why it needs attention.
maintenance-trouble-no-source = Sumbernya tidak terpasang
maintenance-trouble-no-chapters = Tidak punya bab
maintenance-trouble-failed-check = Gagal di pengecekan bab baru terakhir

## Maintenance: the last errors

maintenance-errors-heading = Error terakhir
maintenance-errors-none = Tidak ada error sejak Mangarove dimulai.
maintenance-errors-count = { $count ->
   *[other] { $count } error sejak Mangarove dimulai
}
maintenance-errors-hint = Alamat, kunci, dan token tidak ditampilkan, jadi aman dibagikan dalam laporan.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }, { $place }, { $times } kali
# When the time of an error is not known.
maintenance-some-time = suatu waktu
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = judul privat

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file } ditulis oleh Mangarove yang lebih baru (format { $found }, versi ini mengenal { $known }). Yang dipahami versi ini tetap dipakai; file aslinya disimpan sebagai { $copy }.
# $cause is an error in English.
maintenance-file-damaged = { $file } tidak bisa dibaca ({ $cause }), jadi Mangarove dimulai tanpanya.
maintenance-file-damaged-kept = { $file } tidak bisa dibaca ({ $cause }), jadi Mangarove dimulai tanpanya. File itu disimpan sebagai { $copy }.

## Maintenance: texts for the page's script

js-maintenance-backup-making = Membuat cadangan. Dengan pustaka yang besar, ini bisa makan waktu semenit.
js-maintenance-backup-failed = Cadangan tidak bisa dibuat. Suwayomi mungkin sibuk atau down. Silakan coba lagi.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = Cadangan dibuat: { $name }, { $size }. Simpan di tempat aman.
js-maintenance-file-too-big = { $name } berukuran { $size }, lebih besar dari batas cadangan.
js-maintenance-checking = Mengecek { $name }…
js-maintenance-not-sent = File tidak bisa dikirim. Silakan coba lagi.
js-maintenance-too-large = File ini terlalu besar untuk sebuah cadangan.
js-maintenance-no-answer = Suwayomi tidak merespons. Silakan coba lagi.
js-maintenance-readable = { $name } adalah cadangan yang bisa dibaca Suwayomi.
# $list is a list of names.
js-maintenance-missing-sources = Sumber yang dipakai tapi tidak terpasang: { $list }. Judulnya kembali, tapi tidak mendapat bab baru sampai sumbernya dipasang.
js-maintenance-missing-trackers = Pelacak yang dipakai tapi belum masuk: { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = Menunggu dimulai
js-maintenance-step-categories = Memulihkan kategori
js-maintenance-step-manga = Memulihkan judul
js-maintenance-step-meta = Memulihkan data aplikasi
js-maintenance-step-settings = Memulihkan pengaturan
js-maintenance-step-other = Memulihkan
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }: { $done } dari { $total }…
js-maintenance-restored = Cadangan sudah dipulihkan.
js-maintenance-restore-failed = Pemulihan gagal di tengah jalan. Yang sudah dipulihkan tetap ada.
js-maintenance-sending = Mengirim cadangan…
js-maintenance-restore-not-started = Pemulihan tidak bisa dimulai. Silakan coba lagi.
js-maintenance-cleared-images = Gambar dalam cache sudah dibersihkan.
js-maintenance-cleared-browser = Cookie dan cache browser bawaan sudah dibersihkan.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = Mencari…
js-maintenance-version-failed = Tidak bisa mencari versi yang lebih baru. Suwayomi mungkin tidak terhubung ke internet.
js-maintenance-newest = Ini versi terbaru.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = Versi yang lebih baru sudah rilis: { $tag }.{ " " }
js-maintenance-what-is-new = Apa yang baru
js-maintenance-covers-again = Sampul dibuat ulang saat kamu menjelajah.

## Downloads: the page

downloads-title = Unduhan
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = Otomatisasi
downloads-stored-heading = Di server
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove berhenti mengunduh otomatis. { $why } Ubah batasnya di { $link }.
downloads-own = { $count ->
   *[other] Mangarove mengunduh { $count } bab di antaranya secara otomatis.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
   *[other] Mangarove mengunduh { $count } bab di antaranya secara otomatis, dari maksimal { $limit }.
}
# $free and $total are sizes such as 120 GB.
downloads-disk = Disk masih kosong { $free } dari { $total }.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = Disk masih kosong { $free } dari { $total }, { $warning }.
downloads-disk-nearly-full = hampir penuh
downloads-stored-none = Tidak ada bab yang diunduh.
downloads-stored-summary = { $count ->
   *[other] { $count } bab
} dari { $titles ->
   *[other] { $titles } judul
}, { $read } di antaranya sudah dibaca.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = Hapus
downloads-delete-read-confirm = { $count ->
   *[other] Hapus { $count } bab yang sudah kamu baca? Yang dimarkahi tetap disimpan.
}
downloads-delete-read-title = Hapus bab yang sudah dibaca
downloads-delete-read = Hapus yang dibaca
downloads-delete-all-confirm = { $count ->
   *[other] Hapus semua { $count } bab dari server?
}
downloads-delete-all-title = Hapus semua unduhan
downloads-delete-all = Hapus semua
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count ->
       *[other] { $count } bab
    }
   *[other] { $count ->
       *[other] { $count } bab, { $read } sudah dibaca
    }
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = Hapus bab yang sudah dibaca dari { $title }?
downloads-title-delete-read-label = Hapus bab yang sudah dibaca dari { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-read = Dibaca
downloads-title-delete-all-confirm = Hapus semua bab yang diunduh dari { $title }?
downloads-title-delete-all-label = Hapus semua unduhan { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-all = Semua

## Downloads: new chapters

downloads-new-heading = Bab baru
downloads-new-who = Siapa yang mengunduh bab baru secara otomatis
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] Ada dua hal yang mengunduh bab secara otomatis. { $suwayomi } bisa mengunduh bab baru begitu pengecekan menemukannya, untuk kategori yang dipilih di sini. Ini pengaturan Suwayomi, jadi juga berlaku di sana. { $mangarove } bisa terus mengunduh bab berikutnya saat kamu membaca, di { $link } (sekarang mati).
   *[other] Ada dua hal yang mengunduh bab secara otomatis. { $suwayomi } bisa mengunduh bab baru begitu pengecekan menemukannya, untuk kategori yang dipilih di sini. Ini pengaturan Suwayomi, jadi juga berlaku di sana. { $mangarove } terus mengunduh { $ahead } bab berikutnya saat kamu membaca, di { $link }.
}
downloads-new-suwayomi = Suwayomi mengunduh bab baru
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = Seperti biasa
downloads-include-always = Selalu
downloads-include-never = Tidak pernah

## Downloads: the queue

downloads-queue-empty = Tidak ada yang menunggu.
downloads-queue-waiting = { $count } menunggu
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count } menunggu, { $failed }
downloads-queue-failed = { $count } gagal
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. Dijeda.
downloads-queue-pause = Jeda
# Starts the paused queue again.
downloads-queue-resume = Lanjutkan
downloads-queue-retry-all = Coba semua lagi
# The button that confirms, in the question before it.
downloads-queue-clear-yes = Kosongkan
downloads-queue-clear-confirm = { $count ->
    [1] Keluarkan { $count } bab dari antrean?
   *[other] Keluarkan semua { $count } bab dari antrean?
}
downloads-queue-clear = Kosongkan
downloads-queue-hint = Buka judul untuk menyimpan bab ke server.
downloads-queue-first-title = Unduh ini dulu
downloads-queue-first = Dulukan
downloads-queue-cancel-title = Batalkan semua dari judul ini
downloads-queue-cancel-label = Batalkan semua dari { $title }
# After the name of a chapter that failed to download.
downloads-item-failed = · gagal
downloads-item-failed-after = { $tries ->
   *[other] · gagal setelah { $tries } percobaan
}
downloads-item-retry = Coba lagi
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = Lebih awal: { $chapter }
downloads-item-later = Lebih akhir: { $chapter }
downloads-item-cancel = Batalkan { $chapter }

## Downloads: texts for the page's script

js-downloads-not-done = Itu tidak berhasil. Silakan coba lagi.

## Duplicates: the list

duplicates-title = Duplikat
duplicates-intro = Judul yang mungkin ada dua kali di pustaka kamu, biasanya dari dua sumber. Progres jadi terpisah, dan keduanya dicek untuk bab baru. Bandingkan lalu simpan satu: yang sudah dibaca ikut pindah.
duplicates-none = Sepertinya tidak ada judul yang ada dua kali di pustaka kamu.
# Why titles are thought to be the same.
duplicates-same-name = Nama sama
duplicates-by-anilist = Nama lain cocok, menurut AniList
duplicates-similar = Nama mirip, kurang pasti
duplicates-no-source = Sumber tidak terpasang
duplicates-unread = { $count } belum dibaca
duplicates-compare = Bandingkan
# Marks a group as not being the same title.
duplicates-dismiss = Bukan yang sama

## Duplicates: comparing

duplicates-compare-title = Bandingkan
duplicates-nothing-to-compare = Tidak ada yang dibandingkan
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = Pilih dua sampai enam judul dari pustaka kamu di { $link }.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = Buka bab
duplicates-open-from-each = dari masing-masing
# Labels of the facts about each title.
duplicates-fact-source = Sumber
duplicates-fact-status = Status
duplicates-fact-author = Pengarang
duplicates-fact-chapters = Bab
duplicates-fact-newest = Terbaru
duplicates-fact-missing = Tidak ada
duplicates-fact-read = Sudah dibaca
duplicates-fact-bookmarked = Dimarkahi
duplicates-fact-downloaded = Diunduh
# The source of a title is not installed.
duplicates-not-installed = Tidak terpasang
duplicates-author-unknown = Tidak diketahui
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = Tidak ada
duplicates-more-gaps = dan { $count } celah lagi
duplicates-date-unknown = tanggal tidak diketahui
duplicates-today = hari ini
duplicates-yesterday = kemarin
duplicates-days-ago = { $count ->
   *[other] { $count } hari lalu
}
duplicates-months-ago = { $count ->
   *[other] { $count } bulan lalu
}
duplicates-years-ago = { $count ->
   *[other] { $count } tahun lalu
}
duplicates-open = Buka { $chapter }
duplicates-no-chapter = Tidak ada bab { $number } di sini
duplicates-keep-this = Simpan yang ini

## Duplicates: keeping one

duplicates-keep-title = Simpan satu
duplicates-keep-heading = Simpan yang ini?
duplicates-keep-counts = { $count ->
   *[other] { $count } bab, { $read } sudah dibaca
}
# A title merged into the one kept, and its source.
duplicates-from = Dari { $title } ({ $source })
duplicates-from-no-source = Dari { $title } (sumber tidak terpasang)
duplicates-plan-read = Bab yang akan ditandai sudah dibaca: { $count }.
duplicates-plan-started = Bab yang sudah dimulai dan tetap di halamannya: { $count }.
duplicates-plan-bookmarked = Markah yang ikut pindah: { $count }.
duplicates-plan-leaves = Kategorinya ikut pindah, dan judul itu keluar dari pustaka kamu.
duplicates-plan-nothing-unread = Tidak ada yang sudah dibaca menjadi belum dibaca.
duplicates-keep-no-chapters = Judul ini tidak punya bab, jadi tidak ada yang bisa digabungkan ke dalamnya. Simpan yang lain.
duplicates-delete-downloads = { $count ->
   *[other] Hapus juga { $count } bab yang diunduh dari judul lainnya. Kalau tidak, bab itu tetap di server.
}

## Duplicates: texts for the page's script

js-duplicates-none = Sepertinya tidak ada judul yang ada dua kali di pustaka kamu.
