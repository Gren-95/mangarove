# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = 探す
# The label of the search buttons, for screen readers.
browse-search = 検索
browse-back = 戻る
# The button that opens the page of installed sources.
browse-manage = ソースを管理
browse-manage-hint = ソースの追加、オン・オフ、設定の変更、削除
browse-search-all = すべてのソースを検索
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = 最新の作品
browse-latest-hint = ソースが最近追加・更新した作品
browse-latest-none = 最新の作品を一覧にしているソースがないか、今はどのソースも応答していません。
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = 成人向けを非表示
browse-hide-mature-hint = 成人向けのみのソースを除きます
browse-hide-source = { $source } を最新の作品から外す
browse-saved = 保存した検索
browse-no-sources = ソースはまだありません
browse-no-sources-text = ソースは作品を提供するサイトです。ソースは拡張機能に含まれ、拡張機能はリポジトリから入手します。
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
   *[other] { $count }件のソースが応答しません
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }。
browse-asked-note = 各ソースには、まだ応答するかを時々確認しています。
browse-only-answering = 応答するソースのみ
browse-checking = 確認中…
browse-check-now = 今すぐ確認
# While a search through every source runs; the page counts up as they answer.
browse-searching = { $count }件のソースを検索中

## Source updates, at the top of Browse

browse-up-to-date = ソースは最新です。
browse-updates = { $count ->
   *[other] ソースのアップデート{ $count }件
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = 最終確認：{ $when }。
browse-not-looked = Mangaroveの起動後、アップデートはまだ確認していません。
browse-look-hint = 拡張機能ストアに新しいバージョンを問い合わせる
browse-look-now = 今すぐ確認
browse-update-all = すべてアップデート
# The state of one source update.
browse-update-waiting = 待機中
browse-update-running = アップデート中…
browse-update-failed = 失敗
browse-try-again = 再試行
browse-update-available = アップデートあり
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomiがこのソースの処理で忙しいままでした。後で再試行してください
browse-obsolete = { $count ->
   *[other] { $count }件の拡張機能はもうアップデートされません
}
browse-obsolete-text = サイトが変わると、これらは二度と動かなくなります。作品を別のソースに移してください。
browse-move-all = すべて移動
browse-move = 移動
browse-obsolete-unused = ライブラリにこれを使う作品はありません。

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = 一致
browse-exact = 完全一致
browse-all-results = すべての結果
browse-in-library = ライブラリにあり
browse-show = 表示
browse-show-all = すべて
browse-show-owned = ライブラリ内
browse-show-not-owned = ライブラリ外
browse-elsewhere = 別のソースからライブラリにあります
browse-hide = 探すで非表示
browse-hide-title = { $title } を探すで非表示
browse-hide-dupes = 重複を非表示
browse-hide-dupes-hint = 別のソースから持っている作品を除く
browse-show-hidden = 非表示を表示
# Under a title found under another of its names.
browse-other-name = 別名（AniListより）
browse-saved-remove = 保存した検索「{ $name }」を削除
browse-remove = 削除

## One source

browse-check = 確認
browse-check-hint = このソースが応答するか今すぐ確認
browse-move-source = すべての作品を移動
browse-move-source-hint = このソースのライブラリ内の作品をすべて別のソースに移す
# For screen readers: the tabs Popular and Latest.
browse-lists = 一覧
browse-popular = 人気
browse-latest = 最新
browse-search-source = { $source }を検索
browse-filters = フィルター
browse-filters-count = フィルター（{ $count }）
browse-save-search = 検索を保存
browse-save-search-hint = この検索とフィルターに名前を付けて、すべての端末用に保存
# $filters are the names of the filters, as the source calls them.
browse-lost = 保存した検索の一部のフィルターがこのソースになくなったため、省きました：{ $filters }。
browse-asking = { $source } に作品を問い合わせています
browse-no-exact-page = このページに完全一致はありません。近い結果{ $count }件が「すべての結果」にあります。
browse-nothing = 見つかりませんでした。言葉を減らしてみてください。
browse-nothing-here = このソースにはここに表示するものがありません。
# For screen readers: the links to other pages of results.
browse-pages = ページ
browse-previous = 前へ
browse-more = さらに表示
browse-next = 次へ
browse-loading = 読み込み中
browse-clear = クリア
browse-show-results = 結果を表示

## Sources: installed extensions, adding them, and repositories

sources-title = ソース
sources-tab-installed = インストール済み
sources-add = ソースを追加
sources-repos = リポジトリ
sources-browse = 探す
sources-settings = 設定
sources-remove = 削除
sources-cancel = キャンセル
sources-no-extensions = 拡張機能はまだインストールされていません。ソースは拡張機能に含まれています。
sources-installed-text = 各拡張機能には1つ以上のソースが含まれます。オフにしたソースはインストールされたままですが、「探す」には表示されません。
sources-titles = { $count ->
    [0] ライブラリに作品なし
   *[other] ライブラリに{ $count }作品
}
# $repo is the name or address of a repository.
sources-from = 入手元：{ $repo }
sources-obsolete = アップデート終了
# Opens the list of sources of one extension.
sources-own = { $count ->
    [1] ソース
   *[other] ソース{ $count }件
}
sources-switch-on = { $source }をオンにする
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] 作品なし
   *[other] { $count }作品
}
sources-remove-warning = ライブラリの{ $titles }が{ $extension }を使っています。これがないと新しい話は届かず、ダウンロードしていない話は開けません。先に別のソースに移してください。
sources-move-first = 先に移動する
sources-remove-anyway = それでも削除
sources-in-use = { $count ->
   *[other] ライブラリの{ $count }作品がこれを使っています。先に移動するか、それでも削除してください。
}
sources-remove-failed = 削除できませんでした。Suwayomiからのメッセージ：{ $cause }
sources-failed = うまくいきませんでした。Suwayomiからのメッセージ：{ $cause }

## Adding sources

sources-need-repo = まずリポジトリが必要です
sources-need-repo-text = ソースは拡張機能に含まれ、拡張機能はリポジトリ（他の人が管理している一覧）から入手します。リポジトリを追加すると、提供されているものがここに表示されます。
sources-add-repo = リポジトリを追加
sources-search = 拡張機能を検索
sources-language = 言語
sources-languages-in-use = 使用中の言語
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = 使用中の言語（{ $languages }）
sources-all-languages = すべての言語
sources-found = { $count ->
   *[other] 拡張機能{ $count }件
}
sources-found-left-out = 拡張機能{ $count }件。内容に関する警告がある{ $left }件を除いています。
sources-hide-warned = 内容に関する警告があるものを隠す
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = リポジトリから今は応答がなかったため、この一覧は古い可能性があります。{ $cause }
sources-look-timeout = 30秒以内に応答なし
sources-nothing-offered = リポジトリにはまだ何もありません。後でもう一度確認するか、「リポジトリ」でアドレスを確認してください。
sources-nothing-fits = 一致するものはありません。言葉を減らすか、「すべての言語」で試してください。
sources-page = { $page }/{ $pages }ページ
sources-warning = 内容に関する警告
sources-warning-adults = 成人向けの作品のみです
sources-warning-some-adults = 一部に成人向けの作品があります
# That an extension is installed.
sources-installed = インストール済み
sources-install = インストール
sources-install-failed = インストールできませんでした。Suwayomiからのメッセージ：{ $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomiがインストールしませんでした。リポジトリにもうないのかもしれません。新しいバージョンを確認して、もう一度お試しください。
sources-install-unread = インストールしましたが、ソースを読み込めませんでした：{ $cause }
sources-languages-question = インストールしました。{ $count }言語のソースがあります。どれを使いますか？
sources-languages-others = その他はインストールされたまま、オフになります。後で「インストール済み」から変更できます。
sources-switch-on-chosen = オンにする
sources-browse-popular = 人気を見る
sources-open = 開く
sources-choose-language = 言語を1つ以上選んでください。

## The settings of one source

sources-settings-text = このソースの設定で、Suwayomiに保存されます。変更はすぐに保存されます。
sources-no-settings = このソースに設定はありません。
sources-not-saved = 保存できませんでした。Suwayomiからのメッセージ：{ $cause }

## Repositories

sources-repo-warning = ソースは拡張機能に含まれ、拡張機能はリポジトリから入手します。拡張機能は他の人が書いたコードで、Suwayomiのあるサーバー上で動きます。信頼できるリポジトリだけを追加してください。
sources-repo-no-suggestions = Mangaroveからはリポジトリを推奨していません。リポジトリのアドレスはたいていindex.min.jsonで終わります。
sources-repo-before = 追加する前に
sources-repo-used = { $count ->
    [0] ここから入手した拡張機能はありません
   *[other] { $count }件の拡張機能をここから入手しています
}
sources-repo-remove-hint = このリポジトリを削除
sources-repo-what = リポジトリとは？
sources-repo-add-label = アドレスでリポジトリを追加
sources-repo-add = 追加
sources-repo-understood = 拡張機能は他の人のコードで、サーバー上で動くことを理解しています。
sources-repo-not-address = Webアドレスではありません。リポジトリのアドレスはhttps://で始まります
sources-repo-added-already = このリポジトリはすでに追加されています。
sources-repo-unreadable = Suwayomiがそのアドレスのリポジトリを読み込めませんでした。メッセージ：{ $cause }

## Names of the languages of extensions

sources-lang-many = 多言語
sources-lang-en = 英語
sources-lang-es = スペイン語
sources-lang-es-419 = スペイン語（ラテンアメリカ）
sources-lang-fr = フランス語
sources-lang-de = ドイツ語
sources-lang-it = イタリア語
sources-lang-pt = ポルトガル語
sources-lang-pt-br = ポルトガル語（ブラジル）
sources-lang-ru = ロシア語
sources-lang-uk = ウクライナ語
sources-lang-pl = ポーランド語
sources-lang-tr = トルコ語
sources-lang-ar = アラビア語
sources-lang-ja = 日本語
sources-lang-ko = 韓国語
sources-lang-zh = 中国語
sources-lang-zh-hans = 中国語（簡体字）
sources-lang-zh-hant = 中国語（繁体字）
sources-lang-id = インドネシア語
sources-lang-vi = ベトナム語
sources-lang-th = タイ語

## Moving one title to another source

moving-title = 別のソースに移す
# $title is the title being moved.
moving-heading = { $title }を移動
moving-text = 別のソースで同じ作品を選んでください。既読の話、ブックマーク、カテゴリも引き継がれます。
moving-look-for = 探す作品
# $names are other names of the title, from AniList.
moving-other-names = この名前で見つからない場合は、{ $names }でも探します。
moving-to-itself = 作品を同じ作品に移すことはできません
moving-no-chapters-short = 新しいソースに話がありません
moving-confirm = この作品を移動しますか？
# Above the old and the new title.
moving-from = 移動元
moving-to = 移動先
moving-not-installed = ソース未インストール
moving-chapters = { $count }話
moving-plan-read = 既読にする話：{ $count }。古いソースで既読：{ $read }。
moving-plan-started = 読みかけのページを引き継ぐ話：{ $count }。
moving-plan-bookmarks = 引き継ぐブックマーク：{ $count }。
moving-plan-leaves = 古い作品はライブラリから外れます。古い作品からダウンロード済みの話はサーバーに残ります。
moving-no-chapters = 新しいソースにはこの作品の話がないため、移動できません。
moving-use-in-list = 移動リストでこれを使う
moving-move = 作品を移動

## Moving many titles at once

moving-many-title = 作品を移動
moving-many-heading = { $count ->
   *[other] { $count }作品を別のソースに移動
}
moving-many-none = 移動する作品はありません。
# $titles are the first five titles.
moving-titles-and-more = { $titles }ほか{ $count }作品
moving-sources-order = これらのソースをこの順番で探す
moving-sources-order-text = 各作品をまず最初のソースで探し、なければ次のソースで探します。承認するまで何も移動しません。
moving-source-up = { $source }を上へ
moving-source-down = { $source }を下へ
moving-look = 探す
moving-list-title = 移動中の作品
moving-list-empty = 移動中のものはありません。ライブラリで作品を選んで「移動」を選んでください。
moving-list-count = { $count ->
   *[other] { $count }作品。
}
moving-list-looking = あと{ $count }作品を検索中。
moving-list-summary = 移動済み{ $moved }、要確認{ $check }、見つからず{ $missing }、失敗{ $failed }、スキップ{ $skipped }。
moving-accept-sure = すべての話を引き継げる完全一致{ $count }件を承認
moving-clear = リストをクリア
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }、{ $chapters }話、既読{ $read }話
moving-looking = 検索中…
moving-did-not-move = 移動しませんでした：{ $why }
moving-skipped = スキップ
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }、{ $chapters }話
moving-candidate-author = { $source }、{ $chapters }話、{ $author }
moving-similar = 似た名前
moving-missing = { $count }話が欠けています
moving-other-matches = { $count ->
   *[other] 他の候補{ $count }件
}
moving-moving = 移動中…
moving-moved = 移動済み
moving-no-match = 一致なし
moving-accept = 承認
moving-choose-another = 別のものを選ぶ
moving-by-hand = 手動で探す
moving-skip = スキップ
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = 見つかりませんでした。{ $errors }
moving-not-in-sources = 選んだソースにこの名前の作品はありません
moving-gone = この作品はSuwayomiからなくなりました
moving-source-no-answer = { $source }：応答なし

## Texts for scripts

js-browse-failed = うまくいきませんでした。もう一度お試しください。
js-browse-loading = 作品を読み込んでいます
js-browse-the-end = これ以上の作品はありません
js-browse-hidden = 探すで非表示にしました。作品の移動時には表示されます。
js-browse-source-hidden = 最新の作品から外しました。非表示の項目を表示すると戻せます。
js-browse-searched = { $total }件中{ $done }件のソースを検索済み
js-browse-found-in = { $total }件中{ $count }件のソースで見つかりました
js-browse-no-exact = 完全一致なし
js-browse-nothing = 見つかりませんでした。言葉を減らしてみてください。
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
   *[other] 近い結果{ $count }件が「すべての結果」にあります
}
js-browse-no-answer = { $count }件は応答なし
js-browse-no-filters = このソースにフィルターはありません。
js-browse-filters-failed = フィルターを読み込めませんでした。閉じてからもう一度お試しください。
js-browse-checking = 確認中…
js-browse-save-as = この検索の保存名：
js-browse-save = 保存
js-browse-updating = アップデート中…
js-browse-installing = インストール中…
js-browse-installed = インストール済み
js-browse-try-again = 再試行
js-browse-choose-language = 言語を1つ以上選んでください。
js-browse-remove-extension = { $name }を削除しますか？
js-browse-remove = 削除
js-browse-saving = 保存中…
js-browse-saved = 保存しました
js-browse-adding = 追加中…
js-browse-add = 追加
js-browse-remove-repo = このリポジトリを削除しますか？
js-browse-remove-repo-used = { $count ->
    [1] このリポジトリを削除しますか？ここから入手した拡張機能は残りますが、今後はアップデートされません。
   *[other] このリポジトリを削除しますか？ここから入手した{ $count }件の拡張機能は残りますが、今後はアップデートされません。
}
js-browse-choose-source = ソースを1つ以上選んでください。
