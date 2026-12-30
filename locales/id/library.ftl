# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = Pustaka
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
   *[other] Cari di { $count } judul
}
library-search-label = Cari judul
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = Semua
library-categories = Kategori
library-edit-categories = Edit kategori
library-select = Pilih
library-select-hint = Pilih beberapa judul untuk diubah sekaligus
library-favourites = Favorit
library-other-titles = Judul lain
library-favourite = Favoritkan
library-favourite-hint = Tandai semua judul terpilih sebagai favorit
library-unfavourite = Hapus favorit
library-unfavourite-hint = Hapus tanda favorit dari semua judul terpilih
library-unread = Belum dibaca
library-not-started = Belum dimulai
library-downloaded = Diunduh
# Name of the filter menu of publishing status.
library-status = Status
# Name of the filter menu of sources.
library-source = Sumber
library-tags = Tag
library-sort-by = Urutkan
library-sort-recent = Terakhir dibaca
library-sort-unread = Paling banyak belum dibaca
library-sort-added = Ditambahkan
library-sort-title = Judul

## The covers

library-duplicates = { $count ->
    [1] Satu judul mungkin ada dua kali di pustaka kamu
   *[other] { $count } judul mungkin ada dua kali di pustaka kamu
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count } diunduh
library-tags-hint = Ketuk sekali untuk judul dengan tag, sekali lagi untuk judul tanpa tag itu.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = Judul terpilih
library-select-all = Pilih semua judul yang ditampilkan
library-all-shown = Semua yang tampil
library-mark-read-hint = Tandai semua bab sudah dibaca
library-mark-read = Dibaca
library-mark-unread-hint = Tandai semua bab belum dibaca
library-mark-unread = Belum dibaca
library-download-hint = Unduh bab yang belum dibaca
library-download = Unduh
library-delete-downloads-hint = Hapus bab yang diunduh
library-delete-downloads = Hapus unduhan
library-refresh-hint = Minta bab baru ke sumber
library-refresh = Segarkan
library-move-hint = Pindahkan ke sumber lain
library-move = Pindahkan
library-compare-hint = Bandingkan dua sampai enam judul berdampingan
library-compare = Bandingkan
library-remove-hint = Hapus dari pustaka
library-remove = Hapus
library-done = Selesai
library-categories-hint = Untuk setiap judul terpilih. Kotak yang setengah dicentang: hanya sebagian yang memilikinya.
library-download-text = Bab berikutnya yang belum dibaca dari setiap judul terpilih.
library-next-5 = 5 berikutnya
library-next-10 = 10 berikutnya
library-all-unread = Semua yang belum dibaca

## An empty library, and searches that find nothing

library-empty = Pustaka kamu kosong
library-empty-text = Cari judul di sumber kamu lalu tambahkan, atau pulihkan pustaka yang dulu kamu punya.
library-find = Cari judul di Jelajahi
library-restore = Dulu punya pustaka? Pulihkan cadangan Suwayomi di halaman Suwayomi sendiri, di Settings, Backup.
library-none-filtered = Tidak ada judul yang cocok dengan filter ini.
library-none = Tidak ada judul yang cocok. Coba lebih sedikit kata atau kategori lain.

## Publishing status of a title, from its source

status-ongoing = Berlanjut
status-completed = Tamat
status-hiatus = Hiatus
status-cancelled = Dibatalkan
status-licensed = Berlisensi
status-unknown = Status tidak diketahui

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = Belum dibaca
library-chapters-bookmarked = Dimarkahi
library-chapters-downloaded = Diunduh
library-chapters-device = Di perangkat ini
library-chapters-by-source = Urutan sumber
library-chapters-by-number = Nomor
library-chapters-by-date = Tanggal unggah

## Texts the library's script fills in

js-library-selected = { $n } dipilih
js-library-undo = Urungkan
js-library-undo-failed = Gagal mengurungkan.
js-library-failed = Itu tidak berhasil. Silakan coba lagi.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
   *[other] { $count } judul tidak bisa diubah: { $reason }
}
js-library-not-refreshed = { $count ->
   *[other] { $count } judul tidak bisa disegarkan: { $reason }
}
js-library-not-removed = { $count ->
   *[other] { $count } judul tidak bisa dihapus: { $reason }
}
js-library-not-queued = { $count ->
   *[other] { $count } judul tidak bisa dimasukkan ke antrean: { $reason }
}
js-library-mark-read-question = { $count ->
   *[other] Tandai semua bab dari { $count } judul sudah dibaca?
}
js-library-mark-read = Tandai sudah dibaca
js-library-mark-unread-question = { $count ->
   *[other] Tandai semua bab dari { $count } judul belum dibaca?
}
js-library-mark-unread = Tandai belum dibaca
js-library-delete-question = { $count ->
   *[other] Hapus bab yang diunduh dari { $count } judul dari server?
}
js-library-delete = Hapus
js-library-compare-count = Pilih dua sampai enam judul untuk dibandingkan.
js-library-refreshing = { $count ->
   *[other] Menyegarkan { $count } judul di latar belakang. Menu menunjukkan sejauh mana prosesnya.
}
js-library-removed = { $count ->
   *[other] { $count } judul dihapus dari pustaka.
}
# $name is the category.
js-library-added-to = { $count ->
   *[other] { $count } judul ditambahkan ke { $name }.
}
js-library-removed-from = { $count ->
   *[other] { $count } judul dihapus dari { $name }.
}
js-library-downloading = { $count ->
   *[other] Mengunduh untuk { $count } judul. Lihat Unduhan.
}
library-continue-reading = Lanjutkan membaca
library-resume-unread = { $count } bab belum dibaca

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = Selesai
finished-title = Judul yang selesai
finished-count = { $count ->
   *[other] { $count } judul yang selesai bisa pindah ke { $shelf }
}
finished-explain = Semuanya sudah kamu baca dan sudah tamat. Judul ini keluar dari kategorinya sekarang.
finished-why = Kamu sudah membaca semuanya, dan judul ini sudah tamat.
# A hint on the button that moves one title.
finished-leaves = Judul ini keluar dari kategorinya sekarang
finished-move = Pindahkan ke { $shelf }
finished-moved = Dipindahkan ke { $shelf }.
finished-stay = Biarkan di sini
finished-stay-all = Biarkan semua di tempatnya
