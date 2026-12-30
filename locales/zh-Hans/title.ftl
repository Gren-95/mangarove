# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = 返回
# The cover; it opens a larger view.
title-larger-cover = 放大封面
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = 开始阅读 { $chapter }
title-continue = 继续阅读 { $chapter }
# Every chapter is read: from the last one again.
title-reread = 重读 { $chapter }
title-in-library = 已在书库
title-remove = 移除
title-remove-question = 从书库中移除这部作品？
title-add = 加入书库
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = 这部作品似乎已在你的书库中：
# After a title in that list: the source it is read from.
title-already-from = 来自 { $source }
title-source-not-installed = 图源未安装
title-compare = 比较
title-refresh = 刷新
title-refresh-hint = 向图源查询新章节
title-share = 分享
title-share-hint = 分享或复制链接
title-source-gone = 这部作品的图源已不再安装，所以不会再获取新章节。使用“迁移”选择另一个图源。

## Tabs: About, Comments, Other

title-tabs = 作品详情
title-tab-about = 简介
title-tab-comments = 评论
title-tab-other = 其他
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status }，来自 { $source }
title-no-tags = 暂无标签。
title-tag-in-library = 书库中带有“{ $tag }”标签的作品
# A small search button after a tag.
title-tag-in-source = 在此图源中搜索“{ $tag }”
title-tag-in-source-hint = 在此图源中查找
# Unfolds the tags; $count is how many there are.
title-show-all = 显示全部 { $count } 个
title-show-fewer = 收起
# Unfold and fold a long text.
title-more = 展开
title-less = 收起
title-no-description = 图源没有提供简介。
title-loading = 加载中…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = 评分、评论和论坛帖子可以来自 AniList。请在{ $link }中开启。
title-comments-off-link = 设置的“自动化”
title-move = 迁移到其他图源
title-open-at-source = 在图源网站上打开
title-new-cover = 更新封面
title-new-cover-hint = 获取图源当前的封面
title-categories = 分类
title-note = 笔记
title-note-hint = 你自己对这部作品的笔记
title-edit-note = 编辑
title-add-note = 添加笔记
title-note-example = 例如：读到比武大会
title-note-kept = 保存在 Suwayomi 中，所以每台设备都能看到。书库搜索也会搜索笔记。
title-cancel = 取消
title-save = 保存
title-done = 完成
# The larger cover.
title-cover-of = { $title } 的封面
# The name of the file when the cover is saved.
title-cover-file = { $title } 封面

## Where the text comes from, such as "From AniList"

title-from = 来自 { $source }

## AniList: names and facts in the About tab

title-also-called = 别名
title-all-names = 所有名称
title-fewer-names = 收起名称
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $year } 年的{ $kind }，{ $status }
    [ky] { $year } 年的{ $kind }
    [ks] { $kind }，{ $status }
    [ys] { $year } 年起，{ $status }
    [y] { $year } 年起
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = 作画与原作：{ $names }
title-facts-story-and-art = 原作：{ $story }，作画：{ $art }
title-facts-story = 原作：{ $names }
title-facts-art = 作画：{ $names }
title-more-from-anilist = AniList 上的更多信息
title-description = 简介
title-tags = 标签
title-related = 相关作品
title-similar = 类似作品
title-search-sources = 在你的图源中搜索
title-name-opens-search = 点击名称可在你的图源中搜索。

## AniList and MangaUpdates: finding the title there

title-anilist-ask = 关于这部作品的评分、评论和论坛帖子。查找时会将作品名称发送给 AniList。
title-find-on-anilist = 在 AniList 上查找
title-mu-ask = 各处已发布的最新章节，以及哪些翻译组在翻译这部作品。查找时会将作品名称发送给 MangaUpdates。
title-find-on-mu = 在 MangaUpdates 上查找
# $name is the name that was looked for.
title-anilist-none = AniList 上没有名为 { $name } 的作品。
title-mu-none = MangaUpdates 上没有名为 { $name } 的作品。
title-which = 是哪一部？
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
   *[other] { $count } 章
}
# After a title found: other names it has.
title-candidate-also = 又名 { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $year } 年的{ $kind }
title-this-one = 就是这部
title-another-name = 换个名称查找
title-another-name-mu = 在 MangaUpdates 上换个名称查找
title-look-for-name = 查找此名称
title-not-on-anilist = AniList 上没有
title-not-on-mu = MangaUpdates 上没有
title-open-on-anilist = 在 AniList 上打开
title-open-on-mu = 在 MangaUpdates 上打开
title-not-this = 不是这部作品？
title-marked-not-on-anilist = 已标记为 AniList 上没有。
title-marked-not-on-mu = 已标记为 MangaUpdates 上没有。
title-look-again = 重新查找
title-anilist-down = AniList 没有响应。Mangarove 的其他功能照常可用，请稍后重试。
title-mu-down = MangaUpdates 没有响应。Mangarove 的其他功能照常可用，请稍后重试。
title-try-again = 重试

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = 平均分 { $score }
title-readers = { $count } 位读者
title-reviews = 评论
title-review = { $score }/100，来自 { $user }
title-review-helpful = { $score }/100，来自 { $user }，{ $rated } 人中有 { $helpful } 人觉得有帮助
title-forum = 论坛
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
   *[other] { $replies } 条回复，最后回复：{ $when }
}
title-ago-today = 今天
title-ago-yesterday = 昨天
title-ago-days = { $count ->
   *[other] { $count } 天前
}
title-ago-months = { $count ->
   *[other] { $count } 个月前
}
title-no-discussion = 暂无评论或帖子。

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = 已发布的最新章节：{ $number }。
title-mu-newest-complete = 已发布的最新章节：{ $number }，已完结。
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }，目前在 { $newest }。
title-mu-behind-by = 你的图源落后 { $count } 章
title-mu-has-it = 你的图源已有此章。
title-mu-no-number = MangaUpdates 还没有章节号。
# $groups is the list of groups.
title-mu-translated-by = 翻译：{ $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name }（已停止）
title-mu-releases = 最新发布
title-mu-release = 第 { $chapter } 章
title-mu-release-by = 第 { $chapter } 章，{ $groups }

## A chapter with no web page

title-not-on-web = 不在网上
title-no-web-page = 本章没有网页
title-no-web-address = 其图源没有提供网页地址。
title-back-to-chapter = 返回章节

## The chapter list

title-chapter-count = { $count ->
   *[other] { $count } 章
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = 显示 { $count } 章
title-newest-first = 最新的在前
title-oldest-first = 最早的在前
title-groups = 翻译组
title-groups-hint = 选择翻译这部作品的翻译组并排序
title-next-5 = 接下来 5 章
title-next-5-hint = 下载接下来 5 个未读章节
title-all-unread = 全部未读
title-all-unread-hint = 下载所有未读章节
title-no-chapters = 图源没有返回任何章节。使用“刷新”重新查询。
# Followed by a button to the groups.
title-hidden-groups = { $count ->
   *[other] 未列出已隐藏翻译组的 { $count } 个章节。
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
   *[other] 未列出其他翻译组的 { $count } 个重复章节。
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
   *[other] 已省略 { $count } 条章节间的公告。
}
title-show-notes = 显示
title-keep-notes = 始终在这里列出
title-notes-kept = 这部作品的章节间公告会始终列出。
title-leave-notes-out = 按设置省略
title-all-read = 你已读完所有章节。
title-none-match = 没有符合这些筛选条件的章节。
# Where a chapter is missing.
title-look-elsewhere = 在其他图源中查找

## Order and filters of the chapter list

title-order = 排序
title-order-by = 排序方式
title-by-source = 按图源顺序
title-by-number = 按章节号
title-by-date = 按上传日期
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = 未读
title-filter-bookmarked = 已加书签
title-filter-downloaded = 已下载
title-filter-device = 本设备
title-select = 选择
title-select-hint = 选择多个章节一起修改
title-where-stopped = 我读到的位置
title-where-stopped-hint = 滚动到下一个要读的章节
# Short for chapter, in the field for a chapter number.
title-chapter-short = 章
title-go-to-number = 跳转到章节号
title-go-to = 跳转到章节

## A chapter in the list

title-stopped-at-page = 读到第 { $page } 页
title-bookmarked = 已加书签
title-on-device = 在本设备
title-on-server = 在服务器
# A button that marks the chapter read or unread.
title-read-chapter = 已读：{ $chapter }
title-read-or-unread = 已读或未读
title-more-for = { $chapter } 的更多操作

## Choosing several chapters

title-selected = 已选章节
title-all-shown = 全部显示的
title-all-shown-hint = 选择所有显示的章节
title-read = 已读
title-mark-read = 标为已读
title-unread = 未读
title-mark-unread = 标为未读
title-bookmark = 书签
title-unbookmark = 取消书签
title-remove-bookmarks = 移除书签
title-download = 下载
title-download-to-server = 下载到服务器
title-keep-here = 保存在此
title-keep-on-device = 保存在本设备
title-delete = 删除
title-delete-from-server = 从服务器删除

## The groups of a title

title-groups-about = 当一个章节有多个翻译组的版本时，会接着使用上次阅读的翻译组。如果该组没有此章，则选择本列表中的第一个翻译组。已隐藏的翻译组不会出现在列表、阅读和计数中。
# Chapters with no group named by the source.
title-no-group = 未署名翻译组
title-group-up = 上移 { $group }
title-group-down = 下移 { $group }
title-reset = 重置

## The menu of a chapter

title-chapter = 章节
title-remove-bookmark = 移除书签
title-keep-next-5 = 将本章及接下来 4 章保存在本设备
title-drop-from-device = 从本设备移除
title-read-before = 将之前的所有章节标为已读

## In scripts

js-title-show-notes = 显示
js-title-hide-notes = 隐藏
js-title-failed = 操作失败，请重试。
js-title-added = 已加入书库。
js-title-removed = 已移出书库。
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }：已标为已读
js-title-done-unread = { $name }：已标为未读
js-title-done-bookmark = { $name }：已加书签
js-title-done-unbookmark = { $name }：已移除书签
js-title-done-delete = { $name }：已从服务器删除
js-title-done-download = { $name }：已加入下载队列
js-title-marked-read = { $n ->
   *[other] 已将 { $n } 章标为已读
}
js-title-no-such-chapter = 这里没有这个章节。
# How many chapters are chosen.
js-title-chapter-count = { $n ->
   *[other] { $n } 章
}
js-title-delete-question = { $n ->
   *[other] 从服务器删除 { $n } 章？
}
js-title-delete = 删除
js-title-download-question = { $n ->
   *[other] 下载 { $n } 章到服务器？
}
js-title-download = 下载
js-title-edit-note = 编辑
js-title-add-note = 添加笔记
js-title-note-saved = 笔记已保存
js-title-note-removed = 笔记已移除
js-title-link-copied = 链接已复制
js-title-copy-link = 复制链接：
js-title-done = 完成
js-title-new-cover = 封面已更新
js-title-discussion-failed = 讨论未能加载。
js-title-mu-failed = 未能加载 MangaUpdates 的信息。
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = 标为已读
js-title-unlink-question = 取消这部作品与 { $name } 的关联？进度将不再发送到那里。
js-title-unlink = 取消关联
js-title-remove-there-question = 同时从你在 { $name } 上的列表中移除？
js-title-remove-there = 也从那里移除
js-title-keep-there = 保留在那里

## Favourites

title-favourite = 最爱
title-favourite-hint = 将这部作品设为最爱或取消。它仍留在原来的分类中。
