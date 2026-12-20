# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = 维护
# Link back to the Settings page.
maintenance-back = 设置
maintenance-intro = Suwayomi 和 Mangarove 的维护。大部分很少需要用到。
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = 部分
# The row of links to the parts of the page.
maintenance-nav-backups = 备份
maintenance-nav-clearing = 清除
maintenance-nav-version = 版本
maintenance-nav-covers = 封面
maintenance-nav-attention = 需要处理
maintenance-nav-errors = 错误

## Maintenance: backups

maintenance-backup-heading = Suwayomi 备份
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = 备份包含你的书库、分类、阅读记录和设置。{ $warning }它会直接下载到本设备，不会保存在其他任何地方。
maintenance-backup-intro-warning = 它还可能包含追踪网站的登录信息，所以请妥善保管，不要分享。
# Opens the list of what goes into a backup.
maintenance-backup-choose = 选择备份内容
maintenance-backup-manga = 书库中的作品
maintenance-backup-categories = 分类
maintenance-backup-chapters = 章节和阅读记录
maintenance-backup-history = 阅读历史
maintenance-backup-tracking = 追踪
maintenance-backup-tracking-hint = 可能包含追踪网站的登录信息。
maintenance-backup-client-data = Mangarove 等应用的数据
maintenance-backup-client-data-hint = 保存在 Suwayomi 中的笔记、已隐藏的翻译组和其他设置。
maintenance-backup-server-settings = Suwayomi 的设置
maintenance-backup-make = 创建备份
maintenance-backup-unreadable = 此文件不是 Suwayomi 能读取的备份。它可能已损坏、不完整，或来自其他应用。
maintenance-restore-heading = 检查或恢复备份
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = 选择一个备份文件。会先检查它；恢复之前不会做任何更改。最大 { $most } MB。
maintenance-restore-choose = 选择备份文件
maintenance-restore-start = 恢复此备份
maintenance-restore-dialog-title = 恢复此备份？
maintenance-restore-dialog-adds = 备份中的作品、分类和阅读记录会添加到 Suwayomi 现有的内容中。
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }，Mangarove 等应用的数据（笔记、已隐藏的翻译组等）也会被替换。
maintenance-restore-dialog-replace = 备份中的设置会替换 Suwayomi 现有的设置
maintenance-restore-dialog-undo = 此操作无法撤销。如果你可能想恢复到现在的状态，请先创建备份。
maintenance-restore-cancel = 取消
maintenance-restore-confirm = 恢复

## Maintenance: clearing

maintenance-clearing-heading = 清除
maintenance-clear-images-heading = 缓存的图片
maintenance-clear-images-hint = 当页面或封面显示异常或过时时有帮助，也可以释放服务器空间。
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = 清除
maintenance-clear-images-confirm = 清除缓存的图片？浏览时保存的页面和封面会被删除，需要时再从图源重新获取。已下载的章节和书库中的封面会保留。
maintenance-clear-images = 清除缓存的图片
maintenance-clear-browser-heading = 内置浏览器的 Cookie 和缓存
maintenance-clear-browser-hint = Suwayomi 会用自带的浏览器打开一些网站。当某个图源总是无法通过网站验证，或一再要求登录时，清除它会有帮助。
maintenance-clear-browser-confirm = 清除内置浏览器的 Cookie 和缓存？图源的登录状态和已通过的网站验证都会被清除。
maintenance-clear-browser = 清除 Cookie 和缓存

## Maintenance: the version of Suwayomi

maintenance-version-heading = Suwayomi 版本
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version }（{ $build }）
maintenance-version-look = 检查新版本
maintenance-version-install = 安装新版本需由服务器管理员操作。
maintenance-version-unknown = Suwayomi 没有响应，所以无法得知其版本。

## Maintenance: covers

maintenance-covers-heading = 封面
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
   *[other] 已保存 { $count } 张封面，共 { $size }。
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = 已下载的章节：{ $size }。{ $link }
maintenance-downloads-see = 查看下载
maintenance-covers-explain = Mangarove 会为每张封面永久保存一个小副本，所以图源上的新封面不会自动显示。要获取某部作品的新封面，请在其作品页的“其他”中使用“更新封面”。
# The button that confirms, in the question before it.
maintenance-covers-again-yes = 重新生成
maintenance-covers-again-confirm = 重新生成所有封面？浏览时会从 Suwayomi 重新生成，一段时间内会比较慢。
maintenance-covers-again = 重新生成所有封面

## Maintenance: titles that need attention

maintenance-attention-heading = 需要处理的作品
# $cause is an error, often in English.
maintenance-attention-unread = 无法读取上次检查的结果：{ $cause }
maintenance-attention-none = 没有需要处理的内容。
maintenance-attention-hint = 将作品迁移到其他图源，或刷新以重新向其图源查询。
maintenance-attention-move = 迁移
maintenance-attention-refresh = 刷新
# Under a title, why it needs attention.
maintenance-trouble-no-source = 其图源未安装
maintenance-trouble-no-chapters = 没有任何章节
maintenance-trouble-failed-check = 上次新章节检查失败

## Maintenance: the last errors

maintenance-errors-heading = 最近的错误
maintenance-errors-none = 自 Mangarove 启动以来没有错误。
maintenance-errors-count = { $count ->
   *[other] 自 Mangarove 启动以来有 { $count } 个错误
}
maintenance-errors-hint = 地址、密钥和令牌已被省略，因此可以在报告中分享。
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }，{ $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }，{ $place }，{ $times } 次
# When the time of an error is not known.
maintenance-some-time = 某个时间
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = 一部私密作品

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file } 由更新版本的 Mangarove 写入（格式 { $found }，此版本只认识 { $known }）。将使用此版本能理解的部分；原文件已保存为 { $copy }。
# $cause is an error in English.
maintenance-file-damaged = 无法读取 { $file }（{ $cause }），所以 Mangarove 在没有它的情况下启动。
maintenance-file-damaged-kept = 无法读取 { $file }（{ $cause }），所以 Mangarove 在没有它的情况下启动。该文件已保存为 { $copy }。

## Maintenance: texts for the page's script

js-maintenance-backup-making = 正在创建备份。书库较大时可能需要一分钟。
js-maintenance-backup-failed = 无法创建备份。Suwayomi 可能正忙或已宕机。请重试。
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = 备份已创建：{ $name }，{ $size }。请妥善保管。
js-maintenance-file-too-big = { $name } 大小为 { $size }，超过了备份的上限。
js-maintenance-checking = 正在检查 { $name }…
js-maintenance-not-sent = 无法发送文件。请重试。
js-maintenance-too-large = 此文件太大，不可能是备份。
js-maintenance-no-answer = Suwayomi 没有响应。请重试。
js-maintenance-readable = { $name } 是 Suwayomi 可以读取的备份。
# $list is a list of names.
js-maintenance-missing-sources = 它使用了未安装的图源：{ $list }。这些作品会恢复，但在安装图源之前不会获取新章节。
js-maintenance-missing-trackers = 它使用了未登录的追踪服务：{ $list }。
# Steps of restoring a backup.
js-maintenance-step-idle = 等待开始
js-maintenance-step-categories = 正在恢复分类
js-maintenance-step-manga = 正在恢复作品
js-maintenance-step-meta = 正在恢复应用数据
js-maintenance-step-settings = 正在恢复设置
js-maintenance-step-other = 正在恢复
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }：{ $done } / { $total }…
js-maintenance-restored = 备份已恢复。
js-maintenance-restore-failed = 恢复中途失败。已恢复的部分会保留。
js-maintenance-sending = 正在发送备份…
js-maintenance-restore-not-started = 无法开始恢复。请重试。
js-maintenance-cleared-images = 缓存的图片已清除。
js-maintenance-cleared-browser = 内置浏览器的 Cookie 和缓存已清除。
# While looking for a newer version of Suwayomi.
js-maintenance-looking = 检查中…
js-maintenance-version-failed = 无法检查新版本。Suwayomi 可能无法连接互联网。
js-maintenance-newest = 这是最新版本。
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = 有新版本：{ $tag }。
js-maintenance-what-is-new = 更新内容
js-maintenance-covers-again = 浏览时会重新生成封面。

## Downloads: the page

downloads-title = 下载
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = 自动化
downloads-stored-heading = 服务器上
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove 已停止自动下载。{ $why }可在{ $link }中修改上限。
downloads-own = { $count ->
   *[other] 其中 { $count } 章是 Mangarove 自动下载的。
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
   *[other] 其中 { $count } 章是 Mangarove 自动下载的，上限为 { $limit } 章。
}
# $free and $total are sizes such as 120 GB.
downloads-disk = 磁盘共 { $total }，剩余 { $free }。
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = 磁盘共 { $total }，剩余 { $free }，{ $warning }。
downloads-disk-nearly-full = 快满了
downloads-stored-none = 没有已下载的章节。
downloads-stored-summary = { $titles } 部作品的 { $count } 章，其中 { $read } 章已读。
# The button that confirms deleting, in the question before it.
downloads-delete-yes = 删除
downloads-delete-read-confirm = { $count ->
   *[other] 删除 { $count } 个你已读过的章节？加了书签的会保留。
}
downloads-delete-read-title = 删除已读章节
downloads-delete-read = 删除已读
downloads-delete-all-confirm = { $count ->
   *[other] 从服务器删除全部 { $count } 章？
}
downloads-delete-all-title = 删除所有下载
downloads-delete-all = 全部删除
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count } 章
   *[other] { $count } 章，已读 { $read } 章
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }，{ $size }
downloads-title-delete-read-confirm = 删除 { $title } 的已读章节？
downloads-title-delete-read-label = 删除 { $title } 的已读章节
# Short button beside each title, next to its icon.
downloads-title-delete-read = 已读
downloads-title-delete-all-confirm = 删除 { $title } 的所有已下载章节？
downloads-title-delete-all-label = 删除 { $title } 的所有下载
# Short button beside each title, next to its icon.
downloads-title-delete-all = 全部

## Downloads: new chapters

downloads-new-heading = 新章节
downloads-new-who = 谁会自动下载新章节
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] 有两个程序会自动下载章节。{ $suwayomi } 可以在检查发现新章节时下载它们，适用于这里所选的分类。这些是 Suwayomi 的设置，所以在那里同样生效。{ $mangarove } 可以在你阅读时保持接下来的章节已下载，在{ $link }中设置（目前关闭）。
   *[other] 有两个程序会自动下载章节。{ $suwayomi } 可以在检查发现新章节时下载它们，适用于这里所选的分类。这些是 Suwayomi 的设置，所以在那里同样生效。{ $mangarove } 会在你阅读时保持接下来的 { $ahead } 章已下载，在{ $link }中设置。
}
downloads-new-suwayomi = Suwayomi 下载新章节
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = 照常
downloads-include-always = 总是
downloads-include-never = 从不

## Downloads: the queue

downloads-queue-empty = 没有等待中的下载。
downloads-queue-waiting = { $count } 个等待中
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count } 个等待中，{ $failed }
downloads-queue-failed = { $count } 个失败
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }。已暂停。
downloads-queue-pause = 暂停
# Starts the paused queue again.
downloads-queue-resume = 继续
downloads-queue-retry-all = 全部重试
# The button that confirms, in the question before it.
downloads-queue-clear-yes = 清空
downloads-queue-clear-confirm = { $count ->
   *[other] 将全部 { $count } 章移出队列？
}
downloads-queue-clear = 清空
downloads-queue-hint = 打开作品即可将章节保存到服务器。
downloads-queue-first-title = 优先下载这些
downloads-queue-first = 优先
downloads-queue-cancel-title = 取消这部作品的所有下载
downloads-queue-cancel-label = 取消 { $title } 的所有下载
# After the name of a chapter that failed to download.
downloads-item-failed = · 失败
downloads-item-failed-after = { $tries ->
   *[other] · 尝试 { $tries } 次后失败
}
downloads-item-retry = 重试
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = 提前：{ $chapter }
downloads-item-later = 延后：{ $chapter }
downloads-item-cancel = 取消 { $chapter }

## Downloads: texts for the page's script

js-downloads-not-done = 操作失败，请重试。

## Duplicates: the list

duplicates-title = 重复
duplicates-intro = 可能在你的书库中出现了两次的作品，通常来自两个图源。这样阅读进度会被分开，而且两者都会被检查新章节。比较之后保留一个：阅读记录会一并带过来。
duplicates-none = 书库中似乎没有重复的作品。
# Why titles are thought to be the same.
duplicates-same-name = 名称相同
duplicates-by-anilist = 别名匹配（据 AniList）
duplicates-similar = 名称相似，不太确定
duplicates-no-source = 图源未安装
duplicates-unread = { $count } 章未读
duplicates-compare = 比较
# Marks a group as not being the same title.
duplicates-dismiss = 不是同一部

## Duplicates: comparing

duplicates-compare-title = 比较
duplicates-nothing-to-compare = 没有可比较的内容
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = 请在{ $link }中选择书库里的两到六部作品。
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = 在每部中打开第
duplicates-open-from-each = 章
# Labels of the facts about each title.
duplicates-fact-source = 图源
duplicates-fact-status = 状态
duplicates-fact-author = 作者
duplicates-fact-chapters = 章节
duplicates-fact-newest = 最新
duplicates-fact-missing = 缺失
duplicates-fact-read = 已读
duplicates-fact-bookmarked = 已加书签
duplicates-fact-downloaded = 已下载
# The source of a title is not installed.
duplicates-not-installed = 未安装
duplicates-author-unknown = 未知
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }，{ $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = 无
duplicates-more-gaps = 以及另外 { $count } 处缺口
duplicates-date-unknown = 日期未知
duplicates-today = 今天
duplicates-yesterday = 昨天
duplicates-days-ago = { $count ->
   *[other] { $count } 天前
}
duplicates-months-ago = { $count ->
   *[other] { $count } 个月前
}
duplicates-years-ago = { $count ->
   *[other] { $count } 年前
}
duplicates-open = 打开 { $chapter }
duplicates-no-chapter = 这里没有第 { $number } 章
duplicates-keep-this = 保留这一部

## Duplicates: keeping one

duplicates-keep-title = 保留一部
duplicates-keep-heading = 保留这一部？
duplicates-keep-counts = { $count ->
   *[other] { $count } 章，已读 { $read } 章
}
# A title merged into the one kept, and its source.
duplicates-from = 来自 { $title }（{ $source }）
duplicates-from-no-source = 来自 { $title }（图源未安装）
duplicates-plan-read = 要标为已读的章节：{ $count }。
duplicates-plan-started = 保留阅读页码的已开始章节：{ $count }。
duplicates-plan-bookmarked = 一并带过来的书签：{ $count }。
duplicates-plan-leaves = 它的分类会一并带过来，然后它会从书库中移除。
duplicates-plan-nothing-unread = 已读的内容不会变成未读。
duplicates-keep-no-chapters = 这部作品没有章节，所以无法将其他作品合并进来。请保留另一部。
duplicates-delete-downloads = { $count ->
   *[other] 同时删除从其他作品下载的 { $count } 章。否则它们会保留在服务器上。
}

## Duplicates: texts for the page's script

js-duplicates-none = 书库中似乎没有重复的作品。
