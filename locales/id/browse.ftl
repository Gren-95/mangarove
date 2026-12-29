# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = Jelajahi
# The label of the search buttons, for screen readers.
browse-search = Cari
browse-back = Kembali
# The button that opens the page of installed sources.
browse-manage = Kelola sumber
browse-manage-hint = Tambah sumber, nyalakan dan matikan, ubah pengaturannya, atau hapus
browse-search-all = Cari di semua sumber
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = Judul terbaru
browse-latest-hint = Yang terakhir ditambahkan atau diperbarui sumbermu
browse-latest-none = Tidak ada sumbermu yang menampilkan judul terbaru, atau tidak ada yang merespons sekarang.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = Sembunyikan dewasa
browse-hide-mature-hint = Lewati sumber khusus dewasa
browse-hide-source = Lewati { $source } di Judul terbaru
browse-saved = Pencarian tersimpan
browse-no-sources = Belum ada sumber
browse-no-sources-text = Sumber adalah situs asal judul-judul. Setiap sumber ada di dalam ekstensi, dan ekstensi berasal dari repositori.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
   *[other] { $count } sumber tidak merespons
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = Setiap sumber sesekali ditanya apakah masih merespons.
browse-only-answering = Hanya yang merespons
browse-checking = Mengecek…
browse-check-now = Cek sekarang
# While a search through every source runs; the page counts up as they answer.
browse-searching = Mencari di { $count } sumber

## Source updates, at the top of Browse

browse-up-to-date = Semua sumber sudah terbaru.
browse-updates = { $count ->
   *[other] { $count } pembaruan sumber
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = Dicek { $when }.
browse-not-looked = Belum mencari pembaruan sejak Mangarove dimulai.
browse-look-hint = Tanyakan versi baru ke toko ekstensi
browse-look-now = Cek sekarang
browse-update-all = Perbarui semua
# The state of one source update.
browse-update-waiting = Menunggu
browse-update-running = Memperbarui…
browse-update-failed = Gagal
browse-try-again = Coba lagi
browse-update-available = Ada pembaruan
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi masih sibuk dengan sumber ini; coba lagi nanti
browse-obsolete = { $count ->
   *[other] { $count } ekstensi tidak lagi mendapat pembaruan
}
browse-obsolete-text = Saat situsnya berubah, ekstensi ini rusak permanen. Pindahkan judulnya ke sumber lain.
browse-move-all = Pindahkan semua
browse-move = Pindahkan
browse-obsolete-unused = Tidak ada judul di pustaka kamu yang memakainya.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = Kecocokan
browse-exact = Cocok persis
browse-all-results = Semua hasil
browse-in-library = Di pustaka kamu
browse-show = Tampilkan
browse-show-all = Semua
browse-show-owned = Di pustaka
browse-show-not-owned = Bukan di pustaka
browse-elsewhere = Di pustakamu dari sumber lain
browse-hide = Sembunyikan saat menjelajah
browse-hide-title = Sembunyikan { $title } saat menjelajah
browse-hide-dupes = Sembunyikan duplikat
browse-hide-dupes-hint = Lewati judul yang sudah kamu punya dari sumber lain
browse-show-hidden = Tampilkan yang disembunyikan
# Under a title found under another of its names.
browse-other-name = Nama lain, menurut AniList
browse-saved-remove = Hapus pencarian tersimpan { $name }
browse-remove = Hapus

## One source

browse-check = Cek
browse-check-hint = Tanyakan sekarang apakah sumber ini merespons
browse-move-source = Pindahkan semua judul
browse-move-source-hint = Pindahkan setiap judul di pustaka kamu dari sumber ini ke sumber lain
# For screen readers: the tabs Popular and Latest.
browse-lists = Daftar
browse-popular = Populer
browse-latest = Terbaru
browse-search-source = Cari di { $source }
browse-filters = Filter
browse-filters-count = Filter ({ $count })
browse-save-search = Simpan pencarian
browse-save-search-hint = Simpan pencarian ini beserta filternya dengan sebuah nama, untuk semua perangkat
# $filters are the names of the filters, as the source calls them.
browse-lost = Sumber ini tidak lagi punya beberapa filter dari pencarian tersimpan, jadi filter itu diabaikan: { $filters }.
browse-asking = Meminta judul dari { $source }
browse-no-exact-page = Tidak ada yang cocok persis di halaman ini. { $count } hasil yang kurang cocok ada di Semua hasil.
browse-nothing = Tidak ada hasil. Coba lebih sedikit kata.
browse-nothing-here = Sumber ini tidak punya apa-apa untuk ditampilkan di sini.
# For screen readers: the links to other pages of results.
browse-pages = Halaman
browse-previous = Sebelumnya
browse-more = Judul lainnya
browse-next = Berikutnya
browse-loading = Memuat
browse-clear = Hapus
browse-show-results = Tampilkan hasil

## Sources: installed extensions, adding them, and repositories

sources-title = Sumber
sources-tab-installed = Terpasang
sources-add = Tambah sumber
sources-repos = Repositori
sources-browse = Jelajahi
sources-settings = Pengaturan
sources-remove = Hapus
sources-cancel = Batal
sources-no-extensions = Belum ada ekstensi yang terpasang. Sumber ada di dalam ekstensi.
sources-installed-text = Setiap ekstensi berisi satu sumber atau lebih. Sumber yang dimatikan tetap terpasang, tapi tidak muncul di Jelajahi.
sources-titles = { $count ->
    [0] Tidak ada judul di pustaka kamu
   *[other] { $count } judul di pustaka kamu
}
# $repo is the name or address of a repository.
sources-from = Dari { $repo }
sources-obsolete = Tidak lagi mendapat pembaruan
# Opens the list of sources of one extension.
sources-own = { $count ->
    [1] Sumbernya
   *[other] { $count } sumber
}
sources-switch-on = Nyalakan { $source }
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] Tidak ada judul
   *[other] { $count } judul
}
sources-remove-warning = { $titles } di pustaka kamu memakai { $extension }. Tanpanya, judul itu tidak mendapat bab baru, dan bab yang belum diunduh tidak bisa dibuka. Pindahkan dulu ke sumber lain.
sources-move-first = Pindahkan dulu
sources-remove-anyway = Tetap hapus
sources-in-use = { $count ->
   *[other] { $count } judul di pustaka kamu memakainya. Pindahkan dulu, atau tetap hapus.
}
sources-remove-failed = Tidak terhapus. Kata Suwayomi: { $cause }
sources-failed = Itu tidak berhasil. Kata Suwayomi: { $cause }

## Adding sources

sources-need-repo = Perlu repositori dulu
sources-need-repo-text = Sumber ada di dalam ekstensi, dan ekstensi berasal dari repositori: daftar yang dikelola orang lain. Tambahkan satu, dan isinya akan muncul di sini.
sources-add-repo = Tambah repositori
sources-search = Cari ekstensi
sources-language = Bahasa
sources-languages-in-use = Bahasa yang kamu pakai
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = Bahasa yang kamu pakai ({ $languages })
sources-all-languages = Semua bahasa
sources-found = { $count ->
   *[other] { $count } ekstensi
}
sources-found-left-out = { $count ->
   *[other] { $count } ekstensi
}. { $left } dengan peringatan konten tidak ditampilkan.
sources-hide-warned = Sembunyikan peringatan konten
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = Repositori tidak merespons barusan, jadi daftar ini mungkin sudah lama. { $cause }
sources-look-timeout = tidak ada jawaban dalam 30 detik
sources-nothing-offered = Repositori belum menawarkan apa pun. Cek lagi nanti, atau periksa alamatnya di Repositori.
sources-nothing-fits = Tidak ada yang cocok. Coba lebih sedikit kata, atau Semua bahasa.
sources-page = Halaman { $page } dari { $pages }
sources-warning = Peringatan konten
sources-warning-adults = Judulnya hanya untuk dewasa
sources-warning-some-adults = Sebagian judulnya hanya untuk dewasa
# That an extension is installed.
sources-installed = Terpasang
sources-install = Pasang
sources-install-failed = Gagal dipasang. Kata Suwayomi: { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi tidak memasangnya. Repositorinya mungkin sudah tidak punya ekstensi ini: cari versi baru lalu coba lagi.
sources-install-unread = Sudah terpasang, tapi sumbernya tidak bisa dibaca: { $cause }
sources-languages-question = Terpasang. Ekstensi ini punya sumber dalam { $count } bahasa. Mana yang kamu mau?
sources-languages-others = Yang lain tetap terpasang tapi dimatikan. Kamu bisa mengubahnya nanti di Terpasang.
sources-switch-on-chosen = Nyalakan
sources-browse-popular = Jelajahi yang populer
sources-open = Buka
sources-choose-language = Pilih setidaknya satu bahasa.

## The settings of one source

sources-settings-text = Pengaturan sumber ini, disimpan di Suwayomi. Setiap perubahan langsung tersimpan.
sources-no-settings = Sumber ini tidak punya pengaturan.
sources-not-saved = Tidak tersimpan. Kata Suwayomi: { $cause }

## Repositories

sources-repo-warning = Sumber ada di dalam ekstensi, dan ekstensi berasal dari repositori. Ekstensi adalah kode yang ditulis orang lain, dan berjalan di server, tempat Suwayomi berada. Hanya tambahkan repositori yang kamu percaya.
sources-repo-no-suggestions = Mangarove tidak menyarankan repositori apa pun. Alamat repositori biasanya berakhiran index.min.json.
sources-repo-before = Sebelum kamu menambahkannya
sources-repo-used = { $count ->
    [0] Tidak ada ekstensimu yang berasal dari sini
   *[other] { $count } ekstensimu berasal dari sini
}
sources-repo-remove-hint = Hapus repositori ini
sources-repo-what = Apa itu repositori?
sources-repo-add-label = Tambah repositori lewat alamatnya
sources-repo-add = Tambah
sources-repo-understood = Saya mengerti bahwa ekstensi adalah kode dari orang lain, yang berjalan di server.
sources-repo-not-address = Itu bukan alamat web. Alamat repositori diawali https://
sources-repo-added-already = Repositori itu sudah ditambahkan.
sources-repo-unreadable = Suwayomi tidak bisa membaca repositori di alamat itu. Katanya: { $cause }

## Names of the languages of extensions

sources-lang-many = Banyak bahasa
sources-lang-en = Inggris
sources-lang-es = Spanyol
sources-lang-es-419 = Spanyol (Amerika Latin)
sources-lang-fr = Prancis
sources-lang-de = Jerman
sources-lang-it = Italia
sources-lang-pt = Portugis
sources-lang-pt-br = Portugis (Brasil)
sources-lang-ru = Rusia
sources-lang-uk = Ukraina
sources-lang-pl = Polandia
sources-lang-tr = Turki
sources-lang-ar = Arab
sources-lang-ja = Jepang
sources-lang-ko = Korea
sources-lang-zh = Mandarin
sources-lang-zh-hans = Mandarin (sederhana)
sources-lang-zh-hant = Mandarin (tradisional)
sources-lang-id = Indonesia
sources-lang-vi = Vietnam
sources-lang-th = Thai

## Moving one title to another source

moving-title = Pindahkan ke sumber lain
# $title is the title being moved.
moving-heading = Pindahkan { $title }
moving-text = Pilih judul yang sama di sumber lain. Bab yang sudah dibaca, markah, dan kategori ikut pindah.
moving-look-for = Judul yang dicari
# $names are other names of the title, from AniList.
moving-other-names = Kalau nama ini tidak menemukan apa pun, juga mencari { $names }.
moving-to-itself = Judul tidak bisa dipindahkan ke dirinya sendiri
moving-no-chapters-short = Sumber baru tidak punya bab
moving-confirm = Pindahkan judul ini?
# Above the old and the new title.
moving-from = Dari
moving-to = Ke
moving-not-installed = Sumber tidak terpasang
moving-chapters = { $count } bab
moving-plan-read = Bab yang akan ditandai sudah dibaca: { $count }. Sudah dibaca di sumber lama: { $read }.
moving-plan-started = Bab yang sudah dimulai dan tetap di halamannya: { $count }.
moving-plan-bookmarks = Markah yang ikut pindah: { $count }.
moving-plan-leaves = Judul lama keluar dari pustaka kamu. Bab yang sudah diunduh dari sana tetap di server.
moving-no-chapters = Sumber baru tidak punya bab untuk judul ini, jadi judul ini tidak bisa dipindahkan ke sana.
moving-use-in-list = Pakai yang ini di daftar pemindahan
moving-move = Pindahkan judul

## Moving many titles at once

moving-many-title = Pindahkan judul
moving-many-heading = { $count ->
   *[other] Pindahkan { $count } judul ke sumber lain
}
moving-many-none = Tidak ada judul untuk dipindahkan.
# $titles are the first five titles.
moving-titles-and-more = { $titles } dan { $count } lainnya
moving-sources-order = Cari di sumber-sumber ini, dengan urutan ini
moving-sources-order-text = Setiap judul dicari di sumber pertama; kalau tidak ada, di sumber berikutnya. Tidak ada yang dipindahkan sebelum kamu menyetujuinya.
moving-source-up = Pindahkan { $source } ke atas
moving-source-down = Pindahkan { $source } ke bawah
moving-look = Cari judulnya
moving-list-title = Memindahkan judul
moving-list-empty = Tidak ada yang sedang dipindahkan. Pilih judul di pustaka lalu pilih Pindahkan.
moving-list-count = { $count ->
   *[other] { $count } judul.
}
moving-list-looking = Mencari { $count } lagi.
moving-list-summary = { $moved } dipindahkan, { $check } perlu dicek, { $missing } tidak ditemukan, { $failed } gagal, { $skipped } dilewati.
moving-accept-sure = Setujui { $count } yang cocok persis dan mempertahankan semua bab
moving-clear = Kosongkan daftar
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, { $chapters } bab, { $read } sudah dibaca
moving-looking = Mencari…
moving-did-not-move = Tidak dipindahkan: { $why }
moving-skipped = Dilewati
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, { $chapters } bab
moving-candidate-author = { $source }, { $chapters } bab, { $author }
moving-similar = Nama yang mirip
moving-missing = { $count } bab tidak ada
moving-other-matches = { $count ->
   *[other] { $count } kecocokan lain
}
moving-moving = Memindahkan…
moving-moved = Dipindahkan
moving-no-match = Tidak ada yang cocok
moving-accept = Setujui
moving-choose-another = Pilih yang lain
moving-by-hand = Cari manual
moving-skip = Lewati
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = Tidak ditemukan. { $errors }
moving-not-in-sources = Tidak ada judul dengan nama ini di sumber yang dipilih
moving-gone = Judul ini sudah hilang dari Suwayomi
moving-source-no-answer = { $source }: tidak merespons

## Texts for scripts

js-browse-failed = Itu tidak berhasil. Silakan coba lagi.
js-browse-loading = Memuat judul lainnya
js-browse-the-end = Tidak ada judul lagi
js-browse-hidden = Disembunyikan saat menjelajah. Tetap muncul saat memindahkan judul.
js-browse-source-hidden = Dilewati di Judul terbaru. Tampilkan yang tersembunyi untuk mengembalikannya.
js-browse-searched = Sudah mencari di { $done } dari { $total } sumber
js-browse-found-in = Ditemukan di { $count } dari { $total } sumber
js-browse-no-exact = Tidak ada yang cocok persis
js-browse-nothing = Tidak ada hasil. Coba lebih sedikit kata.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
   *[other] { $count } hasil yang kurang cocok ada di Semua hasil
}
js-browse-no-answer = { $count } tidak merespons
js-browse-no-filters = Sumber ini tidak punya filter.
js-browse-filters-failed = Filter gagal dimuat. Tutup ini lalu coba lagi.
js-browse-checking = Mengecek…
js-browse-save-as = Simpan pencarian ini sebagai:
js-browse-save = Simpan
js-browse-updating = Memperbarui…
js-browse-installing = Memasang…
js-browse-installed = Terpasang
js-browse-try-again = Coba lagi
js-browse-choose-language = Pilih setidaknya satu bahasa.
js-browse-remove-extension = Hapus { $name }?
js-browse-remove = Hapus
js-browse-saving = Menyimpan…
js-browse-saved = Tersimpan
js-browse-adding = Menambahkan…
js-browse-add = Tambah
js-browse-remove-repo = Hapus repositori ini?
js-browse-remove-repo-used = { $count ->
    [1] Hapus repositori ini? Ekstensi yang berasal dari sini tetap ada, tapi tidak lagi mendapat pembaruan.
   *[other] Hapus repositori ini? { $count } ekstensi yang berasal dari sini tetap ada, tapi tidak lagi mendapat pembaruan.
}
js-browse-choose-source = Pilih setidaknya satu sumber.
