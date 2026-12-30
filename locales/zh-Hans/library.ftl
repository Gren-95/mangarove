# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = 书库
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
   *[other] 搜索 { $count } 部作品
}
library-search-label = 搜索作品
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = 全部
library-categories = 分类
library-edit-categories = 编辑分类
library-select = 选择
library-select-hint = 选择多部作品一起修改
library-favourites = 最爱
library-other-titles = 其他作品
library-favourite = 设为最爱
library-favourite-hint = 将所有选中的作品设为最爱
library-unfavourite = 取消最爱
library-unfavourite-hint = 去掉所有选中作品的最爱标记
library-unread = 未读
library-not-started = 未开始
library-downloaded = 已下载
# Name of the filter menu of publishing status.
library-status = 状态
# Name of the filter menu of sources.
library-source = 图源
library-tags = 标签
library-sort-by = 排序方式
library-sort-recent = 最近阅读
library-sort-unread = 未读最多
library-sort-added = 添加时间
library-sort-title = 标题

## The covers

library-duplicates = { $count ->
   *[other] 有 { $count } 部作品可能在书库中重复
}
# Under a cover: chapters downloaded to the server.
library-download-count = 已下载 { $count } 章
library-tags-hint = 点一次显示有此标签的作品，再点一次显示没有此标签的作品。

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = 已选作品
library-select-all = 选择所有显示的作品
library-all-shown = 全部显示的
library-mark-read-hint = 将所有章节标为已读
library-mark-read = 已读
library-mark-unread-hint = 将所有章节标为未读
library-mark-unread = 未读
library-download-hint = 下载未读章节
library-download = 下载
library-delete-downloads-hint = 删除已下载的章节
library-delete-downloads = 删除下载
library-refresh-hint = 向图源查询新章节
library-refresh = 刷新
library-move-hint = 迁移到其他图源
library-move = 迁移
library-compare-hint = 并排比较两到六部作品
library-compare = 比较
library-remove-hint = 从书库中移除
library-remove = 移除
library-done = 完成
library-categories-hint = 应用于每部所选作品。半勾选的框表示只有部分作品在该分类中。
library-download-text = 每部所选作品接下来的未读章节。
library-next-5 = 接下来 5 章
library-next-10 = 接下来 10 章
library-all-unread = 全部未读

## An empty library, and searches that find nothing

library-empty = 你的书库是空的
library-empty-text = 在图源中找到作品并添加，或恢复你以前的书库。
library-find = 在浏览中查找作品
library-restore = 以前有过书库？请在 Suwayomi 自己的页面中，到设置 > 备份里恢复 Suwayomi 备份。
library-none-filtered = 没有符合这些筛选条件的作品。
library-none = 没有匹配的作品。试试少用几个词，或换个分类。

## Publishing status of a title, from its source

status-ongoing = 连载中
status-completed = 已完结
status-hiatus = 休刊中
status-cancelled = 已取消
status-licensed = 已获授权
status-unknown = 状态未知

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = 未读
library-chapters-bookmarked = 已加书签
library-chapters-downloaded = 已下载
library-chapters-device = 本设备
library-chapters-by-source = 图源顺序
library-chapters-by-number = 章节号
library-chapters-by-date = 上传日期

## Texts the library's script fills in

js-library-selected = 已选 { $n } 部
js-library-undo = 撤销
js-library-undo-failed = 撤销失败。
js-library-failed = 操作失败，请重试。
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
   *[other] { $count } 部作品无法修改：{ $reason }
}
js-library-not-refreshed = { $count ->
   *[other] { $count } 部作品无法刷新：{ $reason }
}
js-library-not-removed = { $count ->
   *[other] { $count } 部作品无法移除：{ $reason }
}
js-library-not-queued = { $count ->
   *[other] { $count } 部作品无法加入队列：{ $reason }
}
js-library-mark-read-question = { $count ->
   *[other] 将 { $count } 部作品的所有章节标为已读？
}
js-library-mark-read = 标为已读
js-library-mark-unread-question = { $count ->
   *[other] 将 { $count } 部作品的所有章节标为未读？
}
js-library-mark-unread = 标为未读
js-library-delete-question = { $count ->
   *[other] 从服务器上删除 { $count } 部作品已下载的章节？
}
js-library-delete = 删除
js-library-compare-count = 请选择两到六部作品进行比较。
js-library-refreshing = { $count ->
   *[other] 正在后台刷新 { $count } 部作品。进度显示在菜单中。
}
js-library-removed = { $count ->
   *[other] 已从书库中移除 { $count } 部作品。
}
# $name is the category.
js-library-added-to = { $count ->
   *[other] 已将 { $count } 部作品添加到“{ $name }”。
}
js-library-removed-from = { $count ->
   *[other] 已从“{ $name }”中移除 { $count } 部作品。
}
js-library-downloading = { $count ->
   *[other] 正在为 { $count } 部作品下载。请查看下载页。
}
library-continue-reading = 继续阅读
library-resume-unread = { $count } 话未读

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = 已读完
finished-title = 已读完的作品
finished-count = { $count ->
   *[other] { $count } 部已读完的作品可以移到 { $shelf }
}
finished-explain = 这些作品你都已读完，且已完结。它们会离开现在的分类。
finished-why = 你已全部读完，且作品已完结。
# A hint on the button that moves one title.
finished-leaves = 它会离开现在的分类
finished-move = 移到 { $shelf }
finished-moved = 已移到 { $shelf }。
finished-stay = 留在这里
finished-stay-all = 全部留在原处
