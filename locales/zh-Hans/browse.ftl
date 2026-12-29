# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = 浏览
# The label of the search buttons, for screen readers.
browse-search = 搜索
browse-back = 返回
# The button that opens the page of installed sources.
browse-manage = 管理图源
browse-manage-hint = 添加图源、启用或停用、修改设置或移除
browse-search-all = 搜索所有图源
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = 最新作品
browse-latest-hint = 图源最近添加或更新的作品
browse-latest-none = 没有图源提供最新作品列表，或者目前都没有响应。
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = 隐藏成人内容
browse-hide-mature-hint = 不显示仅限成人的图源
browse-hide-source = 在最新作品中不显示 { $source }
browse-saved = 保存的搜索
browse-no-sources = 还没有图源
browse-no-sources-text = 图源是作品来自的网站。每个图源都包含在扩展中，而扩展来自扩展仓库。
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
   *[other] { $count } 个图源无响应
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }。
browse-asked-note = 会不时检查每个图源是否仍有响应。
browse-only-answering = 只看有响应的
browse-checking = 检查中…
browse-check-now = 立即检查
# While a search through every source runs; the page counts up as they answer.
browse-searching = 正在搜索 { $count } 个图源

## Source updates, at the top of Browse

browse-up-to-date = 图源都是最新的。
browse-updates = { $count ->
   *[other] { $count } 个图源更新
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = 上次检查：{ $when }。
browse-not-looked = 自 Mangarove 启动以来尚未检查更新。
browse-look-hint = 向扩展商店查询新版本
browse-look-now = 立即检查
browse-update-all = 全部更新
# The state of one source update.
browse-update-waiting = 等待中
browse-update-running = 更新中…
browse-update-failed = 失败
browse-try-again = 重试
browse-update-available = 有可用更新
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi 一直在忙于处理此图源，请稍后重试
browse-obsolete = { $count ->
   *[other] { $count } 个扩展已不再更新
}
browse-obsolete-text = 一旦网站改版，这些扩展就会彻底失效。请将它们的作品迁移到其他图源。
browse-move-all = 全部迁移
browse-move = 迁移
browse-obsolete-unused = 书库中没有作品使用它。

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = 匹配
browse-exact = 精确匹配
browse-all-results = 全部结果
browse-in-library = 已在书库
browse-show = 显示
browse-show-all = 全部
browse-show-owned = 在书库中
browse-show-not-owned = 不在书库中
browse-elsewhere = 已从其他图源在书库中
browse-hide = 浏览时隐藏
browse-hide-title = 浏览时隐藏 { $title }
browse-hide-dupes = 隐藏重复
browse-hide-dupes-hint = 不显示已从其他图源拥有的作品
browse-show-hidden = 显示已隐藏
# Under a title found under another of its names.
browse-other-name = 别名（据 AniList）
browse-saved-remove = 移除保存的搜索 { $name }
browse-remove = 移除

## One source

browse-check = 检查
browse-check-hint = 立即检查此图源是否有响应
browse-move-source = 迁移所有作品
browse-move-source-hint = 将书库中来自此图源的所有作品迁移到其他图源
# For screen readers: the tabs Popular and Latest.
browse-lists = 列表
browse-popular = 热门
browse-latest = 最新
browse-search-source = 搜索 { $source }
browse-filters = 筛选
browse-filters-count = 筛选（{ $count }）
browse-save-search = 保存搜索
browse-save-search-hint = 将此搜索及其筛选条件以一个名称保存，所有设备可用
# $filters are the names of the filters, as the source calls them.
browse-lost = 此图源已不再提供保存的搜索中的部分筛选条件，因此已省略：{ $filters }。
browse-asking = 正在向 { $source } 获取作品
browse-no-exact-page = 本页没有精确匹配。“全部结果”中有 { $count } 个宽松匹配的结果。
browse-nothing = 没有找到。试试少用几个词。
browse-nothing-here = 此图源在这里没有内容。
# For screen readers: the links to other pages of results.
browse-pages = 页码
browse-previous = 上一页
browse-more = 更多作品
browse-next = 下一页
browse-loading = 加载中
browse-clear = 清除
browse-show-results = 显示结果

## Sources: installed extensions, adding them, and repositories

sources-title = 图源
sources-tab-installed = 已安装
sources-add = 添加图源
sources-repos = 扩展仓库
sources-browse = 浏览
sources-settings = 设置
sources-remove = 移除
sources-cancel = 取消
sources-no-extensions = 还没有安装任何扩展。图源包含在扩展中。
sources-installed-text = 每个扩展包含一个或多个图源。停用的图源仍会保持安装，但不会出现在浏览中。
sources-titles = { $count ->
    [0] 书库中没有作品
   *[other] 书库中有 { $count } 部作品
}
# $repo is the name or address of a repository.
sources-from = 来自 { $repo }
sources-obsolete = 已不再更新
# Opens the list of sources of one extension.
sources-own = { $count ->
    [1] 其图源
   *[other] { $count } 个图源
}
sources-switch-on = 启用 { $source }
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] 没有作品
   *[other] { $count } 部作品
}
sources-remove-warning = 书库中有 { $titles } 使用 { $extension }。没有它，这些作品将无法获取新章节，未下载的章节也无法打开。请先将它们迁移到其他图源。
sources-move-first = 先迁移
sources-remove-anyway = 仍然移除
sources-in-use = { $count ->
   *[other] 书库中有 { $count } 部作品使用它。请先迁移，或仍然移除。
}
sources-remove-failed = 未能移除。Suwayomi 返回：{ $cause }
sources-failed = 操作失败。Suwayomi 返回：{ $cause }

## Adding sources

sources-need-repo = 需要先添加扩展仓库
sources-need-repo-text = 图源包含在扩展中，而扩展来自扩展仓库：由其他人维护的列表。添加一个后，它提供的内容就会显示在这里。
sources-add-repo = 添加扩展仓库
sources-search = 搜索扩展
sources-language = 语言
sources-languages-in-use = 你使用的语言
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = 你使用的语言（{ $languages }）
sources-all-languages = 所有语言
sources-found = { $count ->
   *[other] { $count } 个扩展
}
sources-found-left-out = { $count } 个扩展。已省略 { $left } 个带内容警告的扩展。
sources-hide-warned = 隐藏带内容警告的
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = 扩展仓库刚才没有响应，所以此列表可能是旧的。{ $cause }
sources-look-timeout = 30 秒内无响应
sources-nothing-offered = 扩展仓库暂时没有提供任何内容。请稍后再查看，或在“扩展仓库”中检查它们的地址。
sources-nothing-fits = 没有符合的结果。试试少用几个词，或选择“所有语言”。
sources-page = 第 { $page } 页，共 { $pages } 页
sources-warning = 内容警告
sources-warning-adults = 其作品仅限成人
sources-warning-some-adults = 其部分作品仅限成人
# That an extension is installed.
sources-installed = 已安装
sources-install = 安装
sources-install-failed = 未能安装。Suwayomi 返回：{ $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi 没有安装它。它的扩展仓库可能已不再提供它：请检查新版本后重试。
sources-install-unread = 已安装，但无法读取其图源：{ $cause }
sources-languages-question = 已安装。它有 { $count } 种语言的图源。你想要哪些？
sources-languages-others = 其他的会保持安装但处于停用状态。之后可在“已安装”中修改。
sources-switch-on-chosen = 启用
sources-browse-popular = 浏览热门
sources-open = 打开
sources-choose-language = 请至少选择一种语言。

## The settings of one source

sources-settings-text = 此图源的设置，保存在 Suwayomi 中。每项更改会立即保存。
sources-no-settings = 此图源没有设置。
sources-not-saved = 未保存。Suwayomi 返回：{ $cause }

## Repositories

sources-repo-warning = 图源包含在扩展中，而扩展来自扩展仓库。扩展是其他人编写的代码，运行在 Suwayomi 所在的服务器上。请只添加你信任的扩展仓库。
sources-repo-no-suggestions = Mangarove 不推荐任何扩展仓库。扩展仓库的地址通常以 index.min.json 结尾。
sources-repo-before = 添加之前
sources-repo-used = { $count ->
    [0] 你的扩展都不来自它
   *[other] 你有 { $count } 个扩展来自它
}
sources-repo-remove-hint = 移除此扩展仓库
sources-repo-what = 什么是扩展仓库？
sources-repo-add-label = 通过地址添加扩展仓库
sources-repo-add = 添加
sources-repo-understood = 我了解扩展是其他人编写的代码，会在服务器上运行。
sources-repo-not-address = 这不是网址。扩展仓库地址以 https:// 开头
sources-repo-added-already = 此扩展仓库已添加。
sources-repo-unreadable = Suwayomi 无法读取该地址上的扩展仓库。它返回：{ $cause }

## Names of the languages of extensions

sources-lang-many = 多语言
sources-lang-en = 英语
sources-lang-es = 西班牙语
sources-lang-es-419 = 西班牙语（拉丁美洲）
sources-lang-fr = 法语
sources-lang-de = 德语
sources-lang-it = 意大利语
sources-lang-pt = 葡萄牙语
sources-lang-pt-br = 葡萄牙语（巴西）
sources-lang-ru = 俄语
sources-lang-uk = 乌克兰语
sources-lang-pl = 波兰语
sources-lang-tr = 土耳其语
sources-lang-ar = 阿拉伯语
sources-lang-ja = 日语
sources-lang-ko = 韩语
sources-lang-zh = 中文
sources-lang-zh-hans = 中文（简体）
sources-lang-zh-hant = 中文（繁体）
sources-lang-id = 印度尼西亚语
sources-lang-vi = 越南语
sources-lang-th = 泰语

## Moving one title to another source

moving-title = 迁移到其他图源
# $title is the title being moved.
moving-heading = 迁移 { $title }
moving-text = 在另一个图源中选择同一部作品。已读章节、书签和分类会一并迁移。
moving-look-for = 要查找的作品
# $names are other names of the title, from AniList.
moving-other-names = 如果这个名称找不到结果，还会查找 { $names }。
moving-to-itself = 作品不能迁移到它自己
moving-no-chapters-short = 新图源没有章节
moving-confirm = 迁移这部作品？
# Above the old and the new title.
moving-from = 从
moving-to = 到
moving-not-installed = 图源未安装
moving-chapters = { $count } 章
moving-plan-read = 要标为已读的章节：{ $count }。在旧图源中已读：{ $read }。
moving-plan-started = 保留阅读页码的已开始章节：{ $count }。
moving-plan-bookmarks = 一并迁移的书签：{ $count }。
moving-plan-leaves = 旧作品将从书库中移除。已从中下载的章节仍保留在服务器上。
moving-no-chapters = 新图源没有这部作品的章节，因此无法迁移过去。
moving-use-in-list = 在迁移列表中使用这一个
moving-move = 迁移作品

## Moving many titles at once

moving-many-title = 迁移作品
moving-many-heading = { $count ->
   *[other] 将 { $count } 部作品迁移到其他图源
}
moving-many-none = 没有要迁移的作品。
# $titles are the first five titles.
moving-titles-and-more = { $titles } 及另外 { $count } 部
moving-sources-order = 按以下顺序在这些图源中查找
moving-sources-order-text = 每部作品会先在第一个图源中查找；找不到则在下一个中查找。你确认之前不会迁移任何作品。
moving-source-up = 上移 { $source }
moving-source-down = 下移 { $source }
moving-look = 开始查找
moving-list-title = 迁移中的作品
moving-list-empty = 没有正在迁移的作品。在书库中选择作品，然后点“迁移”。
moving-list-count = { $count ->
   *[other] { $count } 部作品。
}
moving-list-looking = 还在查找 { $count } 部。
moving-list-summary = 已迁移 { $moved } 部，待确认 { $check } 部，未找到 { $missing } 部，失败 { $failed } 部，已跳过 { $skipped } 部。
moving-accept-sure = 接受 { $count } 个保留所有章节的精确匹配
moving-clear = 清空列表
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }，{ $chapters } 章，已读 { $read } 章
moving-looking = 查找中…
moving-did-not-move = 未迁移：{ $why }
moving-skipped = 已跳过
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }，{ $chapters } 章
moving-candidate-author = { $source }，{ $chapters } 章，{ $author }
moving-similar = 名称相似
moving-missing = 缺少 { $count } 章
moving-other-matches = { $count ->
   *[other] 另有 { $count } 个匹配
}
moving-moving = 迁移中…
moving-moved = 已迁移
moving-no-match = 无匹配
moving-accept = 接受
moving-choose-another = 选择其他
moving-by-hand = 手动查找
moving-skip = 跳过
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = 未找到。{ $errors }
moving-not-in-sources = 所选图源中没有此名称的作品
moving-gone = 该作品已从 Suwayomi 中消失
moving-source-no-answer = { $source }：无响应

## Texts for scripts

js-browse-failed = 操作失败，请重试。
js-browse-loading = 正在加载更多作品
js-browse-the-end = 没有更多作品了
js-browse-hidden = 已在浏览中隐藏。迁移作品时仍会显示。
js-browse-source-hidden = 已从最新作品中移除。显示已隐藏的内容即可恢复。
js-browse-searched = 已搜索 { $done } / { $total } 个图源
js-browse-found-in = 在 { $total } 个图源中的 { $count } 个中找到
js-browse-no-exact = 没有精确匹配
js-browse-nothing = 没有找到。试试少用几个词。
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
   *[other] “全部结果”中有 { $count } 个宽松匹配的结果
}
js-browse-no-answer = { $count } 个无响应
js-browse-no-filters = 此图源没有筛选条件。
js-browse-filters-failed = 筛选条件未能加载。请关闭后重试。
js-browse-checking = 检查中…
js-browse-save-as = 将此搜索保存为：
js-browse-save = 保存
js-browse-updating = 更新中…
js-browse-installing = 安装中…
js-browse-installed = 已安装
js-browse-try-again = 重试
js-browse-choose-language = 请至少选择一种语言。
js-browse-remove-extension = 移除 { $name }？
js-browse-remove = 移除
js-browse-saving = 保存中…
js-browse-saved = 已保存
js-browse-adding = 添加中…
js-browse-add = 添加
js-browse-remove-repo = 移除此扩展仓库？
js-browse-remove-repo-used = { $count ->
    [1] 移除此扩展仓库？来自它的扩展会保留，但不会再获得更新。
   *[other] 移除此扩展仓库？来自它的 { $count } 个扩展会保留，但不会再获得更新。
}
js-browse-choose-source = 请至少选择一个图源。
