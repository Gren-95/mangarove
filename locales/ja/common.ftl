# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $month }{ $day }日
# 1 Dec
date-day-mon = { $mon }{ $day }日
# 1 Dec, 14:05
date-day-mon-time = { $mon }{ $day }日 { $time }
# Tue 1 Dec
date-wd-day-mon = { $mon }{ $day }日（{ $wd }）
# 1 December 2026
date-day-month-year = { $year }年{ $month }{ $day }日
# 1 Dec 2026
date-day-mon-year = { $year }年{ $mon }{ $day }日
# December 2026
date-month-year = { $year }年{ $month }
# Tuesday, 1 December
date-weekday-day-month = { $month }{ $day }日 { $weekday }

month-1 = 1月
month-2 = 2月
month-3 = 3月
month-4 = 4月
month-5 = 5月
month-6 = 6月
month-7 = 7月
month-8 = 8月
month-9 = 9月
month-10 = 10月
month-11 = 11月
month-12 = 12月
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = 1月
month-alone-2 = 2月
month-alone-3 = 3月
month-alone-4 = 4月
month-alone-5 = 5月
month-alone-6 = 6月
month-alone-7 = 7月
month-alone-8 = 8月
month-alone-9 = 9月
month-alone-10 = 10月
month-alone-11 = 11月
month-alone-12 = 12月
month-short-1 = 1月
month-short-2 = 2月
month-short-3 = 3月
month-short-4 = 4月
month-short-5 = 5月
month-short-6 = 6月
month-short-7 = 7月
month-short-8 = 8月
month-short-9 = 9月
month-short-10 = 10月
month-short-11 = 11月
month-short-12 = 12月

# Monday is 1.
weekday-1 = 月曜日
weekday-2 = 火曜日
weekday-3 = 水曜日
weekday-4 = 木曜日
weekday-5 = 金曜日
weekday-6 = 土曜日
weekday-7 = 日曜日
weekday-short-1 = 月
weekday-short-2 = 火
weekday-short-3 = 水
weekday-short-4 = 木
weekday-short-5 = 金
weekday-short-6 = 土
weekday-short-7 = 日

## Words shared by many pages

common-library = ライブラリ
common-settings = 設定
common-to-top = トップへ戻る
common-about = このアプリについて
common-signed-in = { $user }としてログイン中です。
common-sign-out = ログアウト
common-cancel = キャンセル
common-ok = OK
common-show = 表示
common-close = 閉じる
common-try-again = 再試行
common-go-to-library = ライブラリへ
common-titles = { $count ->
   *[other] { $count }作品
}
common-minutes = { $count ->
   *[other] { $count }分
}
common-hours = { $count } 時間
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = 未読{ $count }

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = 本文へスキップ
# Names the menu for screen readers.
common-nav-main = メイン
common-show-categories = カテゴリを表示
common-show-categories-title = カテゴリの表示・非表示を切り替え
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = 待機中{ $waiting }件、失敗{ $failed }件
common-downloads-failed = 失敗{ $count }件
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = その他

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = 探す
place-updates = 更新
place-history = 履歴
place-bookmarks = ブックマーク
place-downloads = ダウンロード
place-device = この端末
place-device-short = この端末
place-calendar = カレンダー
place-stats = 統計
place-favourites = お気に入り

## Private categories and blurred covers, switched in the menu

common-hide-private = 非公開を隠す
common-hide-private-title = 非公開カテゴリを再び隠す
common-show-private = 非公開を表示
common-show-private-title = 非公開カテゴリを表示
common-blur-switch = 表紙をぼかす
common-blur-switch-title = すべての表紙をぼかす、または元に戻す
# The dialog that shows private categories: for how long.
common-show-private-for = 表示する期間
common-show-private-visit = 今回のみ
# A title from a private category, opened while those are out of sight.
common-out-of-sight = 非表示中
common-out-of-sight-text = この作品は非公開カテゴリにあります。開くには非公開カテゴリを表示してください。

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = このアドレスにアクセスできる人は誰でもMangaroveを使えます。
common-open-warning = { $first }独自のログインを使うにはAUTH_USERとAUTH_PASSWORD_HASHを設定するか、ログインを求めるプロキシを前段に置いてください。方法はMangaroveのリポジトリのdocs/reverse-proxy.mdにあります。
common-open-warning-ok = わかりました

## Filter menus. $menu is the name of the menu.

common-filters = フィルター
common-filters-clear = フィルターをクリア
common-filter-any = すべて
common-filter-only = これだけ
common-filter-hide = 非表示
common-filter-show = 表示
common-filter-hidden = { $name }：非表示
common-filter-remove = フィルターを解除：{ $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = デフォルト
common-filter-descending = { $name }（降順）
common-filter-ascending = { $name }（昇順）

## Keys, as About and the reader list them

common-key-right = 右矢印キー
common-key-left = 左矢印キー
common-key-down = 下矢印キー
common-key-up = 上矢印キー
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first }または{ $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - と +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = ライブラリを検索
common-shortcut-next = 次の話
common-shortcut-previous = 前の話
common-shortcut-scroll = 自動スクロールの開始・停止
common-shortcut-speed = 自動スクロール中に速度を上げ下げ
common-shortcut-leave = リーダーを閉じる
common-letters-off = 1文字や記号1つのキーは設定でオフになっています。矢印キー、Space、Page Up、Page Down、Escは引き続き使えます。

## About, in Settings

common-about-text = Suwayomiライブラリのための高速なWebリーダーです。
common-about-keyboard = キーボード
common-about-website = ウェブサイト
# What changed in this version.
common-about-new = 新機能
common-about-source = ソースコード
common-about-report = 問題を報告
common-about-donate = Mangaroveを支援
common-about-license = GPL-3.0ライセンスのフリーソフトウェアです。
# In place of Suwayomi's version.
common-about-not-answering = 応答なし
common-about-untested = MangaroveはSuwayomiのビルド{ $oldest }〜{ $newest }でテストされており、{ $version }ではテストされていません。ほとんどの機能は動くはずですが、うまくいかない場合は報告してください。
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomiが次の項目を理解できませんでした：{ $fields }。APIが変わったようです。報告してください。

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = 未チェック
common-dot-answering = 応答あり
common-dot-slow = 応答が遅い
common-dot-unsure = 一度応答なし
common-dot-failing = 応答なし
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }（{ $seconds }秒）
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }：{ $error }
common-dot-checked = { $state }。{ $date }にチェック

## Pages that did not load

common-failure-title = このページを読み込めませんでした
common-failure-unreachable = MangaroveからSuwayomiに接続できません
# $address is the address Mangarove asked, as code.
common-failure-down = MangaroveはすべてをSuwayomi経由で読み込みます。{ $address }に問い合わせましたが、応答がありませんでした。よくある原因：
common-failure-down-starting = Suwayomiが起動していないか、まだ起動中です。1分ほどかかることがあります。
common-failure-down-address = SUWAYOMI_URLが別の場所を指しています。コンテナ内ではlocalhostはそのコンテナ自身を指すので、Suwayomiのコンテナ名かアドレスを使ってください。
common-failure-down-login = Suwayomiがログインを求めています。SUWAYOMI_AUTH、SUWAYOMI_USER、SUWAYOMI_PASSWORDを設定してください。

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomiから応答がありません
common-why-down-advice = MangaroveはすべてをSuwayomi経由で読み込みます。Suwayomiが再起動中かもしれません。少し待ってから再試行してください。
common-why-login = Suwayomiにログインを拒否されました
common-why-login-advice = Suwayomiはログインを求めていますが、Mangaroveのログイン情報を受け付けませんでした。サーバーのSUWAYOMI_AUTH、SUWAYOMI_USER、SUWAYOMI_PASSWORDを確認してから、Mangaroveを再起動してください。
common-why-unknown = この話はもう存在しません
common-why-unknown-advice = このリンクが作られてから、この作品のチャプター一覧が変わりました。作品を開いて、もう一度話を探してください。
common-why-gone = この話はソースからなくなりました
common-why-gone-advice = ソースで削除されたか、番号が振り直されました。チャプター一覧を更新すると、たいてい新しい番号で見つかります。
common-why-source = ソースに問題があります
common-why-source-advice = あとでもう一度試すか、作品を別のソースに移してください。
common-said-uninstalled = この拡張機能はもうインストールされていません。もう一度インストールするか、作品を別のソースに移してください。
common-said-slow = サイトの応答に時間がかかりすぎました。
common-said-busy = 短い時間にアクセスが多すぎたため、サイトが間を置くよう求めています。
common-said-blocked = サイトにアクセスを拒否されました。ロボットの確認のためであることが多いです。
common-said-login = サイトがログインを求めています。ソースの設定でログインできます。
common-said-gone = サイトにはもうありません。
common-said-broken = サイト側で障害が起きています。
common-said-unreachable = サイトが見つからないか、接続できません。停止中か、移転した可能性があります。
common-said-empty = このソースには、この作品の話がありません。
common-said-changed = サイトが変わり、拡張機能が読み取れません。拡張機能を更新するとたいてい直ります。
common-said-unclear = ソースで問題が起きました。
common-said-details = 技術的な詳細

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = 新しい話

## Texts for scripts

js-common-ok = OK
js-common-cancel = キャンセル
js-common-failed = うまくいきませんでした。もう一度お試しください。
js-common-pin-wrong = PINが違います。
js-common-pin-too-many = 間違いが多すぎます。数分待ってからお試しください。
# Under a search field: the searches made before on this device.
js-common-recent = 最近の検索
js-common-recent-clear = クリア
js-common-recent-remove = 「{ $search }」を最近の検索から削除

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = あなたのマンガライブラリ

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = ログイン
common-login-user = 名前
common-login-password = パスワード
common-login-button = ログイン
common-login-wrong = 名前とパスワードが一致しません。
common-login-resting = { $minutes ->
   *[other] 試行回数が多すぎます。{ $minutes }分後にもう一度お試しください。
}
# The form was sent from another site.
common-login-elsewhere = Mangarove自身のページからログインしてください。
common-login-failed = ログインできませんでした。サーバーがセッションを保存できませんでした。サーバーのログを確認してください。
# Answer to a script that is not signed in; rarely seen.
common-login-needed = 先にログインしてください。
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = { $provider }でログイン
common-login-oidc-down = { $provider }が応答しないため、現在はこの方法でログインできません。後でもう一度お試しください。
common-login-oidc-refused = { $provider }でログインが許可されなかったか、ログインが中止されました。
common-login-oidc-stale = このログインは別の場所で、または時間が経ちすぎてから開始されました。ここからもう一度始めてください。
common-login-oidc-token = { $provider }から応答がありましたが、内容を確認できませんでした。理由はサーバーのログにあります。
common-login-oidc-group = ログインはできていますが、Mangaroveを使えるグループに入っていません。
# On the login page after signing out.
common-login-signed-out = ログアウトしました。
common-updates-fresh = 新しい話がある作品：{ $count }件
common-find = すべてを検索
common-find-what = 作品・ページ・設定
js-common-find-sources = すべてのソースで「{ $text }」を検索
