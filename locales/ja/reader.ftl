# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = 戻る
reader-chapters = チャプター
reader-auto = 自動スクロール
# Tooltip; (s) is the key for it.
reader-auto-key = 自動スクロール（s）
reader-bookmark = この話をブックマーク
# Tooltip of the bookmark button.
reader-bookmark-short = 話をブックマーク
reader-keep = この端末に保存
reader-full = 全画面
# Tooltip; (f) is the key for it.
reader-full-key = 全画面（f）
reader-settings = 設定
reader-previous = 前の話
reader-next = 次の話
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = チャプターとページ
# Tooltip of the page count; (c) is the key for it.
reader-count-key = チャプター（c）

## At the end of the last chapter

reader-end-finished = この作品を読み終えました。
reader-end-latest = これが最新話です。

## Pages and chapters that did not load

reader-failed-page = 読み込めなかったページ
reader-try-again = 再試行
reader-try-all-again = すべて再試行
reader-stuck = 次の話を読み込めませんでした。

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = 自動スクロール中
reader-auto-stop = スクロールを停止
# Tooltips; the key is in brackets.
reader-auto-stop-key = 停止（s）
reader-slower = 遅く
reader-slower-key = 遅く（-）
reader-faster = 速く
reader-faster-key = 速く（+）

## Hints, shown the first time the reader opens on a device

reader-hints-title = 読み方
reader-hint-bars = ページをタップするとバーの表示・非表示を切り替えます。
reader-hint-count = ページ数をタップするとチャプター一覧を開きます。
reader-hint-gear = 歯車から設定と、この端末への話の保存ができます。
reader-hints-done = OK

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = ページへ移動、保存、共有（g）
reader-page = ページ
reader-close = 閉じる
reader-go-to-page = ページへ移動
reader-go = 移動
reader-save-page = このページを保存
reader-share-page = このページを共有
reader-page-error = ページを取得できませんでした。もう一度お試しください。

## Keyboard shortcuts, the list opened with ?

reader-keys = キーボードショートカット
reader-key-next = 次の話
reader-key-previous = 前の話
reader-key-turn = ページモード：ページをめくる
reader-key-down = 下にスクロール
reader-key-zoom = 拡大、縮小、元に戻す
reader-key-auto = 自動スクロールの開始・停止
reader-key-speed = 自動スクロール中：速く、遅く
reader-key-chapters = チャプター
reader-key-page = ページへ移動
reader-key-full = 全画面
reader-key-bookmark = 話をブックマーク
reader-key-back = 作品に戻る
reader-key-list = この一覧
reader-zoom-note = 2本指、ダブルタップ、Ctrl＋マウスホイールでも拡大できます。

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = グループ名なし
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = 他のグループ：
# Description of a page picture for screen readers.
reader-page-alt = { $page }/{ $total }ページ
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = このソースには第{ $first }話がありません。
reader-gap-many = このソースには第{ $first }話から第{ $last }話がありません。
reader-other-sources = 他のソースで探す

## A chapter that did not open

reader-source-said = ソースからのメッセージ：{ $cause }
reader-update-offer = このソースのアップデートがあります。たいていこれで直ります。
reader-update = アップデート
reader-refresh = チャプター一覧を更新
reader-open-title = 作品を開く
reader-move = 別のソースに移す
# Back to the title's page.
reader-title = 作品
reader-library = ライブラリへ
reader-skip = 次の話へスキップ
reader-refresh-on-title = 作品ページでチャプター一覧を更新

## Texts the reader's script fills in

js-reader-page-retrying = { $n }ページ目を読み込めませんでした。再試行中…
js-reader-page-failed = { $n }ページ目を読み込めませんでした
js-reader-page-loading = { $n }ページ目を読み込み中…
js-reader-not-on-device = 次の話はこの端末にありません。
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }：{ $total }ページ中{ $page }ページ目、チャプター
js-reader-count-pair = { $shown }：{ $total }ページ中{ $first }・{ $second }ページ目、チャプター
js-reader-bookmarked = ブックマークしました
js-reader-bookmark-removed = ブックマークを解除しました
js-reader-failed = うまくいきませんでした。もう一度お試しください。
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }画面/分
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }、{ $total }ページ中{ $page }ページ目
js-reader-go-to-page = ページへ移動（1〜{ $total }）
