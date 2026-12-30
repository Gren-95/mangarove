# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = 更新
lists-updates-none-unread = 这里没有未读章节。
lists-updates-none = 还没有新章节。点“立即检查”查找新章节。
lists-show-older = 显示更早的
lists-unread-only = 仅未读
# After the name of a chapter already read, for screen readers.
lists-chapter-read = （已读）
# After the chapters shown of a title: how many more there are.
lists-more = 还有 { $count } 章
lists-titles = { $count ->
   *[other] { $count } 部作品
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first }至{ $last }
lists-all-chapters = { $count ->
   *[other] 全部 { $count } 章
}
lists-read = 阅读
lists-read-again = 重读
# Headings of the days in Updates and History.
lists-today = 今天
lists-yesterday = 昨天

## Checking for new chapters, at the top of Updates

lists-checking = 正在检查 { $finished } / { $total }
lists-stuck = 已 { $time } 没有进展：正在等待 { $title }（{ $source }）。
lists-stuck-unknown = 已 { $time } 没有进展。
lists-stuck-hint = 从不响应的图源会拖住它的其他作品，而 Suwayomi 不会放弃。请停止检查；如果再次发生，请重启 Suwayomi。
# $date is like "1 Dec, 14:05".
lists-last-checked = 上次检查：{ $date }
lists-not-checked = 尚未检查
lists-check-now = 立即检查
lists-check-stop = 停止
lists-failed = { $count ->
   *[other] { $count } 部作品无法检查
}
lists-failed-move-all = 全部迁移
lists-failed-move = 迁移

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = 检查哪些内容，多久一次
# Next to the heading above, after a dot.
lists-checked-never = 从不自动检查
lists-checked-every = 每 { $hours } 小时
# $date is like "1 Dec, 14:05".
lists-checked-every-next = 每 { $hours } 小时，下次约在 { $date }
lists-checked-in-suwayomi = 这些是 Suwayomi 的设置，所以在那里同样生效。
lists-check-by-itself = 自动检查
# Choices for how often Suwayomi checks.
lists-check-never = 从不
lists-check-daily = 每天
lists-check-weekly = 每周
lists-check-every = 每 { $hours } 小时
lists-leave-out = 排除以下作品
lists-leave-out-completed = 已完结
lists-leave-out-not-started = 未开始
lists-leave-out-unread = 仍有未读章节
lists-categories = 分类
# A button next to each category.
lists-check-category = 检查
lists-check-only = 立即只检查“{ $category }”
lists-skipped = 上次检查中被排除
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = 属于从不检查的“{ $category }”
lists-skipped-completed = 已完结
lists-skipped-not-started = 未开始
lists-skipped-unread = 有未读章节
lists-skipped-separator = 、
lists-skipped-not-in-library = 不在书库中
lists-skipped-by-suwayomi = 被 Suwayomi 排除

## History and Bookmarks

lists-history = 历史
lists-history-none = 你读过的章节会显示在这里。
lists-continue = 继续阅读 { $title }
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }，第 { $page } 页
lists-bookmarks = 书签
lists-bookmarks-none = 在章节菜单或阅读器中为章节加书签，就能在这里找到它。

## Scripts on these pages

js-lists-failed = 操作失败，请重试。

## Statistics

stats-title = 统计
# Under the big numbers at the top; $count is that number.
stats-this-week = 本周章节
stats-this-month = 本月
stats-last-week = 上周 { $count }
stats-last-month = 上个月 { $count }
stats-total = 累计已读
stats-finished = { $count ->
   *[other] 部作品已读完
}
stats-streak = 你已连续 { $count } 天有阅读。
stats-chart-days = 最近 { $days } 天每天读的章节
stats-chart-weeks = 最近 { $weeks } 周每周读的章节
stats-chart-months = 最近 { $months } 个月每月读的章节
stats-group-by = 分组方式
stats-by-day = 天
stats-by-week = 周
stats-by-month = 月
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }：{ $count ->
   *[other] { $count } 章
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = { $date } 那一周：{ $count ->
   *[other] { $count } 章
}
# $from and $to are like "14:00".
stats-bar-hour = { $from } 到 { $to }：{ $count ->
   *[other] { $count } 章
}
stats-today = 今天
stats-nothing-in-time = 这段时间还没有阅读记录。
stats-as-table = 以表格显示
# Column headings of the tables under the charts.
stats-column-chapters = 章节
stats-column-hour = 时段
stats-by-hour = 按时段
stats-by-weekday = 按星期
stats-top-titles = 最常读的作品
stats-top-sources = 最常读的图源
stats-top-tags = 最常读的标签
stats-nothing-yet = 还没有阅读记录。
stats-only-last-reading = Suwayomi 只保存每个章节最后一次被阅读的时间。重读的章节计在较晚的那一天，之前的阅读不计入。
stats-marked-together = 一次性标记为已读的章节计入总数和列表，但不计入图表，因为不知道是什么时候读的。

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = 日历
calendar-which-titles = 哪些作品
calendar-whole-library = 整个书库
calendar-estimated = 图源不公布日期，所以即将发布的章节是根据之前的章节估算的。
# $time is like "14:05".
calendar-worked-out = 估算于 { $time }。
calendar-legend = 如何看封面
calendar-legend-sure = 按固定日期更新
calendar-legend-rough = 大约在那时
calendar-legend-out = 已发布
calendar-this-week = 本周
calendar-earlier-this-week = 本周早些时候
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = 周
calendar-previous-week = 上一周
calendar-next-week = 下一周
calendar-week-range = { $from }至{ $to }
calendar-week-empty = 本周没有已出或预计更新的章节。
# Over today's column, in place of the weekday.
calendar-today-heading = 今天
calendar-nothing-due = 无预计更新
calendar-nothing = 还没有作品发布得足够规律，无法估算。作品需要先发布几次。
calendar-late = 本应更早发布
calendar-days-late = { $count ->
   *[other] 晚了 { $count } 天
}
# What is expected of a title.
calendar-chapter = 第 { $number } 章
calendar-next-chapter = 下一章
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
   *[other] { $count } 章
}
# A chapter that came out, for screen readers.
calendar-out = 已发布

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = 大约在那时
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = 每{ $weekday }
calendar-every-weeks = 每 { $count } 周
calendar-every-days = 每 { $count } 天
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }，每 { $count } 天
calendar-around-day = { $day }前后
calendar-today = 今天
calendar-tomorrow = 明天
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = 下一章：{ $when }
calendar-next-late = 下一章：本应更早发布，{ $day }

## On this device

offline-title = 本设备
# After the reason there is no connection, such as "This device has no network."
offline-still-works = 你可以阅读保存在这里的内容；阅读进度稍后会同步。
offline-try-again = 重试
offline-lost-title = 未连接
offline-lost-waiting = 服务器恢复响应后页面会自动打开。之前打开过的页面仍可从菜单查看，显示的是上次的样子。
offline-empty = 这里还没有内容。打开章节菜单并选择“保存在本设备”。
offline-remove-read = 移除已读章节
offline-remove = 从本设备移除
offline-space = 本设备空间
offline-limit = 最多保留
offline-no-limit = 无上限
offline-when-full = 达到上限时
offline-full-stop = 停止并提示
offline-full-oldest = 删除最早的已读章节
offline-drop-read = 章节读完后从本设备移除

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove 已搬家
offline-moved-heading = Mangarove 有了新地址
offline-moved-text = 正在带你前往。保存在本设备上的章节仍在旧地址下，请在新地址重新保存。
offline-moved-go = 立即前往

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = 本设备没有足够空间保存它。请移除一些已保存的章节。
js-lists-device-full = 本设备已没有剩余空间。
# While a chapter is saved: $done of $total pages.
js-lists-saving = 正在保存 { $name }：{ $done } / { $total }
js-lists-cannot-keep = 此浏览器无法保存章节。
js-lists-limit-reached = 已达到本设备的上限。可在“本设备”中修改。
js-lists-limit-reached-some = 已达到本设备的上限：{ $count } 章中已保存 { $kept } 章。可在“本设备”中修改。
js-lists-saved = { $n ->
    [1] 已保存在本设备
   *[other] 已在本设备保存 { $n } 章
}
js-lists-saving-stopped = 保存已停止。{ $count } 章中已保存 { $kept } 章。
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
   *[other] { $count } 章，{ $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = 已保存 { $kept }。
js-lists-space-limit = 已保存 { $kept }，上限 { $limit }。
js-lists-space-left = 已保存 { $kept }，此网站还可用 { $left }。
js-lists-space-limit-left = 已保存 { $kept }，上限 { $limit }，此网站还可用 { $left }。
# Why the page asked for could not be loaded.
js-lists-offline-network = 本设备没有网络。
js-lists-offline-unreachable = 无法连接服务器。如果不在家，VPN 可能未开启。
js-lists-offline-down = 服务器有响应，但 Mangarove 没有运行。
js-lists-offline-slow = 服务器响应太慢。
js-lists-copy = 这是页面在 { $when } 时的样子。
js-lists-try-again = 重试
js-lists-lost-kept = 阅读保存在此设备上的章节（{ $count }）

## The connection check (Settings, This device)

js-lists-connection-network = 没有网络。保存在本设备上的章节仍可打开。
js-lists-connection-unreachable = 无法连接服务器。保存在本设备上的章节仍可打开。
js-lists-connection-suwayomi = Suwayomi 没有响应。已打开的页面仍可使用。
js-lists-connection-signin = 你的登录已失效。
js-lists-sign-in = 登录
js-lists-connection-ok = Mangarove 和 Suwayomi 均有响应。
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = 连接状态，检查于 { $time }：{ $state }

## Categories, a section of Settings

categories-title = 分类
categories-kept-in-suwayomi = 保存在 Suwayomi 中，对所有设备生效。
categories-new = 新分类
categories-add = 添加
categories-none = 添加分类来整理你的书库。
categories-choose-icon = 选择图标
categories-is-private = 私密：其作品在显示之前保持隐藏
categories-make-private = 设为私密
categories-order = { $category }的顺序
categories-order-hint = 拖动，或使用上下方向键
categories-more = { $category }的更多操作
categories-not-private = 取消私密
categories-use-finished = 用于已读完的作品
categories-not-finished = 不再用于已读完的作品
categories-is-finished = 用于已读完的作品
categories-rename = 重命名
categories-delete = 删除
# The dialog for choosing the icon of a category.
categories-icon = 图标
categories-icon-where = 显示在菜单中的分类旁边。
categories-no-icon = 无图标
js-lists-category-new-name = { $name } 的新名称
js-lists-category-rename = 重命名
js-lists-category-delete-sure = 删除“{ $name }”？其中的作品仍保留在书库中。
js-lists-category-delete = 删除
js-lists-category-icon-for = { $name } 的图标

## Private categories, a section of Settings

privacy-title = 私密分类
privacy-about = 私密分类中的作品不会出现在书库、更新、历史、书签、下载、订阅源和消息中，直到你在菜单中选择“显示私密”。在“分类”中点分类旁边的锁图标即可将其设为私密。
privacy-no-protection = 这只是在共用屏幕时把内容藏起来，并不是保护：一旦显示，作品会照常发送，而且 Suwayomi 本身会显示所有内容。
privacy-change-pin = 修改 PIN
privacy-ask-pin = 显示前要求输入 PIN
privacy-new-pin = 新 PIN
privacy-pin = PIN
privacy-save = 保存
privacy-no-pin = 无 PIN
privacy-show-first = 请先显示私密分类，然后再修改此项。
js-lists-category-moved = { $name }现在是第 { $place } 个
