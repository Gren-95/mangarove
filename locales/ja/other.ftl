# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [1] 第{ $first }話がありません
   *[other] 第{ $first }話から第{ $last }話がありません
}

## Saved searches, under Browse

other-search-needs-name = 保存する検索には名前が必要です
other-searches-at-most = 保存できる検索は{ $most }件までです

## Favourites

favourites-title = お気に入り
favourites-shown-as = お気に入りの表示
favourites-by-category = カテゴリ別
favourites-together = まとめて表示
favourites-none = お気に入りはまだありません。作品のページで星を付けるか、ライブラリの「選択」で複数選んでください。
favourites-suwayomi-note = お気に入りはMangaroveが保存します。Suwayomiやそのほかのアプリには表示されません。

## The setup walkthrough, on a first start

setup-title = Mangaroveのセットアップ
setup-step = ステップ { $step }/{ $steps }
setup-welcome = Mangaroveへようこそ
setup-welcome-text = 始める前にいくつか選んでください。どれも最初から選択済みで、あとから設定でいつでも変更できます。
setup-device-note = 言語とテーマはこの端末に保存されるので、スマホやパソコンごとに別々に設定できます。
setup-favourites = お気に入り
setup-favourites-text = 特に好きな作品に星を付けましょう。各カテゴリに専用の行とフィルターができ、すべてのカテゴリから集めて新しい話のある作品を先頭に並べるページもできます。作品は元のカテゴリに残ります。
setup-other-sites = 他のサイトからの情報
setup-other-sites-text = 作品のページに、AniListからの感想、別名、詳細と、MangaUpdatesからの最新話とグループを表示できます。これらを調べるため、Mangaroveは作品名をこれらのサイトに送ります。
setup-ready = 準備完了
setup-ready-text = これで完了です。「探す」でソースを追加して作品を見つけましょう。先読みダウンロードや新しい話のメッセージなどは設定にあります。
setup-back = 戻る
setup-next = 次へ
setup-finish = 読み始める

## Background work: a line in the menu, and pages that wait for it

work-dismiss = このお知らせを隠す
work-refreshing-one = { $title }を更新中
work-refreshing = 作品を更新中：{ $total }件中{ $done }件
work-refreshed = { $count ->
   *[other] { $count }作品を更新しました
}
work-refresh-failed = { $count ->
   *[other] { $total }件中{ $count }件を更新できませんでした：{ $reason }
}
work-refresh-failed-one = 更新できませんでした：{ $reason }
work-refresh-failed-named = 更新できませんでした：{ $title }。{ $reason }
work-moving = { $title }を移動中
work-moving-a-title = 作品を移動中
work-moved = 新しいソースに移動しました
work-move-failed = 移動できませんでした：{ $reason }
work-looking = リポジトリに新しいソースを問い合わせ中
work-looked = ソース一覧は最新です
work-look-failed = リポジトリから応答がありませんでした：{ $reason }
work-downloading = 話をダウンロード中：{ $total }話中{ $done }話
work-downloaded = ダウンロードが完了しました
work-wait-details = { $source }から詳細と話を取得中
work-wait-chapters = { $source }から話を取得中
work-wait-note = ページを離れても続きます。進み具合はメニューに表示されます。
