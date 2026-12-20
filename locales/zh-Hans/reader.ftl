# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = 返回
reader-chapters = 章节
reader-auto = 自动滚动
# Tooltip; (s) is the key for it.
reader-auto-key = 自动滚动 (s)
reader-bookmark = 为本章加书签
# Tooltip of the bookmark button.
reader-bookmark-short = 章节书签
reader-keep = 保存在本设备
reader-full = 全屏
# Tooltip; (f) is the key for it.
reader-full-key = 全屏 (f)
reader-settings = 设置
reader-previous = 上一章
reader-next = 下一章
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = 章节和页面
# Tooltip of the page count; (c) is the key for it.
reader-count-key = 章节 (c)

## At the end of the last chapter

reader-end-finished = 你已读完这部作品。
reader-end-latest = 这是最新一章。

## Pages and chapters that did not load

reader-failed-page = 未能加载的页面
reader-try-again = 重试
reader-try-all-again = 全部重试
reader-stuck = 下一章未能加载。

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = 自动滚动中
reader-auto-stop = 停止滚动
# Tooltips; the key is in brackets.
reader-auto-stop-key = 停止 (s)
reader-slower = 减速
reader-slower-key = 减速 (-)
reader-faster = 加速
reader-faster-key = 加速 (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = 阅读说明
reader-hint-bars = 点按页面可显示或隐藏工具栏。
reader-hint-count = 点按页码可查看章节。
reader-hint-gear = 齿轮里有设置，以及将章节保存在本设备的选项。
reader-hints-done = 知道了

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = 跳转到某页、保存或分享 (g)
reader-page = 页面
reader-close = 关闭
reader-go-to-page = 跳转到页面
reader-go = 跳转
reader-save-page = 保存此页
reader-share-page = 分享此页
reader-page-error = 无法获取此页。请重试。

## Keyboard shortcuts, the list opened with ?

reader-keys = 键盘快捷键
reader-key-next = 下一章
reader-key-previous = 上一章
reader-key-turn = 翻页模式下：翻页
reader-key-down = 向下滚动
reader-key-zoom = 放大、缩小、还原
reader-key-auto = 自动滚动或停止
reader-key-speed = 自动滚动时：加速、减速
reader-key-chapters = 章节
reader-key-page = 跳转到某页
reader-key-full = 全屏
reader-key-bookmark = 为本章加书签
reader-key-back = 返回作品页
reader-key-list = 本列表
reader-zoom-note = 也可以用双指、双击或 Ctrl 加鼠标滚轮来缩放。

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = 未署名翻译组
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = 其他翻译组
# Description of a page picture for screen readers.
reader-page-alt = 第 { $page } 页，共 { $total } 页
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = 此图源缺少第 { $first } 章。
reader-gap-many = 此图源缺少第 { $first } 到 { $last } 章。
reader-other-sources = 在其他图源中查找

## A chapter that did not open

reader-source-said = 图源返回：{ $cause }
reader-update-offer = 此图源有可用更新，通常能解决这个问题。
reader-update = 更新
reader-refresh = 刷新章节列表
reader-open-title = 打开作品
reader-move = 迁移到其他图源
# Back to the title's page.
reader-title = 作品
reader-library = 前往书库
reader-skip = 跳到下一章
reader-refresh-on-title = 在作品页刷新章节列表

## Texts the reader's script fills in

js-reader-page-retrying = 第 { $n } 页未能加载。正在重试…
js-reader-page-failed = 第 { $n } 页未能加载
js-reader-page-loading = 正在加载第 { $n } 页…
js-reader-not-on-device = 下一章不在本设备上。
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }：第 { $page } 页，共 { $total } 页，章节
js-reader-count-pair = { $shown }：第 { $first } 和 { $second } 页，共 { $total } 页，章节
js-reader-bookmarked = 已加书签
js-reader-bookmark-removed = 已移除书签
js-reader-failed = 操作失败，请重试。
# Scrolling speed, in screens a minute.
js-reader-speed = { $n } 屏/分钟
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }，第 { $page } 页，共 { $total } 页
js-reader-go-to-page = 跳转到页面（1 到 { $total }）
