# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = ライブラリ
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
   *[other] { $count }作品を検索
}
library-search-label = 作品を検索
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = すべて
library-categories = カテゴリ
library-edit-categories = カテゴリを編集
library-select = 選択
library-select-hint = 複数の作品を選んでまとめて変更
library-favourites = お気に入り
library-other-titles = その他の作品
library-favourite = お気に入り
library-favourite-hint = 選択したすべての作品をお気に入りにする
library-unfavourite = お気に入り解除
library-unfavourite-hint = 選択したすべての作品のお気に入りを外す
library-unread = 未読
library-not-started = 読み始めていない
library-downloaded = ダウンロード済み
# Name of the filter menu of publishing status.
library-status = ステータス
# Name of the filter menu of sources.
library-source = ソース
library-tags = タグ
library-sort-by = 並べ替え
library-sort-recent = 最後に読んだ順
library-sort-unread = 未読が多い順
library-sort-added = 追加順
library-sort-title = タイトル順

## The covers

library-duplicates = { $count ->
    [1] ライブラリに同じ作品が2回入っている可能性があります
   *[other] ライブラリに{ $count }作品が重複している可能性があります
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count }話ダウンロード済み
library-tags-hint = 1回タップでそのタグがある作品、もう1回でそのタグがない作品を表示します。

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = 選択した作品
library-select-all = 表示中の作品をすべて選択
library-all-shown = 表示中すべて
library-mark-read-hint = すべての話を既読にする
library-mark-read = 既読
library-mark-unread-hint = すべての話を未読にする
library-mark-unread = 未読
library-download-hint = 未読の話をダウンロード
library-download = ダウンロード
library-delete-downloads-hint = ダウンロードした話を削除
library-delete-downloads = ダウンロードを削除
library-refresh-hint = ソースに新しい話を問い合わせる
library-refresh = 更新
library-move-hint = 別のソースに移す
library-move = 移動
library-compare-hint = 2〜6作品を並べて比較
library-compare = 比較
library-remove-hint = ライブラリから削除
library-remove = 削除
library-done = 完了
library-categories-hint = 選択したすべての作品に適用します。半分チェックの付いたボックスは、一部の作品だけが含まれていることを示します。
library-download-text = 選択した各作品の次の未読話です。
library-next-5 = 次の5話
library-next-10 = 次の10話
library-all-unread = 未読すべて

## An empty library, and searches that find nothing

library-empty = ライブラリは空です
library-empty-text = ソースで作品を探して追加するか、以前のライブラリを復元してください。
library-find = 「探す」で作品を見つける
library-restore = 以前ライブラリがありましたか？Suwayomi自体のページの「設定」→「バックアップ」から、Suwayomiのバックアップを復元できます。
library-none-filtered = このフィルターに合う作品はありません。
library-none = 一致する作品はありません。言葉を減らすか、別のカテゴリで試してください。

## Publishing status of a title, from its source

status-ongoing = 連載中
status-completed = 完結
status-hiatus = 休載中
status-cancelled = 打ち切り
status-licensed = ライセンス取得済み
status-unknown = ステータス不明

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = 未読
library-chapters-bookmarked = ブックマーク済み
library-chapters-downloaded = ダウンロード済み
library-chapters-device = この端末
library-chapters-by-source = ソースの順番
library-chapters-by-number = 番号
library-chapters-by-date = 公開日

## Texts the library's script fills in

js-library-selected = { $n }件選択中
js-library-undo = 元に戻す
js-library-undo-failed = 元に戻せませんでした。
js-library-failed = うまくいきませんでした。もう一度お試しください。
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
   *[other] { $count }作品を変更できませんでした：{ $reason }
}
js-library-not-refreshed = { $count ->
   *[other] { $count }作品を更新できませんでした：{ $reason }
}
js-library-not-removed = { $count ->
   *[other] { $count }作品を削除できませんでした：{ $reason }
}
js-library-not-queued = { $count ->
   *[other] { $count }作品をキューに追加できませんでした：{ $reason }
}
js-library-mark-read-question = { $count ->
   *[other] { $count }作品のすべての話を既読にしますか？
}
js-library-mark-read = 既読にする
js-library-mark-unread-question = { $count ->
   *[other] { $count }作品のすべての話を未読にしますか？
}
js-library-mark-unread = 未読にする
js-library-delete-question = { $count ->
   *[other] { $count }作品のダウンロードした話をサーバーから削除しますか？
}
js-library-delete = 削除
js-library-compare-count = 比較する作品を2〜6つ選んでください。
js-library-refreshing = { $count ->
   *[other] バックグラウンドで{ $count }作品を更新しています。進み具合はメニューに表示されます。
}
js-library-removed = { $count ->
   *[other] { $count }作品をライブラリから削除しました。
}
# $name is the category.
js-library-added-to = { $count ->
   *[other] { $count }作品を「{ $name }」に追加しました。
}
js-library-removed-from = { $count ->
   *[other] { $count }作品を「{ $name }」から外しました。
}
js-library-downloading = { $count ->
   *[other] { $count }作品のダウンロード中です。「ダウンロード」で確認できます。
}
library-continue-reading = 続きを読む
library-resume-unread = 未読{ $count }話

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = 読了
finished-title = 読み終えた作品
finished-count = { $count ->
   *[other] 読み終えた{ $count }作品を「{ $shelf }」に移動できます
}
finished-explain = すべて読み終えた完結作品です。今のカテゴリーからは外れます。
finished-why = すべて読み終えました。この作品は完結しています。
# A hint on the button that moves one title.
finished-leaves = 今のカテゴリーからは外れます
finished-move = 「{ $shelf }」に移動
finished-moved = 「{ $shelf }」に移動しました。
finished-stay = このままにする
finished-stay-all = すべてこのままにする
