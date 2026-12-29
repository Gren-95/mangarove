# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $month }{ $day }日
# 1 Dec
date-day-mon = { $mon }{ $day }日
# 1 Dec, 14:05
date-day-mon-time = { $mon }{ $day }日 { $time }
# Tue 1 Dec
date-wd-day-mon = { $mon }{ $day }日 { $wd }
# 1 December 2026
date-day-month-year = { $year }年{ $month }{ $day }日
# 1 Dec 2026
date-day-mon-year = { $year }年{ $mon }{ $day }日
# December 2026
date-month-year = { $year }年{ $month }
# Tuesday, 1 December
date-weekday-day-month = { $month }{ $day }日 { $weekday }

month-1 = 1月
month-2 = 2月
month-3 = 3月
month-4 = 4月
month-5 = 5月
month-6 = 6月
month-7 = 7月
month-8 = 8月
month-9 = 9月
month-10 = 10月
month-11 = 11月
month-12 = 12月
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = 1月
month-alone-2 = 2月
month-alone-3 = 3月
month-alone-4 = 4月
month-alone-5 = 5月
month-alone-6 = 6月
month-alone-7 = 7月
month-alone-8 = 8月
month-alone-9 = 9月
month-alone-10 = 10月
month-alone-11 = 11月
month-alone-12 = 12月
month-short-1 = 1月
month-short-2 = 2月
month-short-3 = 3月
month-short-4 = 4月
month-short-5 = 5月
month-short-6 = 6月
month-short-7 = 7月
month-short-8 = 8月
month-short-9 = 9月
month-short-10 = 10月
month-short-11 = 11月
month-short-12 = 12月

# Monday is 1.
weekday-1 = 星期一
weekday-2 = 星期二
weekday-3 = 星期三
weekday-4 = 星期四
weekday-5 = 星期五
weekday-6 = 星期六
weekday-7 = 星期日
weekday-short-1 = 周一
weekday-short-2 = 周二
weekday-short-3 = 周三
weekday-short-4 = 周四
weekday-short-5 = 周五
weekday-short-6 = 周六
weekday-short-7 = 周日

## Words shared by many pages

common-library = 书库
common-settings = 设置
common-to-top = 回到顶部
common-about = 关于
common-signed-in = 已以 { $user } 身份登录。
common-sign-out = 退出登录
common-cancel = 取消
common-ok = 确定
common-show = 显示
common-close = 关闭
common-try-again = 重试
common-go-to-library = 前往书库
common-titles = { $count ->
   *[other] { $count } 部作品
}
common-minutes = { $count ->
   *[other] { $count } 分钟
}
common-hours = { $count } 小时
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = { $count } 章未读

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = 跳到正文
# Names the menu for screen readers.
common-nav-main = 主菜单
common-show-categories = 显示分类
common-show-categories-title = 显示或隐藏分类
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = { $waiting } 个等待中，{ $failed } 个失败
common-downloads-failed = { $count } 个失败
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = 更多

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = 浏览
place-updates = 更新
place-history = 历史
place-bookmarks = 书签
place-downloads = 下载
place-device = 本设备
place-device-short = 本设备
place-calendar = 日历
place-stats = 统计
place-favourites = 最爱

## Private categories and blurred covers, switched in the menu

common-hide-private = 隐藏私密
common-hide-private-title = 重新隐藏私密分类
common-show-private = 显示私密
common-show-private-title = 显示私密分类
common-blur-switch = 模糊封面
common-blur-switch-title = 模糊所有封面，或重新显示
# The dialog that shows private categories: for how long.
common-show-private-for = 时长
common-show-private-visit = 本次访问
# A title from a private category, opened while those are out of sight.
common-out-of-sight = 已隐藏
common-out-of-sight-text = 这部作品在私密分类中。显示私密分类后即可打开。

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = 任何能访问此地址的人都能使用 Mangarove。
common-open-warning = { $first }请设置 AUTH_USER 和 AUTH_PASSWORD_HASH 来启用它自带的登录，或在它前面放一个要求登录的代理。具体做法见 Mangarove 仓库中的 docs/reverse-proxy.md。
common-open-warning-ok = 我知道了

## Filter menus. $menu is the name of the menu.

common-filters = 筛选
common-filters-clear = 清除筛选
common-filter-any = 全部
common-filter-only = 仅此
common-filter-hide = 隐藏
common-filter-show = 显示
common-filter-hidden = { $name }：已隐藏
common-filter-remove = 移除筛选：{ $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = 默认
common-filter-descending = { $name }，降序
common-filter-ascending = { $name }，升序

## Keys, as About and the reader list them

common-key-right = 右方向键
common-key-left = 左方向键
common-key-down = 下方向键
common-key-up = 上方向键
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } 或 { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - 和 +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = 搜索书库
common-shortcut-next = 下一章
common-shortcut-previous = 上一章
common-shortcut-scroll = 自动滚动或停止
common-shortcut-speed = 滚动时减速和加速
common-shortcut-leave = 退出阅读器
common-letters-off = 单个字母或符号的快捷键已在设置中关闭。方向键、空格、Page Up、Page Down 和 Esc 仍然可用。

## About, in Settings

common-about-text = 一款快速的网页阅读器，用于你的 Suwayomi 书库。
common-about-keyboard = 键盘
common-about-website = 网站
# What changed in this version.
common-about-new = 更新内容
common-about-source = 源代码
common-about-report = 报告问题
common-about-donate = 支持 Mangarove
common-about-license = 基于 GPL-3.0 许可证的自由软件。
# In place of Suwayomi's version.
common-about-not-answering = 无响应
common-about-untested = Mangarove 已在 Suwayomi 版本 { $oldest } 到 { $newest } 上测试过，但未在 { $version } 上测试。大部分功能应该可以正常使用；如有问题，请报告。
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi 无法识别：{ $fields }。它的 API 已变更，请报告此问题。

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = 尚未检查
common-dot-answering = 有响应
common-dot-slow = 响应缓慢
common-dot-unsure = 有一次未响应
common-dot-failing = 无响应
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }，用时 { $seconds } 秒
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }：{ $error }
common-dot-checked = { $state }。检查于 { $date }

## Pages that did not load

common-failure-title = 此页面未能加载
common-failure-unreachable = Mangarove 无法连接 Suwayomi
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove 的所有内容都通过 Suwayomi 读取，但向 { $address } 发出的请求没有得到响应。通常原因是：
common-failure-down-starting = Suwayomi 没有运行，或仍在启动：这可能需要一分钟。
common-failure-down-address = SUWAYOMI_URL 指向了别处。在容器内，localhost 指的是容器本身：请使用 Suwayomi 容器的名称或地址。
common-failure-down-login = Suwayomi 需要登录：请设置 SUWAYOMI_AUTH、SUWAYOMI_USER 和 SUWAYOMI_PASSWORD。

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi 没有响应
common-why-down-advice = Mangarove 的所有内容都通过 Suwayomi 读取，它可能正在重启。请稍后重试。
common-why-login = Suwayomi 拒绝了登录
common-why-login-advice = Suwayomi 需要登录，但不接受 Mangarove 使用的账号。请检查服务器上的 SUWAYOMI_AUTH、SUWAYOMI_USER 和 SUWAYOMI_PASSWORD，然后重启 Mangarove。
common-why-unknown = 此章节已不存在
common-why-unknown-advice = 自从生成此链接后，这部作品的章节列表已经变化。打开作品重新找到该章节。
common-why-gone = 此章节已从图源消失
common-why-gone-advice = 图源删除了它或给它重新编号。刷新章节列表通常能以新编号重新找到它。
common-why-source = 图源出了问题
common-why-source-advice = 请稍后再试，或把作品转移到其他图源。
common-said-uninstalled = 它的扩展已不再安装。请重新安装，或把作品转移到其他图源。
common-said-slow = 网站响应时间过长。
common-said-busy = 网站要求稍等：短时间内访问过多。
common-said-blocked = 网站拒绝了访问，通常是为了检查是否为机器人。
common-said-login = 网站要求登录。可在图源设置中登录。
common-said-gone = 网站上已没有此内容。
common-said-broken = 网站本身目前出现故障。
common-said-unreachable = 找不到或无法连接该网站。它可能已停用或更换了地址。
common-said-empty = 此图源没有这部作品的章节。
common-said-changed = 网站已改版，扩展无法读取。更新扩展通常可以解决。
common-said-unclear = 图源出了点问题。
common-said-details = 技术详情

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = 新章节

## Texts for scripts

js-common-ok = 确定
js-common-cancel = 取消
js-common-failed = 操作失败，请重试。
js-common-pin-wrong = PIN 不正确。
js-common-pin-too-many = 错误次数过多，请等几分钟。
# Under a search field: the searches made before on this device.
js-common-recent = 最近搜索
js-common-recent-clear = 清除
js-common-recent-remove = 从最近搜索中移除 { $search }

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = 你的漫画书库

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = 登录
common-login-user = 用户名
common-login-password = 密码
common-login-button = 登录
common-login-wrong = 用户名和密码不匹配。
common-login-resting = { $minutes ->
   *[other] 尝试次数过多。请在 { $minutes } 分钟后重试。
}
# The form was sent from another site.
common-login-elsewhere = 请从 Mangarove 自己的页面登录。
common-login-failed = 登录失败：服务器无法保存会话。请查看它的日志。
# Answer to a script that is not signed in; rarely seen.
common-login-needed = 请先登录。
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = 通过 { $provider } 登录
common-login-oidc-down = { $provider } 没有响应，所以暂时无法通过它登录。请稍后重试。
common-login-oidc-refused = { $provider } 没有允许你登录，或登录已被中止。
common-login-oidc-stale = 这次登录是在别处发起的，或已过期太久。请在这里重新开始。
common-login-oidc-token = { $provider } 有响应，但其回复未通过校验。服务器日志中有原因。
common-login-oidc-group = 你已在那里登录，但不在可以使用 Mangarove 的组中。
# On the login page after signing out.
common-login-signed-out = 你已退出登录。
common-updates-fresh = { $count } 部作品有新章节
common-find = 搜索全部
common-find-what = 作品、页面和设置
js-common-find-sources = 在所有图源中搜索“{ $text }”
