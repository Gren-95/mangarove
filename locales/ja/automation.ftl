# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = 自動化
automation-intro = サーバーに保存され、すべての端末に適用されます。サーバーが自動で行うことです。
# The two choices of many settings here.
automation-off = オフ
automation-on = オン
# Opens the longer explanation under a setting.
automation-more = 詳しく

## Downloads

automation-downloads = ダウンロード
automation-ahead = 読んでいる間、次の話をダウンロードしておく
automation-ahead-help = ライブラリの作品で使えます。
automation-clean = 読んだらその話を削除
automation-keep = 残す
automation-delete = 削除
automation-clean-help = 自分でダウンロードした話やブックマークした話は削除されません。
automation-download-new = 新しい話をダウンロードしてから知らせる
automation-download-new-help = 「新しい話」で選んだカテゴリ、またはライブラリ全体の新しい話が対象です。メッセージは最大30分ダウンロードを待ち、保存できなかった話を知らせます。読んだ後の削除の対象にもなります。
automation-new-most = 1回のチェックでの1作品あたりの新しい話の上限
automation-new-most-help = 移動したばかりの作品が何百話もダウンロードしないようにします。
automation-limit = Mangaroveが自動でダウンロードしておく話の上限
automation-no-limit = 上限なし
automation-at-limit = 上限に達したら
automation-at-limit-stop = 停止して知らせる
automation-at-limit-oldest = 古い既読の話から削除
automation-at-limit-help = 数えられて削除されるのは、Mangarove自身がダウンロードしたものだけです。ディスクが見えている場合（DOWNLOADS_DIR）、空きがほとんどなくなればいずれにしても停止します。

## Chapters

automation-chapters = チャプター
automation-notes = 話の間のお知らせを省く
automation-notes-only = お知らせのみ
automation-notes-all = すべて
automation-notes-help = 45.5話や0話などは、休載、延期、予告といったお知らせだけのことがよくあります。後の話が出るか作品が完結すると、未読として数えられなくなり、読み進めるときに飛ばされます。「お知らせのみ」は短いものとお知らせと明記されたものだけを省き、外伝は残します。既読にはならず、作品ごとに残すこともできます。

## Sources

automation-sources = ソース
automation-source-checks = 各ソースがまだ応答するか確認する
# How often sources are asked.
automation-every-hours = { $count ->
    [1] 1時間ごと
   *[other] { $count }時間ごと
}
automation-daily = 毎日
automation-source-checks-help = 1回に1ソースずつ、人気一覧の最初のページを取得します。結果は各ソースの横に点で表示されます。

## Other sites

automation-other-sites = 他のサイト
automation-anilist = AniListから作品の詳細を取得
automation-anilist-help = AniListのスコア、レビュー、フォーラムのスレッドを表示し、AniListとリンクした作品では別名、詳細、関連作品も表示します。別名は、他のソースで作品を探したり、ライブラリの重複を見つけたりするのにも役立ちます。作品を調べると、作品名が別会社のAniListに送られます。その後はAniListの番号だけが送られます。アカウントは不要です。
automation-mangaupdates = MangaUpdatesから最新話とグループを取得
automation-mangaupdates-help = MangaUpdatesが把握している最新話を作品ページに表示するので、ソースが遅れているときや、どのグループが翻訳しているかがわかります。作品を調べると、作品名が別会社のMangaUpdatesに送られます。その後は数日ごとにMangaUpdatesの番号だけが送られます。アカウントは不要です。

## Komga and Kavita

automation-scanners = KomgaとKavita
automation-scan-after = ダウンロード後にスキャン
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = KomgaやKavitaもSuwayomiのダウンロードを読み込んでいる場合、話のダウンロードや削除の直後にMangaroveからスキャンを依頼できます。設定はサーバーで行います：{ $link }。
# After the name of a server, such as "Komga: ".
automation-scan-none = 次のダウンロード後にスキャンします。
# $ago is a time such as "3 min ago".
automation-scan-last = 最後のスキャン依頼：{ $ago }。
automation-scan-now = 今すぐスキャン
automation-read-sync = そちらでも既読にする
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = まだ何も送っていません。
automation-read-sync-last = 最後の送信：{ $ago }。
automation-read-sync-waiting = { $count ->
   *[other] { $count }話が待機中です。
}
automation-read-sync-help = Mangaroveで読んだ話は、KomgaやKavitaでも既読になります。ファイルで照合するため、CBZでダウンロードした話だけが対象です。サーバーにまだ表示されていない話は、次のスキャンまで（最長1週間）待機し、サーバーが停止している間も失われません。KomgaやKavitaで読んでもMangaroveは変わりません。

# When a scan was asked for, or chapters were last sent.
automation-ago-now = たった今
automation-ago-minutes = { $count }分前
automation-ago-hours = { $count }時間前
automation-ago-days = { $count }日前

## New chapters: messages and notifications

automation-new-chapters = 新しい話
automation-notify = 新しい話を知らせる
automation-notify-help = 下でオンにした端末への通知と、接続していればTelegramで知らせます。チェックごとに1通、話が本当に開けるようになってから送ります。
automation-categories = これらのカテゴリのみ
automation-categories-help = 何も選ばなければライブラリ全体が対象です。
automation-quiet = おやすみモード
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = 時間帯
automation-quiet-to = 〜
automation-quiet-help = メッセージはその時間が終わるまで待ち、その間に届いた話は1通にまとめて送ります。時刻はサーバーの時刻です。
automation-private = 非公開カテゴリ
automation-private-count = 件数のみ
automation-private-names = 作品名を表示
automation-private-help = 作品名なしの場合、メッセージは「非公開カテゴリに新しい話が1話」となります。
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = メッセージの言語
automation-language-default = デフォルト（English）
# A language whose translation is not finished yet.
automation-language-unfinished = { $name }（翻訳途中）
automation-language-help = Telegram、端末への通知、Webhookで使います。これらは端末なしで送られるため、端末から言語を取得できません。

## Notifications on this device

automation-push = この端末への通知
automation-push-no-key = サーバーが通知用のキーを作れませんでした。理由はサーバーのログにあります。
automation-push-looking = 確認中…
automation-push-switch-on = オンにする
automation-push-test = テスト通知を送る
automation-push-help = 上の設定どおりに、Mangaroveを閉じていても新しい話を通知します。iPhoneやiPadでは、先にMangaroveをホーム画面に追加してください。通知はブラウザのメーカー（Google、Mozilla、Apple、Microsoft）のプッシュサービスを経由しますが、作品名は含まれません。通知が届くと、アプリがMangaroveに新着を問い合わせます。
automation-push-devices = 端末
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = 、{ $day }から
automation-push-some-time = 以前
automation-push-remove = 削除
automation-push-remove-label = { $device }を削除
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $system }の{ $browser }
automation-push-device-unknown = ブラウザ
automation-push-unknown = このブラウザのプッシュサービスはMangaroveが対応していないものです
automation-push-not-on = この端末はオンになっていません

## Telegram

automation-telegram-refused = Telegramが前回のメッセージを完全に拒否しました：{ $why }。ボットがブロックされたか、トークンが変わった可能性があります。
automation-telegram-test = テストメッセージを送る
automation-telegram-unset = 新しい話のメッセージを受け取るには、サーバーでTELEGRAM_BOT_TOKENとTELEGRAM_CHAT_IDを設定してください。
automation-telegram-server = サーバーでTELEGRAM_BOT_TOKENとTELEGRAM_CHAT_IDが設定されているため、ここでは変更できません。
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = 接続済み：{ $bot }が{ $chat }にメッセージを送ります。
automation-telegram-token-end = 末尾が…{ $end }のトークン
automation-telegram-disconnect = 接続を解除
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = ボットを作ります。Telegramで{ $botfather }を開いて{ $command }を送り、名前と、botで終わるユーザー名を決めてください。トークンが返ってきます。
automation-telegram-step-token = ここにトークンを貼り付けてください。トークンはサーバーに保存され、最後の4文字だけが表示されます。
automation-telegram-token-label = ボットのトークン
automation-telegram-check = 確認
# $open is a button that opens the bot.
automation-telegram-step-start = ボットを開いて「開始」を押してください：{ $open }
automation-telegram-open = @{ $bot }を開く
automation-telegram-group = グループの場合は、ボットをグループに追加して、そこで{ $code }を送ってください。コードは10分間、1回だけ使えます。
automation-telegram-waiting = 「開始」が押されるのを待っています…
automation-telegram-chat-example = チャットID（例：123456789）
automation-telegram-chat-label = チャットID
automation-telegram-connect = 接続
# Why a bot could not be connected.
automation-telegram-on-server = Telegramはサーバーで設定されています
automation-telegram-not-token = ボットのトークンではないようです。トークンには123456:ABC-DEF…のようにコロンが入っています。
automation-telegram-token-refused = Telegramがこのトークンを受け付けませんでした。@BotFatherからもう一度コピーしてください。
automation-telegram-webhook = このボットはメッセージを別のプログラム（Webhook）に渡しているため、Mangaroveからコードが見えません。代わりにチャットIDを入力してください。
automation-telegram-other-reader = 別のプログラムがこのボットのメッセージを読んでいるため、Mangaroveからコードが見えません。代わりにチャットIDを入力してください。
automation-telegram-expired = コードの有効期限が切れました。最初からやり直してください。
automation-telegram-not-chat = チャットIDは123456789や-1001234567890のような数字か、@mychannelのようなチャンネル名です
automation-telegram-token-first = 先にボットのトークンを貼り付けてください
# $why is Telegram's answer.
automation-telegram-no-welcome = ウェルカムメッセージが届きませんでした：{ $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = あなたのチャット

## Webhooks

automation-webhooks = Webhook
automation-webhooks-intro = 何かが起きると、Mangaroveはこれらのアドレスを呼び出します。Home Assistant、ntfy、Discord、n8nなどで使えます。各呼び出しはWebhookのシークレットで署名されます。確認方法はMangaroveのリポジトリのdocs/automation.mdにあります。非公開カテゴリの作品は、メッセージと同じく件数だけになります。
automation-webhook-test = テスト
automation-webhook-copy-title = 呼び出しに署名するシークレットをコピー
automation-webhook-copy = シークレットをコピー
automation-webhook-remove-label = Webhookを削除
automation-webhook-remove = 削除
automation-webhook-local = このマシンか自分のネットワーク上のアドレスです。意図したアドレスか確認してください。
automation-webhook-switch-on = オンにする
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = { $since }から失敗しています。何回か再試行し、3日たつとオフになります。
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $mon }{ $day }日 { $time } UTC
automation-webhook-address = アドレス
# The kind of message a webhook gets.
automation-webhook-form = フォーム
automation-webhook-json = JSON（Home Assistant、n8nなど）
# Which events call the webhook.
automation-webhook-when = タイミング
automation-webhook-categories = 対象の作品
automation-webhook-categories-help = 何も選ばなければライブラリ全体が対象です。
automation-webhook-add = Webhookを追加
automation-webhook-choose-event = イベントを1つ以上選んでください
automation-webhook-most = Webhookは{ $count }個までです
automation-webhook-none = そのWebhookはありません
automation-webhook-not-address = http://またはhttps://で始まるアドレスを使ってください
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = 3日間失敗が続いたためオフにしました：{ $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = 10秒以内に応答なし
automation-webhook-redirect = { $status }：別のアドレスへのリダイレクトには従いませんでした
automation-webhook-status = 受信側が{ $status }を返しました

## Scripts on the Automation settings

js-automation-failed = うまくいきませんでした。もう一度お試しください。
js-automation-saved = 保存しました
js-automation-sent-telegram = 送信しました。Telegramを確認してください。
js-automation-push-ios = iPhoneやiPadでは、Mangaroveをホーム画面に追加してから、そこで通知をオンにしてください。
js-automation-push-none = このブラウザは通知を受け取れません。
js-automation-push-blocked = このサイトの通知はブロックされています。ブラウザのこのサイトの設定で許可してから、戻ってきてください。
js-automation-push-switch-off = オフにする
js-automation-push-switch-on = オンにする
js-automation-push-on = この端末でオンです。
js-automation-push-off = この端末でオフです。
# $why is what went wrong.
js-automation-failed-because = うまくいきませんでした：{ $why }
js-automation-push-sent = 送信しました。まもなく表示されるはずです。
# On the button after copying a secret.
js-automation-copied = コピーしました
js-automation-webhook-remove = このWebhookを削除しますか？
js-automation-webhook-remove-yes = 削除
js-automation-webhook-sent = 送信しました。受信側が応答しました。
js-automation-webhook-failed = 届きませんでした：{ $why }
js-automation-telegram-stop = Telegramへのメッセージ送信を停止しますか？ボット自体はそのまま残ります。
js-automation-telegram-stop-yes = 停止

## Favourites

automation-favourites-heading = お気に入り
automation-favourites = お気に入り
automation-favourites-help = 特に好きな作品に星を付けます。ライブラリに専用の行とフィルター、そして専用のページができます。作品は元のカテゴリに残ります。
automation-favourite-ahead = お気に入りでダウンロードしておく話数
automation-favourite-ahead-same = 他の作品と同じ
automation-favourite-ahead-help = お気に入りには上の数の代わりにこちらを使います。よく読む作品をいつでもすぐ読めるようにします。
automation-favourites-only = お気に入りのみ
automation-favourites-only-help = メッセージと通知は、選んだカテゴリにあるお気に入りの新しい話だけを知らせます。
