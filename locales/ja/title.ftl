# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = 戻る
# The cover; it opens a larger view.
title-larger-cover = 表紙を拡大
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = { $chapter }から読む
title-continue = { $chapter }の続きを読む
# Every chapter is read: from the last one again.
title-reread = { $chapter }を読み返す
title-in-library = ライブラリ登録済み
title-remove = 削除
title-remove-question = この作品をライブラリから削除しますか？
title-add = ライブラリに追加
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = この作品はすでにライブラリにあるようです：
# After a title in that list: the source it is read from.
title-already-from = { $source }から
title-source-not-installed = ソース未インストール
title-compare = 比較
title-refresh = 更新
title-refresh-hint = ソースに新しい話を問い合わせる
title-share = 共有
title-share-hint = リンクを共有またはコピー
title-source-gone = この作品のソースはインストールされていないため、新しい話が届きません。「移動」で別のソースを選んでください。

## Tabs: About, Comments, Other

title-tabs = この作品の詳細
title-tab-about = 概要
title-tab-comments = コメント
title-tab-other = その他
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $source }で{ $status }
title-no-tags = タグはまだありません。
title-tag-in-library = ライブラリ内のタグ「{ $tag }」の作品
# A small search button after a tag.
title-tag-in-source = このソースで「{ $tag }」
title-tag-in-source-hint = このソースで探す
# Unfolds the tags; $count is how many there are.
title-show-all = すべて表示（{ $count }）
title-show-fewer = 表示を減らす
# Unfold and fold a long text.
title-more = もっと見る
title-less = 閉じる
title-no-description = ソースに説明がありません。
title-loading = 読み込み中…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = スコア、レビュー、フォーラムのスレッドをAniListから取得できます。{ $link }でオンにしてください。
title-comments-off-link = 設定の「自動化」
title-move = 別のソースに移す
title-open-at-source = ソースのサイトで開く
title-new-cover = 表紙を更新
title-new-cover-hint = ソースの現在の表紙を取得
title-categories = カテゴリ
title-note = メモ
title-note-hint = この作品についての自分用メモ
title-edit-note = 編集
title-add-note = メモを追加
title-note-example = 例：トーナメント編で中断
title-note-kept = Suwayomiに保存されるので、どの端末でも表示されます。ライブラリの検索ではメモも対象になります。
title-cancel = キャンセル
title-save = 保存
title-done = 完了
# The larger cover.
title-cover-of = { $title }の表紙
# The name of the file when the cover is saved.
title-cover-file = { $title }の表紙

## Where the text comes from, such as "From AniList"

title-from = 出典：{ $source }

## AniList: names and facts in the About tab

title-also-called = 別名
title-all-names = すべての名前
title-fewer-names = 名前を減らす
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $year }年の{ $kind }、{ $status }
    [ky] { $year }年の{ $kind }
    [ks] { $kind }、{ $status }
    [ys] { $year }年から、{ $status }
    [y] { $year }年から
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = 作画・原作：{ $names }
title-facts-story-and-art = 原作：{ $story }、作画：{ $art }
title-facts-story = 原作：{ $names }
title-facts-art = 作画：{ $names }
title-more-from-anilist = AniListの詳細
title-description = あらすじ
title-tags = タグ
title-related = 関連作品
title-similar = 似た作品
title-search-sources = ソースで検索
title-name-opens-search = 名前をタップするとソースで検索します。

## AniList and MangaUpdates: finding the title there

title-anilist-ask = この作品のスコア、レビュー、フォーラムのスレッドです。調べると作品名がAniListに送られます。
title-find-on-anilist = AniListで探す
title-mu-ask = どこかで出ている最新話と、この作品を翻訳しているグループです。調べると作品名がMangaUpdatesに送られます。
title-find-on-mu = MangaUpdatesで探す
# $name is the name that was looked for.
title-anilist-none = AniListに「{ $name }」という作品はありません。
title-mu-none = MangaUpdatesに「{ $name }」という作品はありません。
title-which = どれがこの作品ですか？
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
   *[other] { $count }話
}
# After a title found: other names it has.
title-candidate-also = 別名：{ $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $year }年の{ $kind }
title-this-one = これ
title-another-name = 別の名前で探す
title-another-name-mu = MangaUpdatesで別の名前で探す
title-look-for-name = この名前で探す
title-not-on-anilist = AniListにはない
title-not-on-mu = MangaUpdatesにはない
title-open-on-anilist = AniListで開く
title-open-on-mu = MangaUpdatesで開く
title-not-this = この作品ではありませんか？
title-marked-not-on-anilist = AniListにはない作品として記録しました。
title-marked-not-on-mu = MangaUpdatesにはない作品として記録しました。
title-look-again = もう一度探す
title-anilist-down = AniListから応答がありません。Mangaroveの他の機能は普段どおり使えます。後で再試行してください。
title-mu-down = MangaUpdatesから応答がありません。Mangaroveの他の機能は普段どおり使えます。後で再試行してください。
title-try-again = 再試行

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = 平均スコア{ $score }
title-readers = 読者{ $count }人
title-reviews = レビュー
title-review = { $user }：{ $score }/100
title-review-helpful = { $user }：{ $score }/100、{ $rated }人中{ $helpful }人が参考になったと評価
title-forum = フォーラム
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
   *[other] 返信{ $replies }件、最終：{ $when }
}
title-ago-today = 今日
title-ago-yesterday = 昨日
title-ago-days = { $count ->
   *[other] { $count }日前
}
title-ago-months = { $count ->
   *[other] { $count }か月前
}
title-no-discussion = レビューやスレッドはまだありません。

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = 最新話：第{ $number }話。
title-mu-newest-complete = 最新話：第{ $number }話（完結）。
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }（ソースは{ $newest }まで）。
title-mu-behind-by = ソースは{ $count }話遅れています
title-mu-has-it = ソースにもあります。
title-mu-no-number = MangaUpdatesにはまだ話数の情報がありません。
# $groups is the list of groups.
title-mu-translated-by = 翻訳：{ $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name }（終了）
title-mu-releases = 最新のリリース
title-mu-release = 第{ $chapter }話
title-mu-release-by = 第{ $chapter }話（{ $groups }）

## A chapter with no web page

title-not-on-web = Webにありません
title-no-web-page = この話のWebページはありません
title-no-web-address = ソースがWeb上のアドレスを提供していません。
title-back-to-chapter = 話に戻る

## The chapter list

title-chapter-count = { $count ->
   *[other] { $count }話
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count }話を表示中
title-newest-first = 新しい順
title-oldest-first = 古い順
title-groups = グループ
title-groups-hint = この作品を翻訳しているグループを選んで並べ替える
title-next-5 = 次の5話
title-next-5-hint = 次の未読5話をダウンロード
title-all-unread = 未読すべて
title-all-unread-hint = 未読の話をすべてダウンロード
title-no-chapters = ソースから話が返されませんでした。「更新」でもう一度問い合わせてください。
# Followed by a button to the groups.
title-hidden-groups = { $count ->
   *[other] 非表示のグループの{ $count }話は表示されていません。
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
   *[other] 他のグループの同じ話{ $count }件は表示されていません。
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
   *[other] 話の間のお知らせ{ $count }件を省いています。
}
title-show-notes = 表示する
title-keep-notes = 常にここに表示
title-notes-kept = この作品では、話の間のお知らせを常に表示します。
title-leave-notes-out = 設定どおり省く
title-all-read = すべての話を読みました。
title-none-match = このフィルターに合う話はありません。
# Where a chapter is missing.
title-look-elsewhere = 他のソースで探す

## Order and filters of the chapter list

title-order = 順番
title-order-by = 並べ替え
title-by-source = ソースの順番
title-by-number = 番号順
title-by-date = 公開日順
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = 未読
title-filter-bookmarked = ブックマーク済み
title-filter-downloaded = ダウンロード済み
title-filter-device = この端末
title-select = 選択
title-select-hint = 複数の話を選んでまとめて変更
title-where-stopped = 読みかけの位置
title-where-stopped-hint = 次に読む話までスクロール
# Short for chapter, in the field for a chapter number.
title-chapter-short = 話
title-go-to-number = 話数へ移動
title-go-to = 話へ移動

## A chapter in the list

title-stopped-at-page = { $page }ページ目で中断
title-bookmarked = ブックマーク済み
title-on-device = この端末
title-on-server = サーバー上
# A button that marks the chapter read or unread.
title-read-chapter = 既読：{ $chapter }
title-read-or-unread = 既読・未読
title-more-for = { $chapter }のその他の操作

## Choosing several chapters

title-selected = 選択した話
title-all-shown = 表示中すべて
title-all-shown-hint = 表示中の話をすべて選択
title-read = 既読
title-mark-read = 既読にする
title-unread = 未読
title-mark-unread = 未読にする
title-bookmark = ブックマーク
title-unbookmark = ブックマーク解除
title-remove-bookmarks = ブックマークを解除
title-download = ダウンロード
title-download-to-server = サーバーにダウンロード
title-keep-here = ここに保存
title-keep-on-device = この端末に保存
title-delete = 削除
title-delete-from-server = サーバーから削除

## The groups of a title

title-groups-about = 同じ話が複数のグループから出ている場合は、最後に読んだグループで読み進めます。そのグループの版がなければ、この一覧の最初のグループが選ばれます。非表示のグループは、一覧、読書、件数から除かれます。
# Chapters with no group named by the source.
title-no-group = グループ名なし
title-group-up = { $group }を上へ
title-group-down = { $group }を下へ
title-reset = リセット

## The menu of a chapter

title-chapter = 話
title-remove-bookmark = ブックマークを解除
title-keep-next-5 = この話と次の4話をこの端末に保存
title-drop-from-device = この端末から削除
title-read-before = これより前の話をすべて既読にする

## In scripts

js-title-show-notes = 表示する
js-title-hide-notes = 隠す
js-title-failed = うまくいきませんでした。もう一度お試しください。
js-title-added = ライブラリに追加しました。
js-title-removed = ライブラリから外しました。
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }：既読にしました
js-title-done-unread = { $name }：未読にしました
js-title-done-bookmark = { $name }：ブックマークしました
js-title-done-unbookmark = { $name }：ブックマークを解除しました
js-title-done-delete = { $name }：サーバーから削除しました
js-title-done-download = { $name }：ダウンロードキューに追加しました
js-title-marked-read = { $n ->
   *[other] { $n }話を既読にしました
}
js-title-no-such-chapter = その話はここにはありません。
# How many chapters are chosen.
js-title-chapter-count = { $n ->
   *[other] { $n }話
}
js-title-delete-question = { $n ->
   *[other] { $n }話をサーバーから削除しますか？
}
js-title-delete = 削除
js-title-download-question = { $n ->
   *[other] { $n }話をサーバーにダウンロードしますか？
}
js-title-download = ダウンロード
js-title-edit-note = 編集
js-title-add-note = メモを追加
js-title-note-saved = メモを保存しました
js-title-note-removed = メモを削除しました
js-title-link-copied = リンクをコピーしました
js-title-copy-link = リンクをコピー：
js-title-done = 完了
js-title-new-cover = 表紙を更新しました
js-title-discussion-failed = ディスカッションを読み込めませんでした。
js-title-mu-failed = MangaUpdatesの情報を読み込めませんでした。
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = 既読にする
js-title-unlink-question = この作品と{ $name }のリンクを解除しますか？進捗は送られなくなります。
js-title-unlink = リンク解除
js-title-remove-there-question = { $name }のリストからも削除しますか？
js-title-remove-there = そちらからも削除
js-title-keep-there = そちらには残す

## Favourites

title-favourite = お気に入り
title-favourite-hint = この作品をお気に入りにする、または外します。カテゴリはそのままです。
