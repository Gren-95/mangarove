# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = 正在登录
tracking-signing-in = 正在登录…
tracking-trackers = 追踪
tracking-settings-intro = 阅读时自动更新你在这些网站上的阅读列表。在作品页的“其他”中将作品与它们关联。
tracking-no-tracker-list = Suwayomi 没有提供它支持的追踪服务。请稍后重试。
tracking-none = 此 Suwayomi 没有追踪服务。
tracking-expired = 登录已过期。请重新登录。
tracking-signed-in = 已登录
tracking-not-signed-in = 未登录
tracking-sign-out = 退出登录
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = 在 { $tracker } 登录
# The name to sign in with, as a hint in the field.
tracking-name = 用户名
tracking-name-on = { $tracker } 用户名
tracking-password = 密码
tracking-password-on = { $tracker } 密码
tracking-sign-in = 登录
tracking-kept-by-suwayomi = 用户名、密码和登录状态由 Suwayomi 保存，Mangarove 不保存。
tracking-sign-in-refused = 追踪服务不接受此登录
tracking-password-refused = 追踪服务不接受此用户名或密码

## A title's links, on its page under Other

tracking-heading = 追踪
tracking-not-reached = 未能连接追踪服务。请稍后重试。
tracking-no-records = Suwayomi 没有提供追踪记录。请稍后重试。
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = 让 AniList 等网站上的阅读列表保持同步：请在{ $link }中登录。
tracking-sign-in-first-link = 设置的“追踪”
tracking-find-on = 在 { $tracker } 上查找
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }，第 { $chapter } 章
tracking-summary-of = { $status }，第 { $chapter } 章，共 { $total } 章
tracking-summary-score = { $status }，第 { $chapter } 章，评分 { $score }
tracking-summary-of-score = { $status }，第 { $chapter } 章，共 { $total } 章，评分 { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = { $tracker } 的登录已过期，进度暂缓同步。{ $link }。
tracking-sign-in-again = 重新登录
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = 未登录 { $tracker }，进度暂缓同步。{ $link }。
tracking-behind = 这里已读到第 { $chapter } 章，但 { $tracker } 还没有同步。
tracking-send-now = 立即发送
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker } 的进度更靠前，在第 { $chapter } 章。
tracking-take-over = 在这里标为已读
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [1] 将在这里把第 { $first } 章标为已读。
   *[other] 将在这里把 { $count } 章标为已读，即第 { $first } 到 { $last } 章。
}
tracking-change = 修改
tracking-status = 状态
tracking-last-chapter = 最后阅读的章节
tracking-score = 评分
# No score given.
tracking-score-none = 无
# Dates of reading.
tracking-started = 开始日期
tracking-finished = 完成日期
tracking-private-on = 在 { $tracker } 上设为私密
tracking-save = 保存
tracking-read-again = 从 { $tracker } 重新读取
tracking-unlink = 取消关联

## Finding a title on a tracker

tracking-find = 查找
tracking-keep-private = 在 { $tracker } 上设为私密
tracking-no-answer = { $tracker } 没有响应。请稍后重试。
tracking-nothing-found = 没有找到。试试其他名称。
tracking-pick = 请选出与这部作品相同的那一项。选择之前不会关联任何内容。
tracking-best-match = 最佳匹配
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
   *[other] { $count } 章
}
tracking-see-on = 在 { $tracker } 上查看
tracking-link = 关联

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = 续作
anilist-relation-prequel = 前作
anilist-relation-parent = 正篇
anilist-relation-side-story = 外传
anilist-relation-spin-off = 衍生作品
anilist-relation-alternative = 其他版本
anilist-relation-character = 相同角色
anilist-relation-summary = 总集篇
anilist-relation-compilation = 合集
anilist-relation-contains = 包含于
anilist-relation-source = 原作
anilist-relation-adaptation = 改编作品
anilist-relation-other = 相关
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = 已完结
anilist-status-releasing = 连载中
anilist-status-not-yet-released = 尚未发布
anilist-status-cancelled = 已取消
anilist-status-hiatus = 休刊中
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = 已完结
anilist-status-releasing-alone = 连载中
anilist-status-not-yet-released-alone = 尚未发布
anilist-status-cancelled-alone = 已取消
anilist-status-hiatus-alone = 休刊中
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = 小说
anilist-kind-one-shot = 短篇
anilist-kind-manhwa = 韩漫
anilist-kind-manhua = 国漫
anilist-kind-manga = 日漫
