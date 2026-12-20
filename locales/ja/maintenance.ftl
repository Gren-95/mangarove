# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = メンテナンス
# Link back to the Settings page.
maintenance-back = 設定
maintenance-intro = SuwayomiとMangaroveの手入れです。ほとんどはめったに必要ありません。
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = セクション
# The row of links to the parts of the page.
maintenance-nav-backups = バックアップ
maintenance-nav-clearing = 削除
maintenance-nav-version = バージョン
maintenance-nav-covers = 表紙
maintenance-nav-attention = 要対応
maintenance-nav-errors = エラー

## Maintenance: backups

maintenance-backup-heading = Suwayomiのバックアップ
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = バックアップには、ライブラリ、カテゴリ、既読の情報、設定が含まれます。{ $warning }バックアップはこの端末に直接ダウンロードされ、他の場所には保存されません。
maintenance-backup-intro-warning = トラッカーのログイン情報も含まれることがあるので、安全な場所に保管し、共有しないでください。
# Opens the list of what goes into a backup.
maintenance-backup-choose = 含める内容を選ぶ
maintenance-backup-manga = ライブラリの作品
maintenance-backup-categories = カテゴリ
maintenance-backup-chapters = 話と既読の情報
maintenance-backup-history = 読書履歴
maintenance-backup-tracking = トラッカー
maintenance-backup-tracking-hint = トラッカーサイトのログイン情報が含まれることがあります。
maintenance-backup-client-data = Mangaroveなどのアプリのデータ
maintenance-backup-client-data-hint = Suwayomiに保存されたメモ、非表示のグループ、その他の設定です。
maintenance-backup-server-settings = Suwayomiの設定
maintenance-backup-make = バックアップを作成
maintenance-backup-unreadable = このファイルはSuwayomiが読めるバックアップではありません。壊れているか、途中で切れているか、別のアプリのものかもしれません。
maintenance-restore-heading = バックアップの確認・復元
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = バックアップファイルを選んでください。まず確認が行われ、復元するまで何も変わりません。最大{ $most } MBです。
maintenance-restore-choose = バックアップファイルを選ぶ
maintenance-restore-start = このバックアップを復元
maintenance-restore-dialog-title = このバックアップを復元しますか？
maintenance-restore-dialog-adds = バックアップ内の作品、カテゴリ、既読の情報は、Suwayomiの現在の内容に追加されます。
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }。Mangaroveなどのアプリのデータ（メモ、非表示のグループなど）も同様です。
maintenance-restore-dialog-replace = バックアップ内の設定は、Suwayomiの現在の設定を置き換えます
maintenance-restore-dialog-undo = 元に戻すことはできません。今の状態に戻したくなるかもしれない場合は、先にバックアップを作成してください。
maintenance-restore-cancel = キャンセル
maintenance-restore-confirm = 復元

## Maintenance: clearing

maintenance-clearing-heading = 削除
maintenance-clear-images-heading = キャッシュされた画像
maintenance-clear-images-hint = ページや表紙が壊れて見えるときや古いとき、またはサーバーの空きを増やしたいときに役立ちます。
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = 削除
maintenance-clear-images-confirm = キャッシュされた画像を削除しますか？閲覧中に保存されたページと表紙が削除され、必要になったときにソースから再取得されます。ダウンロードした話とライブラリの表紙は残ります。
maintenance-clear-images = キャッシュされた画像を削除
maintenance-clear-browser-heading = 内蔵ブラウザのCookieとキャッシュ
maintenance-clear-browser-hint = Suwayomiは一部のサイトを独自のブラウザで開きます。ソースがサイトのチェックで失敗し続けるときや、何度もログインを求めてくるときに、これを削除すると役立ちます。
maintenance-clear-browser-confirm = 内蔵ブラウザのCookieとキャッシュを削除しますか？ソースへのログインと通過したサイトのチェックは忘れられます。
maintenance-clear-browser = Cookieとキャッシュを削除

## Maintenance: the version of Suwayomi

maintenance-version-heading = Suwayomiのバージョン
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version }（{ $build }）
maintenance-version-look = 新しいバージョンを確認
maintenance-version-install = 新しいバージョンのインストールは、サーバーの管理者が行います。
maintenance-version-unknown = Suwayomiが応答しないため、バージョンがわかりません。

## Maintenance: covers

maintenance-covers-heading = 表紙
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
   *[other] 保存している表紙{ $count }枚、{ $size }。
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = ダウンロードした話：{ $size }。{ $link }
maintenance-downloads-see = ダウンロードを見る
maintenance-covers-explain = Mangaroveはすべての表紙の小さなコピーをずっと保存しているので、ソースで表紙が新しくなっても自動では反映されません。作品の新しい表紙を取得するには、作品ページの「その他」で「表紙を更新」を使ってください。
# The button that confirms, in the question before it.
maintenance-covers-again-yes = 作り直す
maintenance-covers-again-confirm = すべての表紙を作り直しますか？閲覧に合わせてSuwayomiから作り直されるので、しばらくは遅くなります。
maintenance-covers-again = すべての表紙を作り直す

## Maintenance: titles that need attention

maintenance-attention-heading = 対応が必要な作品
# $cause is an error, often in English.
maintenance-attention-unread = 前回のチェック結果を読み込めませんでした：{ $cause }
maintenance-attention-none = 対応が必要なものはありません。
maintenance-attention-hint = 作品を別のソースに移すか、更新してソースにもう一度問い合わせてください。
maintenance-attention-move = 移動
maintenance-attention-refresh = 更新
# Under a title, why it needs attention.
maintenance-trouble-no-source = ソースがインストールされていません
maintenance-trouble-no-chapters = 話がありません
maintenance-trouble-failed-check = 前回の新しい話のチェックで失敗しました

## Maintenance: the last errors

maintenance-errors-heading = 最近のエラー
maintenance-errors-none = Mangaroveの起動後、エラーはありません。
maintenance-errors-count = { $count ->
   *[other] Mangaroveの起動後のエラー{ $count }件
}
maintenance-errors-hint = アドレス、キー、トークンは省かれているので、報告にそのまま使えます。
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }、{ $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }、{ $place }、{ $times }回
# When the time of an error is not known.
maintenance-some-time = 日時不明
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = 非公開の作品

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file }は新しいバージョンのMangaroveで書かれています（形式{ $found }、このバージョンが対応しているのは{ $known }）。このバージョンで理解できる部分を使い、元のファイルは{ $copy }として保存しています。
# $cause is an error in English.
maintenance-file-damaged = { $file }を読み込めなかったため（{ $cause }）、Mangaroveはこのファイルなしで起動しました。
maintenance-file-damaged-kept = { $file }を読み込めなかったため（{ $cause }）、Mangaroveはこのファイルなしで起動しました。ファイルは{ $copy }として保存しています。

## Maintenance: texts for the page's script

js-maintenance-backup-making = バックアップを作成中です。ライブラリが大きいと1分ほどかかることがあります。
js-maintenance-backup-failed = バックアップを作成できませんでした。Suwayomiが忙しいか停止しているかもしれません。もう一度お試しください。
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = バックアップを作成しました：{ $name }、{ $size }。安全な場所に保管してください。
js-maintenance-file-too-big = { $name }は{ $size }で、バックアップの上限を超えています。
js-maintenance-checking = { $name }を確認中…
js-maintenance-not-sent = ファイルを送信できませんでした。もう一度お試しください。
js-maintenance-too-large = バックアップにしては大きすぎるファイルです。
js-maintenance-no-answer = Suwayomiから応答がありません。もう一度お試しください。
js-maintenance-readable = { $name }はSuwayomiが読めるバックアップです。
# $list is a list of names.
js-maintenance-missing-sources = 使われているソースのうち、インストールされていないもの：{ $list }。作品は戻りますが、ソースをインストールするまで新しい話は届きません。
js-maintenance-missing-trackers = 使われているトラッカーのうち、ログインしていないもの：{ $list }。
# Steps of restoring a backup.
js-maintenance-step-idle = 開始待ち
js-maintenance-step-categories = カテゴリを復元中
js-maintenance-step-manga = 作品を復元中
js-maintenance-step-meta = アプリのデータを復元中
js-maintenance-step-settings = 設定を復元中
js-maintenance-step-other = 復元中
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }：{ $total }件中{ $done }件…
js-maintenance-restored = バックアップを復元しました。
js-maintenance-restore-failed = 復元が途中で失敗しました。それまでに復元した分は残ります。
js-maintenance-sending = バックアップを送信中…
js-maintenance-restore-not-started = 復元を開始できませんでした。もう一度お試しください。
js-maintenance-cleared-images = キャッシュされた画像を削除しました。
js-maintenance-cleared-browser = 内蔵ブラウザのCookieとキャッシュを削除しました。
# While looking for a newer version of Suwayomi.
js-maintenance-looking = 確認中…
js-maintenance-version-failed = 新しいバージョンを確認できませんでした。Suwayomiがインターネットに接続していないのかもしれません。
js-maintenance-newest = これが最新バージョンです。
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = 新しいバージョン{ $tag }が出ています。
js-maintenance-what-is-new = 新機能
js-maintenance-covers-again = 表紙は閲覧に合わせて作り直されます。

## Downloads: the page

downloads-title = ダウンロード
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = 自動化
downloads-stored-heading = サーバー上
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangaroveは自動ダウンロードを停止しました。{ $why }上限は{ $link }で変更できます。
downloads-own = { $count ->
   *[other] このうち{ $count }話はMangaroveが自動でダウンロードしました。
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
   *[other] このうち{ $count }話はMangaroveが自動でダウンロードしました（上限{ $limit }話）。
}
# $free and $total are sizes such as 120 GB.
downloads-disk = ディスクの空き：{ $total }中{ $free }。
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = ディスクの空き：{ $total }中{ $free }、{ $warning }。
downloads-disk-nearly-full = ほぼ満杯
downloads-stored-none = ダウンロードした話はありません。
downloads-stored-summary = { $titles }作品の{ $count }話（うち既読{ $read }話）。
# The button that confirms deleting, in the question before it.
downloads-delete-yes = 削除
downloads-delete-read-confirm = { $count ->
   *[other] 既読の{ $count }話を削除しますか？ブックマークした話は残ります。
}
downloads-delete-read-title = 既読の話を削除
downloads-delete-read = 既読を削除
downloads-delete-all-confirm = { $count ->
   *[other] サーバーから{ $count }話をすべて削除しますか？
}
downloads-delete-all-title = すべてのダウンロードを削除
downloads-delete-all = すべて削除
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count }話
   *[other] { $count }話、既読{ $read }話
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }、{ $size }
downloads-title-delete-read-confirm = { $title }の既読の話を削除しますか？
downloads-title-delete-read-label = { $title }の既読の話を削除
# Short button beside each title, next to its icon.
downloads-title-delete-read = 既読
downloads-title-delete-all-confirm = { $title }のダウンロードした話をすべて削除しますか？
downloads-title-delete-all-label = { $title }のダウンロードをすべて削除
# Short button beside each title, next to its icon.
downloads-title-delete-all = すべて

## Downloads: new chapters

downloads-new-heading = 新しい話
downloads-new-who = 新しい話を自動でダウンロードするもの
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] 話を自動でダウンロードするものは2つあります。{ $suwayomi }は、ここで選んだカテゴリについて、チェックで見つけた新しい話をダウンロードできます。これはSuwayomiの設定なので、Suwayomiにも適用されます。{ $mangarove }は、{ $link }で、読んでいる間に次の話をダウンロードしておけます（現在オフ）。
   *[other] 話を自動でダウンロードするものは2つあります。{ $suwayomi }は、ここで選んだカテゴリについて、チェックで見つけた新しい話をダウンロードできます。これはSuwayomiの設定なので、Suwayomiにも適用されます。{ $mangarove }は、{ $link }の設定により、読んでいる間に次の{ $ahead }話をダウンロードしておきます。
}
downloads-new-suwayomi = Suwayomiが新しい話をダウンロード
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = 通常どおり
downloads-include-always = 常に
downloads-include-never = しない

## Downloads: the queue

downloads-queue-empty = 待機中のものはありません。
downloads-queue-waiting = 待機中{ $count }件
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = 待機中{ $count }件、{ $failed }
downloads-queue-failed = 失敗{ $count }件
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }。一時停止中。
downloads-queue-pause = 一時停止
# Starts the paused queue again.
downloads-queue-resume = 再開
downloads-queue-retry-all = すべて再試行
# The button that confirms, in the question before it.
downloads-queue-clear-yes = クリア
downloads-queue-clear-confirm = { $count ->
    [1] この話をキューから外しますか？
   *[other] { $count }話をすべてキューから外しますか？
}
downloads-queue-clear = クリア
downloads-queue-hint = 作品を開いて、話をサーバーに保存してください。
downloads-queue-first-title = これを先にダウンロード
downloads-queue-first = 先に
downloads-queue-cancel-title = この作品をすべてキャンセル
downloads-queue-cancel-label = { $title }をすべてキャンセル
# After the name of a chapter that failed to download.
downloads-item-failed = ・失敗
downloads-item-failed-after = { $tries ->
   *[other] ・{ $tries }回試行して失敗
}
downloads-item-retry = 再試行
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = 前へ：{ $chapter }
downloads-item-later = 後へ：{ $chapter }
downloads-item-cancel = { $chapter }をキャンセル

## Downloads: texts for the page's script

js-downloads-not-done = うまくいきませんでした。もう一度お試しください。

## Duplicates: the list

duplicates-title = 重複
duplicates-intro = ライブラリに2回入っていると思われる作品で、たいていは2つのソースからのものです。この場合、進捗が分かれ、両方が新しい話のチェック対象になります。比べて1つを残してください。既読の情報は引き継がれます。
duplicates-none = ライブラリに重複している作品はなさそうです。
# Why titles are thought to be the same.
duplicates-same-name = 同じ名前
duplicates-by-anilist = 別名が一致（AniListより）
duplicates-similar = 似た名前（確度低）
duplicates-no-source = ソース未インストール
duplicates-unread = 未読{ $count }
duplicates-compare = 比較
# Marks a group as not being the same title.
duplicates-dismiss = 別の作品

## Duplicates: comparing

duplicates-compare-title = 比較
duplicates-nothing-to-compare = 比較するものはありません
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = { $link }でライブラリの作品を2〜6つ選んでください。
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = それぞれの第
duplicates-open-from-each = 話を開く
# Labels of the facts about each title.
duplicates-fact-source = ソース
duplicates-fact-status = ステータス
duplicates-fact-author = 作者
duplicates-fact-chapters = 話数
duplicates-fact-newest = 最新
duplicates-fact-missing = 欠番
duplicates-fact-read = 既読
duplicates-fact-bookmarked = ブックマーク
duplicates-fact-downloaded = ダウンロード済み
# The source of a title is not installed.
duplicates-not-installed = 未インストール
duplicates-author-unknown = 不明
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }、{ $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = なし
duplicates-more-gaps = ほか{ $count }か所の欠番
duplicates-date-unknown = 日付不明
duplicates-today = 今日
duplicates-yesterday = 昨日
duplicates-days-ago = { $count ->
   *[other] { $count }日前
}
duplicates-months-ago = { $count ->
   *[other] { $count }か月前
}
duplicates-years-ago = { $count ->
   *[other] { $count }年前
}
duplicates-open = { $chapter }を開く
duplicates-no-chapter = ここに第{ $number }話はありません
duplicates-keep-this = これを残す

## Duplicates: keeping one

duplicates-keep-title = 1つを残す
duplicates-keep-heading = これを残しますか？
duplicates-keep-counts = { $count ->
   *[other] { $count }話、既読{ $read }話
}
# A title merged into the one kept, and its source.
duplicates-from = 統合元：{ $title }（{ $source }）
duplicates-from-no-source = 統合元：{ $title }（ソース未インストール）
duplicates-plan-read = 既読にする話：{ $count }。
duplicates-plan-started = 読みかけのページを引き継ぐ話：{ $count }。
duplicates-plan-bookmarked = 引き継ぐブックマーク：{ $count }。
duplicates-plan-leaves = カテゴリは引き継がれ、統合元はライブラリから外れます。
duplicates-plan-nothing-unread = 既読のものが未読に戻ることはありません。
duplicates-keep-no-chapters = この作品には話がないため、統合できません。別の作品を残してください。
duplicates-delete-downloads = { $count ->
   *[other] 他の作品からダウンロードした{ $count }話も削除する。削除しない場合はサーバーに残ります。
}

## Duplicates: texts for the page's script

js-duplicates-none = ライブラリに重複している作品はなさそうです。
