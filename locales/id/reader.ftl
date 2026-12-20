# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = Kembali
reader-chapters = Bab
reader-auto = Gulir otomatis
# Tooltip; (s) is the key for it.
reader-auto-key = Gulir otomatis (s)
reader-bookmark = Markahi bab ini
# Tooltip of the bookmark button.
reader-bookmark-short = Markahi bab
reader-keep = Simpan di perangkat ini
reader-full = Layar penuh
# Tooltip; (f) is the key for it.
reader-full-key = Layar penuh (f)
reader-settings = Pengaturan
reader-previous = Bab sebelumnya
reader-next = Bab berikutnya
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = Bab dan halaman
# Tooltip of the page count; (c) is the key for it.
reader-count-key = Bab (c)

## At the end of the last chapter

reader-end-finished = Kamu sudah selesai membaca judul ini.
reader-end-latest = Itu bab terbaru.

## Pages and chapters that did not load

reader-failed-page = Halaman yang gagal dimuat
reader-try-again = Coba lagi
reader-try-all-again = Coba semua lagi
reader-stuck = Bab berikutnya gagal dimuat.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = Menggulir otomatis
reader-auto-stop = Berhenti menggulir
# Tooltips; the key is in brackets.
reader-auto-stop-key = Berhenti (s)
reader-slower = Lebih lambat
reader-slower-key = Lebih lambat (-)
reader-faster = Lebih cepat
reader-faster-key = Lebih cepat (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = Membaca di sini
reader-hint-bars = Ketuk halaman untuk menampilkan atau menyembunyikan bilah.
reader-hint-count = Ketuk penghitung halaman untuk melihat daftar bab.
reader-hint-gear = Ikon roda gigi berisi pengaturan dan opsi menyimpan bab di perangkat ini.
reader-hints-done = Mengerti

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = Ke halaman, simpan atau bagikan halaman (g)
reader-page = Halaman
reader-close = Tutup
reader-go-to-page = Ke halaman
reader-go = Buka
reader-save-page = Simpan halaman ini
reader-share-page = Bagikan halaman ini
reader-page-error = Halaman tidak bisa diambil. Silakan coba lagi.

## Keyboard shortcuts, the list opened with ?

reader-keys = Pintasan keyboard
reader-key-next = Bab berikutnya
reader-key-previous = Bab sebelumnya
reader-key-turn = Di mode halaman: balik halaman
reader-key-down = Gulir ke bawah
reader-key-zoom = Perbesar, perkecil, kembalikan
reader-key-auto = Gulir otomatis, atau berhenti
reader-key-speed = Saat gulir otomatis: lebih cepat, lebih lambat
reader-key-chapters = Bab
reader-key-page = Ke halaman
reader-key-full = Layar penuh
reader-key-bookmark = Markahi bab
reader-key-back = Kembali ke judul
reader-key-list = Daftar ini
reader-zoom-note = Bisa juga zoom dengan dua jari, ketuk dua kali, atau Ctrl dan roda mouse.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = Grup tanpa nama
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = Juga dari
# Description of a page picture for screen readers.
reader-page-alt = Halaman { $page } dari { $total }
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = Bab { $first } tidak ada di sumber ini.
reader-gap-many = Bab { $first } sampai { $last } tidak ada di sumber ini.
reader-other-sources = Cari di sumber lain

## A chapter that did not open

reader-source-said = Kata sumbernya: { $cause }
reader-update-offer = Ada pembaruan untuk sumber ini. Biasanya itu memperbaikinya.
reader-update = Perbarui
reader-refresh = Segarkan daftar bab
reader-open-title = Buka judul
reader-move = Pindahkan ke sumber lain
# Back to the title's page.
reader-title = Judul
reader-library = Ke pustaka
reader-skip = Lompat ke bab setelahnya
reader-refresh-on-title = Segarkan daftar bab di halaman judul

## Texts the reader's script fills in

js-reader-page-retrying = Halaman { $n } gagal dimuat. Mencoba lagi…
js-reader-page-failed = Halaman { $n } gagal dimuat
js-reader-page-loading = Memuat halaman { $n }…
js-reader-not-on-device = Bab berikutnya tidak ada di perangkat ini.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }: halaman { $page } dari { $total }, bab
js-reader-count-pair = { $shown }: halaman { $first } dan { $second } dari { $total }, bab
js-reader-bookmarked = Dimarkahi
js-reader-bookmark-removed = Markah dihapus
js-reader-failed = Itu tidak berhasil. Silakan coba lagi.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/mnt
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, halaman { $page } dari { $total }
js-reader-go-to-page = Ke halaman (1 sampai { $total })
