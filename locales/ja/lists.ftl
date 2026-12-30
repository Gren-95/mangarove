# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = 更新
lists-updates-none-unread = ここに未読の話はありません。
lists-updates-none = 新しい話はまだありません。「今すぐチェック」で探せます。
lists-show-older = 古いものを表示
lists-unread-only = 未読のみ
# After the name of a chapter already read, for screen readers.
lists-chapter-read = （既読）
# After the chapters shown of a title: how many more there are.
lists-more = ほか{ $count }話
lists-titles = { $count ->
   *[other] { $count }作品
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first }〜{ $last }
lists-all-chapters = { $count ->
   *[other] 全{ $count }話
}
lists-read = 読む
lists-read-again = もう一度読む
# Headings of the days in Updates and History.
lists-today = 今日
lists-yesterday = 昨日

## Checking for new chapters, at the top of Updates

lists-checking = チェック中：{ $total }件中{ $finished }件
lists-stuck = { $time } 進んでいません：{ $title }（{ $source }）を待っています。
lists-stuck-unknown = { $time } 進んでいません。
lists-stuck-hint = 応答しないソースは同じソースの他の作品も止め、Suwayomi はあきらめません。確認を止めてください。繰り返す場合は Suwayomi を再起動してください。
# $date is like "1 Dec, 14:05".
lists-last-checked = 最終チェック：{ $date }
lists-not-checked = 未チェック
lists-check-now = 今すぐチェック
lists-check-stop = 停止
lists-failed = { $count ->
   *[other] { $count }作品をチェックできませんでした
}
lists-failed-move-all = すべて移動
lists-failed-move = 移動

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = チェックの対象と頻度
# Next to the heading above, after a dot.
lists-checked-never = 自動チェックなし
lists-checked-every = { $hours }時間ごと
# $date is like "1 Dec, 14:05".
lists-checked-every-next = { $hours }時間ごと、次回は{ $date }ごろ
lists-checked-in-suwayomi = これはSuwayomiの設定なので、Suwayomiにも適用されます。
lists-check-by-itself = 自動チェック
# Choices for how often Suwayomi checks.
lists-check-never = しない
lists-check-daily = 毎日
lists-check-weekly = 毎週
lists-check-every = { $hours }時間ごと
lists-leave-out = 次の作品は除く
lists-leave-out-completed = 完結した作品
lists-leave-out-not-started = 読み始めていない作品
lists-leave-out-unread = 未読の話が残っている作品
lists-categories = カテゴリ
# A button next to each category.
lists-check-category = チェック
lists-check-only = { $category }だけ今すぐチェック
lists-skipped = 前回のチェックで除かれた作品
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = チェックしないカテゴリ「{ $category }」にある
lists-skipped-completed = 完結
lists-skipped-not-started = 読み始めていない
lists-skipped-unread = 未読の話がある
lists-skipped-separator = 、
lists-skipped-not-in-library = ライブラリにない
lists-skipped-by-suwayomi = Suwayomiが除外

## History and Bookmarks

lists-history = 履歴
lists-history-none = 読んだ話がここに表示されます。
lists-continue = { $title } の続きを読む
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }、{ $page }ページ目
lists-bookmarks = ブックマーク
lists-bookmarks-none = 話のメニューかリーダーから話をブックマークすると、ここに表示されます。

## Scripts on these pages

js-lists-failed = うまくいきませんでした。もう一度お試しください。

## Statistics

stats-title = 統計
# Under the big numbers at the top; $count is that number.
stats-this-week = 今週読んだ話
stats-this-month = 今月
stats-last-week = 先週 { $count }
stats-last-month = 先月 { $count }
stats-total = 合計
stats-finished = { $count ->
   *[other] 読み終えた作品
}
stats-streak = { $count }日連続で読んでいます。
stats-chart-days = 1日ごとに読んだ話（過去{ $days }日）
stats-chart-weeks = 1週間ごとに読んだ話（過去{ $weeks }週）
stats-chart-months = 1か月ごとに読んだ話（過去{ $months }か月）
stats-group-by = 集計単位
stats-by-day = 日
stats-by-week = 週
stats-by-month = 月
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }：{ $count ->
   *[other] { $count }話
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = { $date }の週：{ $count ->
   *[other] { $count }話
}
# $from and $to are like "14:00".
stats-bar-hour = { $from }〜{ $to }：{ $count ->
   *[other] { $count }話
}
stats-today = 今日
stats-nothing-in-time = この期間に読んだものはまだありません。
stats-as-table = 表で表示
# Column headings of the tables under the charts.
stats-column-chapters = 話数
stats-column-hour = 時間
stats-by-hour = 時間帯別
stats-by-weekday = 曜日別
stats-top-titles = よく読んだ作品
stats-top-sources = よく読んだソース
stats-top-tags = よく読んだタグ
stats-nothing-yet = まだ何も読んでいません。
stats-only-last-reading = Suwayomiは各話を最後に読んだ日時だけを記録しています。読み返した話はその後の日に数えられ、それ以前に読んだ分は数えられません。
stats-marked-together = まとめて既読にした話は合計と一覧には含まれますが、いつ読んだか分からないためグラフには含まれません。

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = カレンダー
calendar-which-titles = 対象の作品
calendar-whole-library = ライブラリ全体
calendar-estimated = ソースは日付を公開していないため、今後の話はこれまでの話から予測しています。
# $time is like "14:05".
calendar-worked-out = { $time }に計算。
calendar-legend = 表紙の見方
calendar-legend-sure = 曜日どおり
calendar-legend-rough = その頃
calendar-legend-out = 公開済み
calendar-this-week = 今週
calendar-earlier-this-week = 今週これまで
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = 週
calendar-previous-week = 前の週
calendar-next-week = 次の週
calendar-week-range = { $from }〜{ $to }
calendar-week-empty = この週に出た話も予定もありません。
# Over today's column, in place of the weekday.
calendar-today-heading = 今日
calendar-nothing-due = 予定なし
calendar-nothing = 予測できるほど定期的に公開されている作品はまだありません。作品にはまず何回かの公開が必要です。
calendar-late = 予定より遅れている
calendar-days-late = { $count ->
   *[other] { $count }日遅れ
}
# What is expected of a title.
calendar-chapter = 第{ $number }話
calendar-next-chapter = 次の話
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
   *[other] { $count }話
}
# A chapter that came out, for screen readers.
calendar-out = 公開済み

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = その頃
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = 毎週{ $weekday }
calendar-every-weeks = { $count }週ごと
calendar-every-days = { $count }日ごと
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }、{ $count }日ごと
calendar-around-day = { $day }ごろ
calendar-today = 今日
calendar-tomorrow = 明日
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = 次の話：{ $when }
calendar-next-late = 次の話：予定より遅れています（{ $day }）

## On this device

offline-title = この端末
# After the reason there is no connection, such as "This device has no network."
offline-still-works = ここに保存したものは読めます。進捗は後で送られます。
offline-try-again = 再試行
offline-lost-title = 接続されていません
offline-lost-waiting = サーバーが応答すると自動でページが開きます。以前開いたページは、メニューから最後の状態で見られます。
offline-empty = まだ何もありません。話のメニューを開いて「この端末に保存」を選んでください。
offline-remove-read = 既読の話を削除
offline-remove = この端末から削除
offline-space = この端末の容量
offline-limit = 保存する上限
offline-no-limit = 上限なし
offline-when-full = 上限に達したら
offline-full-stop = 停止して知らせる
offline-full-oldest = 古い既読の話から削除
offline-drop-read = 読み終えた話をこの端末から削除する

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangaroveは移転しました
offline-moved-heading = Mangaroveのアドレスが変わりました
offline-moved-text = 新しいアドレスに移動します。この端末に保存した話は古いアドレスに残るので、新しいアドレスでもう一度保存してください。
offline-moved-go = 今すぐ移動

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = この端末に保存する空きがありません。保存した話をいくつか削除してください。
js-lists-device-full = この端末に空きがありません。
# While a chapter is saved: $done of $total pages.
js-lists-saving = { $name }を保存中：{ $total }ページ中{ $done }ページ
js-lists-cannot-keep = このブラウザは話を保存できません。
js-lists-limit-reached = この端末の上限に達しました。「この端末」で変更できます。
js-lists-limit-reached-some = この端末の上限に達しました。{ $count }話中{ $kept }話を保存しました。「この端末」で変更できます。
js-lists-saved = { $n ->
    [1] この端末に保存しました
   *[other] { $n }話をこの端末に保存しました
}
js-lists-saving-stopped = 保存を中止しました。{ $count }話中{ $kept }話を保存しました。
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
   *[other] { $count }話、{ $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = { $kept }使用中。
js-lists-space-limit = 上限{ $limit }のうち{ $kept }使用中。
js-lists-space-left = { $kept }使用中、このサイトの残り{ $left }。
js-lists-space-limit-left = 上限{ $limit }のうち{ $kept }使用中、このサイトの残り{ $left }。
# Why the page asked for could not be loaded.
js-lists-offline-network = この端末はネットワークに接続していません。
js-lists-offline-unreachable = サーバーに接続できません。外出先ではVPNがオフになっているかもしれません。
js-lists-offline-down = サーバーは応答していますが、Mangaroveが動いていません。
js-lists-offline-slow = サーバーの応答に時間がかかりすぎています。
js-lists-copy = { $when } 時点のページです。
js-lists-try-again = 再試行
js-lists-lost-kept = この端末に保存した話を読む（{ $count }）

## The connection check (Settings, This device)

js-lists-connection-network = ネットワークなし。この端末に保存した話は開けます。
js-lists-connection-unreachable = サーバーに接続できません。この端末に保存した話は開けます。
js-lists-connection-suwayomi = Suwayomiが応答しません。開いているページはそのまま使えます。
js-lists-connection-signin = ログインの期限が切れました。
js-lists-sign-in = ログイン
js-lists-connection-ok = MangaroveとSuwayomiは応答しています。
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = 接続（{ $time }に確認）：{ $state }

## Categories, a section of Settings

categories-title = カテゴリ
categories-kept-in-suwayomi = Suwayomiに保存され、すべての端末に適用されます。
categories-new = 新しいカテゴリ
categories-add = 追加
categories-none = カテゴリを追加してライブラリを整理しましょう。
categories-choose-icon = アイコンを選ぶ
categories-is-private = 非公開：表示するまで作品は隠れたままです
categories-make-private = 非公開にする
categories-order = { $category }の並び順
categories-order-hint = ドラッグするか、上下キーで移動
categories-more = { $category }のその他の操作
categories-not-private = 非公開をやめる
categories-use-finished = 読み終えた作品用にする
categories-not-finished = 読み終えた作品用をやめる
categories-is-finished = 読み終えた作品用
categories-rename = 名前を変更
categories-delete = 削除
# The dialog for choosing the icon of a category.
categories-icon = アイコン
categories-icon-where = メニューでカテゴリの横に表示されます。
categories-no-icon = アイコンなし
js-lists-category-new-name = 「{ $name }」の新しい名前
js-lists-category-rename = 名前を変更
js-lists-category-delete-sure = 「{ $name }」を削除しますか？作品はライブラリに残ります。
js-lists-category-delete = 削除
js-lists-category-icon-for = 「{ $name }」のアイコン

## Private categories, a section of Settings

privacy-title = 非公開カテゴリ
privacy-about = 非公開カテゴリの作品は、メニューで「非公開を表示」を選ぶまで、ライブラリ、更新、履歴、ブックマーク、ダウンロード、フィード、メッセージに表示されません。カテゴリを非公開にするには、「カテゴリ」で横の鍵を使います。
privacy-no-protection = 共有の画面で人目に触れないようにするためのもので、保護ではありません。表示すると作品は普段どおり送られ、Suwayomi自体ではすべてが見えます。
privacy-change-pin = PINを変更
privacy-ask-pin = 表示する前にPINを求める
privacy-new-pin = 新しいPIN
privacy-pin = PIN
privacy-save = 保存
privacy-no-pin = PINなし
privacy-show-first = これを変更するには、先に非公開カテゴリを表示してください。
js-lists-category-moved = { $name }は{ $place }番目になりました
