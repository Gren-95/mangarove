# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [1] Bab { $first } tidak ada
   *[other] Bab { $first } sampai { $last } tidak ada
}

## Saved searches, under Browse

other-search-needs-name = Pencarian tersimpan perlu nama
other-searches-at-most = Paling banyak { $most } pencarian bisa disimpan

## Favourites

favourites-title = Favorit
favourites-shown-as = Tampilkan favorit
favourites-by-category = Per kategori
favourites-together = Semua jadi satu
favourites-none = Belum ada favorit. Tandai judul dengan bintang di halamannya, atau pilih beberapa di pustaka dengan Pilih.
favourites-suwayomi-note = Favorit disimpan oleh Mangarove. Suwayomi dan aplikasi lainnya tidak menampilkannya.

## The setup walkthrough, on a first start

setup-title = Menyiapkan Mangarove
setup-step = Langkah { $step } dari { $steps }
setup-welcome = Selamat datang di Mangarove
setup-welcome-text = Beberapa pilihan sebelum mulai. Masing-masing sudah punya pilihan awal, dan semuanya bisa diubah nanti di Pengaturan.
setup-device-note = Bahasa dan tema disimpan di perangkat ini, jadi setiap ponsel atau komputer bisa punya pilihannya sendiri.
setup-favourites = Favorit
setup-favourites-text = Tandai judul yang paling kamu suka dengan bintang. Judul itu mendapat baris sendiri di setiap kategori, filter, dan halaman yang mengumpulkannya dari semua kategori, dengan bab baru di urutan pertama. Judul tetap di kategorinya.
setup-other-sites = Detail dari situs lain
setup-other-sites-text = Halaman judul bisa menampilkan diskusi, nama lain, dan detail dari AniList, serta bab terbaru dan grup dari MangaUpdates. Untuk menemukannya, Mangarove mengirim nama judul-judulmu ke situs-situs ini.
setup-ready = Siap
setup-ready-text = Itu saja. Tambahkan sumber di Jelajahi untuk menemukan judul, dan lihat Pengaturan untuk unduhan di muka, pesan soal bab baru, dan lainnya.
setup-back = Kembali
setup-next = Lanjut
setup-finish = Mulai membaca

## Background work: a line in the menu, and pages that wait for it

work-dismiss = Sembunyikan pesan ini
work-refreshing-one = Menyegarkan { $title }
work-refreshing = Menyegarkan judul: { $done } dari { $total }
work-refreshed = { $count ->
   *[other] { $count } judul disegarkan
}
work-refresh-failed = { $count ->
   *[other] { $count } dari { $total } gagal disegarkan: { $reason }
}
work-refresh-failed-one = Gagal disegarkan: { $reason }
work-refresh-failed-named = Gagal disegarkan: { $title }. { $reason }
work-moving = Memindahkan { $title }
work-moving-a-title = Memindahkan judul
work-moved = Dipindahkan ke sumber baru
work-move-failed = Tidak dipindahkan: { $reason }
work-looking = Meminta sumber baru ke repositori
work-looked = Daftar sumber sudah terbaru
work-look-failed = Repositori tidak menjawab: { $reason }
work-downloading = Mengunduh bab: { $done } dari { $total }
work-downloaded = Unduhan selesai
work-wait-details = Mengambil detail dan bab dari { $source }
work-wait-chapters = Mengambil bab dari { $source }
work-wait-note = Ini tetap berjalan meski kamu meninggalkan halaman, dan menu menunjukkan sejauh mana prosesnya.
