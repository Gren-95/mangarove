# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = ログイン
tracking-signing-in = ログイン中…
tracking-trackers = トラッカー
tracking-settings-intro = 読んだ分だけ、これらのサイトの読書リストを最新に保ちます。作品ページの「その他」で作品をリンクしてください。
tracking-no-tracker-list = Suwayomiから使えるトラッカーの情報がありませんでした。後で再試行してください。
tracking-none = このSuwayomiにはトラッカーがありません。
tracking-expired = ログインの有効期限が切れました。もう一度ログインしてください。
tracking-signed-in = ログイン済み
tracking-not-signed-in = 未ログイン
tracking-sign-out = ログアウト
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = { $tracker }でログイン
# The name to sign in with, as a hint in the field.
tracking-name = ユーザー名
tracking-name-on = { $tracker }のユーザー名
tracking-password = パスワード
tracking-password-on = { $tracker }のパスワード
tracking-sign-in = ログイン
tracking-kept-by-suwayomi = ユーザー名、パスワード、ログイン情報はSuwayomiに送られ、Suwayomiが保管します。Mangaroveは保管しません。
tracking-sign-in-refused = トラッカーにログインを拒否されました
tracking-password-refused = トラッカーにユーザー名またはパスワードを拒否されました

## A title's links, on its page under Other

tracking-heading = トラッキング
tracking-not-reached = トラッカーに届きませんでした。後で再試行してください。
tracking-no-records = Suwayomiからトラッキングの情報がありませんでした。後で再試行してください。
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = AniListなどのサイトの読書リストを最新に保つには、{ $link }でログインしてください。
tracking-sign-in-first-link = 設定の「トラッカー」
tracking-find-on = { $tracker }で探す
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }、第{ $chapter }話
tracking-summary-of = { $status }、第{ $chapter }話／全{ $total }話
tracking-summary-score = { $status }、第{ $chapter }話、スコア{ $score }
tracking-summary-of-score = { $status }、第{ $chapter }話／全{ $total }話、スコア{ $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = { $tracker }のログインの有効期限が切れたため、進捗の送信を保留しています。{ $link }。
tracking-sign-in-again = もう一度ログイン
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = { $tracker }にログインしていないため、進捗の送信を保留しています。{ $link }。
tracking-behind = ここでは第{ $chapter }話まで読みましたが、{ $tracker }にはまだ反映されていません。
tracking-send-now = 今すぐ送信
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker }の方が進んでいます（第{ $chapter }話）。
tracking-take-over = ここでも既読にする
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [1] ここで第{ $first }話を既読にします。
   *[other] ここで{ $count }話（第{ $first }話〜第{ $last }話）を既読にします。
}
tracking-change = 変更
tracking-status = ステータス
tracking-last-chapter = 最後に読んだ話
tracking-score = スコア
# No score given.
tracking-score-none = なし
# Dates of reading.
tracking-started = 開始日
tracking-finished = 完了日
tracking-private-on = { $tracker }で非公開
tracking-save = 保存
tracking-read-again = { $tracker }から再読み込み
tracking-unlink = リンク解除

## Finding a title on a tracker

tracking-find = 検索
tracking-keep-private = { $tracker }で非公開にする
tracking-no-answer = { $tracker }から応答がありません。後で再試行してください。
tracking-nothing-found = 見つかりませんでした。別の名前で試してください。
tracking-pick = この作品に当たるものを選んでください。選ぶまでは何もリンクされません。
tracking-best-match = 最も一致
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
   *[other] { $count }話
}
tracking-see-on = { $tracker }で見る
tracking-link = リンク

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = 続編
anilist-relation-prequel = 前日譚
anilist-relation-parent = 本編
anilist-relation-side-story = 外伝
anilist-relation-spin-off = スピンオフ
anilist-relation-alternative = 別バージョン
anilist-relation-character = 同じキャラクター
anilist-relation-summary = 総集編
anilist-relation-compilation = 作品集
anilist-relation-contains = 収録作品
anilist-relation-source = 原作
anilist-relation-adaptation = 翻案
anilist-relation-other = 関連作品
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = 完結
anilist-status-releasing = 連載中
anilist-status-not-yet-released = 未発表
anilist-status-cancelled = 打ち切り
anilist-status-hiatus = 休載中
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = 完結
anilist-status-releasing-alone = 連載中
anilist-status-not-yet-released-alone = 未発表
anilist-status-cancelled-alone = 打ち切り
anilist-status-hiatus-alone = 休載中
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = 小説
anilist-kind-one-shot = 読み切り
anilist-kind-manhwa = マンファ
anilist-kind-manhua = マンフア
anilist-kind-manga = マンガ
