# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [1] 缺少第 { $first } 章
   *[other] 缺少第 { $first } 到 { $last } 章
}

## Saved searches, under Browse

other-search-needs-name = 保存的搜索需要一个名称
other-searches-at-most = 最多只能保存 { $most } 个搜索

## Favourites

favourites-title = 最爱
favourites-shown-as = 最爱显示方式
favourites-by-category = 按分类
favourites-together = 全部一起
favourites-none = 还没有最爱。在作品页上点星标，或在书库中用“选择”一次选中多部作品。
favourites-suwayomi-note = 最爱由 Mangarove 保存。Suwayomi 及其他配套应用不会显示。

## The setup walkthrough, on a first start

setup-title = 设置 Mangarove
setup-step = 第 { $step } 步，共 { $steps } 步
setup-welcome = 欢迎使用 Mangarove
setup-welcome-text = 开始前先做几个选择。每项都已选好默认值，之后都可以在设置中修改。
setup-device-note = 语言和主题保存在本设备上，因此每台手机或电脑都可以有自己的设置。
setup-favourites = 最爱
setup-favourites-text = 用星标标记你最喜欢的作品。它们会在每个分类中有自己的一行、一个筛选，以及一个汇集所有分类中最爱作品的页面，新章节排在最前。作品仍留在原来的分类中。
setup-other-sites = 来自其他网站的详情
setup-other-sites-text = 作品页可以显示来自 AniList 的讨论、别名和详情，以及来自 MangaUpdates 的最新章节和翻译组。为了找到这些信息，Mangarove 会把你的作品名称发送给这些网站。
setup-ready = 准备就绪
setup-ready-text = 就这些。在“浏览”中添加图源来查找作品，在设置中还有提前下载、新章节消息等更多选项。
setup-back = 上一步
setup-next = 下一步
setup-finish = 开始阅读

## Background work: a line in the menu, and pages that wait for it

work-dismiss = 隐藏此消息
work-refreshing-one = 正在刷新 { $title }
work-refreshing = 正在刷新作品：{ $done } / { $total }
work-refreshed = { $count ->
   *[other] 已刷新 { $count } 部作品
}
work-refresh-failed = { $count ->
   *[other] { $total } 部中有 { $count } 部未刷新：{ $reason }
}
work-refresh-failed-one = 未能刷新：{ $reason }
work-refresh-failed-named = 未能刷新：{ $title }。{ $reason }
work-moving = 正在迁移 { $title }
work-moving-a-title = 正在迁移作品
work-moved = 已迁移到新图源
work-move-failed = 未能迁移：{ $reason }
work-looking = 正在向扩展仓库查询新图源
work-looked = 图源列表已是最新
work-look-failed = 扩展仓库没有响应：{ $reason }
work-downloading = 正在下载章节：{ $done } / { $total }
work-downloaded = 下载完成
work-wait-details = 正在从 { $source } 获取详情和章节
work-wait-chapters = 正在从 { $source } 获取章节
work-wait-note = 离开此页面后仍会继续，进度显示在菜单中。
