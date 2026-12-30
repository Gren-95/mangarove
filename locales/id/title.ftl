# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = Kembali
# The cover; it opens a larger view.
title-larger-cover = Sampul lebih besar
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = Mulai { $chapter }
title-continue = Lanjut { $chapter }
# Every chapter is read: from the last one again.
title-reread = Baca ulang { $chapter }
title-in-library = Di pustaka
title-remove = Hapus
title-remove-question = Hapus judul ini dari pustaka kamu?
title-add = Tambah ke pustaka
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = Judul ini sepertinya sudah ada di pustaka kamu:
# After a title in that list: the source it is read from.
title-already-from = dari { $source }
title-source-not-installed = sumber tidak terpasang
title-compare = Bandingkan
title-refresh = Segarkan
title-refresh-hint = Minta bab baru ke sumber
title-share = Bagikan
title-share-hint = Bagikan atau salin tautan
title-source-gone = Sumber judul ini sudah tidak terpasang, jadi tidak mendapat bab baru. Pakai Pindahkan untuk memilih sumber lain.

## Tabs: About, Comments, Other

title-tabs = Selengkapnya tentang judul ini
title-tab-about = Tentang
title-tab-comments = Komentar
title-tab-other = Lainnya
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status } di { $source }
title-no-tags = Belum ada tag.
title-tag-in-library = Judul di pustaka kamu dengan tag { $tag }
# A small search button after a tag.
title-tag-in-source = { $tag } di sumber ini
title-tag-in-source-hint = Cari di sumber ini
# Unfolds the tags; $count is how many there are.
title-show-all = Tampilkan semua { $count }
title-show-fewer = Tampilkan lebih sedikit
# Unfold and fold a long text.
title-more = Selengkapnya
title-less = Ringkas
title-no-description = Sumber tidak memberi deskripsi.
title-loading = Memuat…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = Skor, ulasan, dan utas forum bisa diambil dari AniList. Nyalakan di { $link }.
title-comments-off-link = Pengaturan, di Otomatisasi
title-move = Pindahkan ke sumber lain
title-open-at-source = Buka di situs sumber
title-new-cover = Sampul baru
title-new-cover-hint = Ambil sampul yang sekarang dipakai sumber
title-categories = Kategori
title-note = Catatan
title-note-hint = Catatanmu sendiri untuk judul ini
title-edit-note = Edit
title-add-note = Tambah catatan
title-note-example = Misalnya: berhenti di turnamen
title-note-kept = Disimpan di Suwayomi, jadi tampil di semua perangkat. Pencarian pustaka juga mencari di catatan.
title-cancel = Batal
title-save = Simpan
title-done = Selesai
# The larger cover.
title-cover-of = Sampul { $title }
# The name of the file when the cover is saved.
title-cover-file = Sampul { $title }

## Where the text comes from, such as "From AniList"

title-from = Dari { $source }

## AniList: names and facts in the About tab

title-also-called = Juga dikenal sebagai
title-all-names = Semua nama
title-fewer-names = Lebih sedikit nama
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $kind } sejak { $year }, { $status }
    [ky] { $kind } sejak { $year }
    [ks] { $kind }, { $status }
    [ys] Sejak { $year }, { $status }
    [y] Sejak { $year }
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = Cerita dan gambar oleh { $names }
title-facts-story-and-art = Cerita oleh { $story }, gambar oleh { $art }
title-facts-story = Cerita oleh { $names }
title-facts-art = Gambar oleh { $names }
title-more-from-anilist = Selengkapnya dari AniList
title-description = Deskripsi
title-tags = Tag
title-related = Judul terkait
title-similar = Judul serupa
title-search-sources = Cari di sumber kamu
title-name-opens-search = Nama akan membuka pencarian di sumber kamu.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = Skor, ulasan, dan utas forum tentang judul ini. Mencarinya akan mengirim namanya ke AniList.
title-find-on-anilist = Cari di AniList
title-mu-ask = Bab terbaru yang sudah rilis di mana pun, dan grup yang menerjemahkan judul ini. Mencarinya akan mengirim namanya ke MangaUpdates.
title-find-on-mu = Cari di MangaUpdates
# $name is the name that was looked for.
title-anilist-none = AniList tidak mengenal judul bernama { $name }.
title-mu-none = MangaUpdates tidak mengenal judul bernama { $name }.
title-which = Yang mana judulnya?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
   *[other] { $count } bab
}
# After a title found: other names it has.
title-candidate-also = juga { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $kind }, { $year }
title-this-one = Yang ini
title-another-name = Nama lain untuk dicari
title-another-name-mu = Nama lain untuk dicari di MangaUpdates
title-look-for-name = Cari nama ini
title-not-on-anilist = Tidak ada di AniList
title-not-on-mu = Tidak ada di MangaUpdates
title-open-on-anilist = Buka di AniList
title-open-on-mu = Buka di MangaUpdates
title-not-this = Bukan judul ini?
title-marked-not-on-anilist = Ditandai tidak ada di AniList.
title-marked-not-on-mu = Ditandai tidak ada di MangaUpdates.
title-look-again = Cari lagi
title-anilist-down = AniList tidak merespons. Bagian lain Mangarove tetap berfungsi seperti biasa; coba lagi nanti.
title-mu-down = MangaUpdates tidak merespons. Bagian lain Mangarove tetap berfungsi seperti biasa; coba lagi nanti.
title-try-again = Coba lagi

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = Skor rata-rata { $score }
title-readers = { $count } pembaca
title-reviews = Ulasan
title-review = { $score }/100 oleh { $user }
title-review-helpful = { $score }/100 oleh { $user }, { $helpful } dari { $rated } merasa terbantu
title-forum = Forum
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
   *[other] { $replies } balasan, terakhir { $when }
}
title-ago-today = hari ini
title-ago-yesterday = kemarin
title-ago-days = { $count ->
   *[other] { $count } hari lalu
}
title-ago-months = { $count ->
   *[other] { $count } bulan lalu
}
title-no-discussion = Belum ada ulasan atau utas.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = Bab terbaru yang rilis: { $number }.
title-mu-newest-complete = Bab terbaru yang rilis: { $number }, tamat.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, di bab { $newest }.
title-mu-behind-by = Sumbermu tertinggal { $count } bab
title-mu-has-it = Sumbermu sudah punya.
title-mu-no-number = MangaUpdates belum tahu nomor babnya.
# $groups is the list of groups.
title-mu-translated-by = Diterjemahkan oleh { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (sudah tidak)
title-mu-releases = Rilis terbaru
title-mu-release = Bab { $chapter }
title-mu-release-by = Bab { $chapter } oleh { $groups }

## A chapter with no web page

title-not-on-web = Tidak ada di web
title-no-web-page = Tidak ada halaman web untuk bab ini
title-no-web-address = Sumbernya tidak memberi alamat di web.
title-back-to-chapter = Kembali ke bab

## The chapter list

title-chapter-count = { $count ->
   *[other] { $count } bab
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count } ditampilkan
title-newest-first = Terbaru dulu
title-oldest-first = Terlama dulu
title-groups = Grup
title-groups-hint = Pilih dan urutkan grup yang menerjemahkan judul ini
title-next-5 = 5 berikutnya
title-next-5-hint = Unduh 5 bab berikutnya yang belum dibaca
title-all-unread = Semua yang belum dibaca
title-all-unread-hint = Unduh semua bab yang belum dibaca
title-no-chapters = Sumber tidak memberikan bab. Pakai Segarkan untuk meminta lagi.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
   *[other] { $count } bab dari grup yang disembunyikan tidak dicantumkan.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
   *[other] { $count } salinan dari grup lain tidak dicantumkan.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
   *[other] { $count } catatan di antara bab diabaikan.
}
title-show-notes = Tampilkan
title-keep-notes = Selalu cantumkan di sini
title-notes-kept = Catatan di antara bab selalu dicantumkan untuk judul ini.
title-leave-notes-out = Abaikan sesuai pengaturan
title-all-read = Kamu sudah membaca semua bab.
title-none-match = Tidak ada bab yang cocok dengan filter ini.
# Where a chapter is missing.
title-look-elsewhere = Cari di sumber lain

## Order and filters of the chapter list

title-order = Urutan
title-order-by = Urutkan menurut
title-by-source = Menurut urutan sumber
title-by-number = Menurut nomor
title-by-date = Menurut tanggal unggah
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = Belum dibaca
title-filter-bookmarked = Dimarkahi
title-filter-downloaded = Diunduh
title-filter-device = Di perangkat ini
title-select = Pilih
title-select-hint = Pilih beberapa bab untuk diubah sekaligus
title-where-stopped = Terakhir berhenti
title-where-stopped-hint = Gulir ke bab yang akan dibaca berikutnya
# Short for chapter, in the field for a chapter number.
title-chapter-short = Bab
title-go-to-number = Ke nomor bab
title-go-to = Ke bab

## A chapter in the list

title-stopped-at-page = Berhenti di halaman { $page }
title-bookmarked = Dimarkahi
title-on-device = Di perangkat ini
title-on-server = Di server
# A button that marks the chapter read or unread.
title-read-chapter = Dibaca: { $chapter }
title-read-or-unread = Sudah atau belum dibaca
title-more-for = Lainnya untuk { $chapter }

## Choosing several chapters

title-selected = Bab terpilih
title-all-shown = Semua yang tampil
title-all-shown-hint = Pilih semua bab yang ditampilkan
title-read = Dibaca
title-mark-read = Tandai dibaca
title-unread = Belum dibaca
title-mark-unread = Tandai belum dibaca
title-bookmark = Markahi
title-unbookmark = Hapus markah
title-remove-bookmarks = Hapus markah
title-download = Unduh
title-download-to-server = Unduh ke server
title-keep-here = Simpan di sini
title-keep-on-device = Simpan di perangkat ini
title-delete = Hapus
title-delete-from-server = Hapus dari server

## The groups of a title

title-groups-about = Kalau satu bab tersedia dari beberapa grup, bacaan berlanjut dengan grup yang terakhir dibaca. Kalau grup itu tidak punya salinannya, grup pertama di daftar ini yang dipilih. Grup yang disembunyikan tidak muncul di daftar, bacaan, dan hitungan.
# Chapters with no group named by the source.
title-no-group = Grup tanpa nama
title-group-up = Pindahkan { $group } ke atas
title-group-down = Pindahkan { $group } ke bawah
title-reset = Atur ulang

## The menu of a chapter

title-chapter = Bab
title-remove-bookmark = Hapus markah
title-keep-next-5 = Simpan bab ini dan 4 berikutnya di perangkat ini
title-drop-from-device = Hapus dari perangkat ini
title-read-before = Tandai semua bab sebelumnya sudah dibaca

## In scripts

js-title-show-notes = Tampilkan
js-title-hide-notes = Sembunyikan
js-title-failed = Itu tidak berhasil. Silakan coba lagi.
js-title-added = Ditambahkan ke pustaka.
js-title-removed = Dihapus dari pustaka.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }: ditandai sudah dibaca
js-title-done-unread = { $name }: ditandai belum dibaca
js-title-done-bookmark = { $name }: dimarkahi
js-title-done-unbookmark = { $name }: markah dihapus
js-title-done-delete = { $name }: dihapus dari server
js-title-done-download = { $name }: masuk antrean unduhan
js-title-marked-read = { $n ->
   *[other] { $n } bab ditandai sudah dibaca
}
js-title-no-such-chapter = Bab itu tidak ada di sini.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
   *[other] { $n } bab
}
js-title-delete-question = { $n ->
   *[other] Hapus { $n } bab dari server?
}
js-title-delete = Hapus
js-title-download-question = { $n ->
   *[other] Unduh { $n } bab ke server?
}
js-title-download = Unduh
js-title-edit-note = Edit
js-title-add-note = Tambah catatan
js-title-note-saved = Catatan tersimpan
js-title-note-removed = Catatan dihapus
js-title-link-copied = Tautan tersalin
js-title-copy-link = Salin tautan:
js-title-done = Selesai
js-title-new-cover = Sampul sudah diperbarui
js-title-discussion-failed = Diskusi gagal dimuat.
js-title-mu-failed = Info dari MangaUpdates gagal dimuat.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = Tandai sudah dibaca
js-title-unlink-question = Lepas tautan judul ini dari { $name }? Progres tidak akan dikirim ke sana lagi.
js-title-unlink = Lepas tautan
js-title-remove-there-question = Hapus juga dari daftarmu di { $name }?
js-title-remove-there = Hapus juga di sana
js-title-keep-there = Tetap simpan di sana

## Favourites

title-favourite = Favorit
title-favourite-hint = Tandai atau hapus tanda favorit judul ini. Judul tetap di kategorinya.
