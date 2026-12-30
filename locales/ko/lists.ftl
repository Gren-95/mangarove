# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = 업데이트
lists-updates-none-unread = 여기에는 안 읽은 챕터가 없어요.
lists-updates-none = 아직 새 챕터가 없어요. 지금 확인을 눌러 찾아보세요.
lists-show-older = 이전 항목 보기
lists-unread-only = 안 읽은 것만
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (읽음)
# After the chapters shown of a title: how many more there are.
lists-more = 외 { $count }개
lists-titles = { $count ->
   *[other] 작품 { $count }개
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first }~{ $last }
lists-all-chapters = { $count ->
   *[other] 챕터 { $count }개 모두
}
lists-read = 읽기
lists-read-again = 다시 읽기
# Headings of the days in Updates and History.
lists-today = 오늘
lists-yesterday = 어제

## Checking for new chapters, at the top of Updates

lists-checking = 확인 중 { $finished }/{ $total }
lists-stuck = { $time } 동안 진행 없음: { $title }({ $source }) 대기 중.
lists-stuck-unknown = { $time } 동안 진행 없음.
lists-stuck-hint = 응답하지 않는 소스는 같은 소스의 다른 작품도 막고, Suwayomi는 포기하지 않아요. 확인을 멈추고, 다시 그러면 Suwayomi를 재시작하세요.
# $date is like "1 Dec, 14:05".
lists-last-checked = 마지막 확인: { $date }
lists-not-checked = 아직 확인 안 함
lists-check-now = 지금 확인
lists-check-stop = 정지
lists-failed = { $count ->
   *[other] 작품 { $count }개를 확인하지 못했어요
}
lists-failed-move-all = 모두 옮기기
lists-failed-move = 옮기기

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = 확인 대상과 주기
# Next to the heading above, after a dot.
lists-checked-never = 자동 확인 안 함
lists-checked-every = { $hours }시간마다
# $date is like "1 Dec, 14:05".
lists-checked-every-next = { $hours }시간마다, 다음 확인 약 { $date }
lists-checked-in-suwayomi = Suwayomi의 설정이라서 Suwayomi에도 똑같이 적용돼요.
lists-check-by-itself = 자동 확인
# Choices for how often Suwayomi checks.
lists-check-never = 안 함
lists-check-daily = 매일
lists-check-weekly = 매주
lists-check-every = { $hours }시간마다
lists-leave-out = 다음 작품은 제외
lists-leave-out-completed = 완결
lists-leave-out-not-started = 시작 안 함
lists-leave-out-unread = 안 읽은 챕터가 남음
lists-categories = 카테고리
# A button next to each category.
lists-check-category = 확인
lists-check-only = 지금 { $category }만 확인
lists-skipped = 마지막 확인에서 제외됨
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = 확인하지 않는 { $category }에 있음
lists-skipped-completed = 완결
lists-skipped-not-started = 시작 안 함
lists-skipped-unread = 안 읽은 챕터 있음
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = 서재에 없음
lists-skipped-by-suwayomi = Suwayomi가 제외함

## History and Bookmarks

lists-history = 기록
lists-history-none = 읽은 챕터가 여기에 나타나요.
lists-continue = { $title } 이어서 읽기
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, { $page }페이지
lists-bookmarks = 북마크
lists-bookmarks-none = 챕터 메뉴나 뷰어에서 챕터를 북마크하면 여기서 찾을 수 있어요.

## Scripts on these pages

js-lists-failed = 실패했어요. 다시 시도하세요.

## Statistics

stats-title = 통계
# Under the big numbers at the top; $count is that number.
stats-this-week = 이번 주 챕터
stats-this-month = 이번 달
stats-last-week = 지난주 { $count }
stats-last-month = 지난달 { $count }
stats-total = 전체 읽음
stats-finished = { $count ->
   *[other] 다 읽은 작품
}
stats-streak = { $count }일 연속으로 읽었어요.
stats-chart-days = 일별 읽은 챕터, 최근 { $days }일
stats-chart-weeks = 주별 읽은 챕터, 최근 { $weeks }주
stats-chart-months = 월별 읽은 챕터, 최근 { $months }개월
stats-group-by = 묶기 기준
stats-by-day = 일
stats-by-week = 주
stats-by-month = 월
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }: { $count ->
   *[other] { $count }화
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = { $date } 주: { $count ->
   *[other] { $count }화
}
# $from and $to are like "14:00".
stats-bar-hour = { $from }~{ $to }: { $count ->
   *[other] { $count }화
}
stats-today = 오늘
stats-nothing-in-time = 이 기간에는 아직 읽은 것이 없어요.
stats-as-table = 표로 보기
# Column headings of the tables under the charts.
stats-column-chapters = 챕터
stats-column-hour = 시간
stats-by-hour = 시간대별
stats-by-weekday = 요일별
stats-top-titles = 가장 많이 읽은 작품
stats-top-sources = 가장 많이 읽은 소스
stats-top-tags = 가장 많이 읽은 태그
stats-nothing-yet = 아직 읽은 것이 없어요.
stats-only-last-reading = Suwayomi는 각 챕터를 마지막으로 읽은 시간만 보관해요. 다시 읽은 챕터는 나중 날짜로 세고, 이전 기록은 세지 않아요.
stats-marked-together = 한꺼번에 읽음으로 표시한 챕터는 합계와 목록에는 들어가지만, 언제 읽었는지 알 수 없어 그래프에는 들어가지 않아요.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = 캘린더
calendar-which-titles = 대상 작품
calendar-whole-library = 서재 전체
calendar-estimated = 소스는 날짜를 공개하지 않으므로, 다가올 챕터는 이전 챕터를 바탕으로 추정해요.
# $time is like "14:05".
calendar-worked-out = { $time }에 계산함.
calendar-legend = 표지 보는 법
calendar-legend-sure = 요일을 지킴
calendar-legend-rough = 그 무렵
calendar-legend-out = 공개됨
calendar-this-week = 이번 주
calendar-earlier-this-week = 이번 주 초
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = 주
calendar-previous-week = 이전 주
calendar-next-week = 다음 주
calendar-week-range = { $from }~{ $to }
calendar-week-empty = 이 주에는 나왔거나 나올 예정인 챕터가 없어요.
# Over today's column, in place of the weekday.
calendar-today-heading = 오늘
calendar-nothing-due = 예정 없음
calendar-nothing = 아직 추정할 만큼 정기적으로 나오는 작품이 없어요. 작품이 먼저 몇 번 공개되어야 해요.
calendar-late = 이미 나왔어야 함
calendar-days-late = { $count ->
   *[other] { $count }일 늦음
}
# What is expected of a title.
calendar-chapter = { $number }화
calendar-next-chapter = 다음 챕터
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
   *[other] { $count }화
}
# A chapter that came out, for screen readers.
calendar-out = 공개됨

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = 그 무렵
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = 매주 { $weekday }
calendar-every-weeks = { $count }주마다
calendar-every-days = { $count }일마다
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }, { $count }일마다
calendar-around-day = { $day } 무렵
calendar-today = 오늘
calendar-tomorrow = 내일
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = 다음 챕터: { $when }
calendar-next-late = 다음 챕터: 이미 나왔어야 함, { $day }

## On this device

offline-title = 이 기기
# After the reason there is no connection, such as "This device has no network."
offline-still-works = 여기 보관된 것은 읽을 수 있고, 진행 상황은 나중에 전송돼요.
offline-try-again = 다시 시도
offline-lost-title = 연결되지 않음
offline-lost-waiting = 서버가 응답하면 페이지가 저절로 열려요. 전에 연 페이지는 메뉴에서 마지막 모습 그대로 볼 수 있어요.
offline-empty = 아직 아무것도 없어요. 챕터 메뉴를 열고 이 기기에 보관을 고르세요.
offline-remove-read = 읽은 챕터 삭제
offline-remove = 이 기기에서 삭제
offline-space = 이 기기의 공간
offline-limit = 최대 보관량
offline-no-limit = 제한 없음
offline-when-full = 한도에 도달하면
offline-full-stop = 멈추고 알리기
offline-full-oldest = 가장 오래된 읽은 챕터 삭제
offline-drop-read = 챕터를 읽으면 이 기기에서 삭제

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = Mangarove가 이사했어요
offline-moved-heading = Mangarove의 주소가 바뀌었어요
offline-moved-text = 지금 새 주소로 이동해요. 이 기기에 보관한 챕터는 예전 주소에 남아 있으니, 새 주소에서 다시 보관하세요.
offline-moved-go = 지금 이동

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = 이 기기에 저장할 공간이 없어요. 보관한 챕터를 일부 삭제하세요.
js-lists-device-full = 이 기기에 남은 공간이 없어요.
# While a chapter is saved: $done of $total pages.
js-lists-saving = { $name } 저장 중: { $done }/{ $total }
js-lists-cannot-keep = 이 브라우저는 챕터를 보관할 수 없어요.
js-lists-limit-reached = 이 기기의 한도에 도달했어요. 이 기기 항목에서 바꾸세요.
js-lists-limit-reached-some = 이 기기의 한도에 도달했어요: { $count }화 중 { $kept }화를 저장했어요. 이 기기 항목에서 바꾸세요.
js-lists-saved = { $n ->
    [1] 이 기기에 저장했어요
   *[other] 이 기기에 { $n }화를 저장했어요
}
js-lists-saving-stopped = 저장을 멈췄어요. { $count }화 중 { $kept }화를 저장했어요.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
   *[other] { $count }화, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = { $kept } 보관 중.
js-lists-space-limit = 최대 { $limit } 중 { $kept } 보관 중.
js-lists-space-left = { $kept } 보관 중, 이 사이트에 { $left } 남음.
js-lists-space-limit-left = 최대 { $limit } 중 { $kept } 보관 중, 이 사이트에 { $left } 남음.
# Why the page asked for could not be loaded.
js-lists-offline-network = 이 기기가 네트워크에 연결되어 있지 않아요.
js-lists-offline-unreachable = 서버에 연결할 수 없어요. 집 밖이라면 VPN이 꺼져 있을 수 있어요.
js-lists-offline-down = 서버는 응답하지만 Mangarove가 실행 중이 아니에요.
js-lists-offline-slow = 서버 응답이 너무 오래 걸려요.
js-lists-copy = { $when } 기준 페이지예요.
js-lists-try-again = 다시 시도
js-lists-lost-kept = 여기에 보관한 챕터 읽기 ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = 네트워크 없음. 이 기기에 보관한 챕터는 계속 열 수 있어요.
js-lists-connection-unreachable = 서버에 연결할 수 없어요. 이 기기에 보관한 챕터는 계속 열 수 있어요.
js-lists-connection-suwayomi = Suwayomi가 응답하지 않아요. 이미 열린 페이지는 계속 작동해요.
js-lists-connection-signin = 로그인이 끝났어요.
js-lists-sign-in = 로그인
js-lists-connection-ok = Mangarove와 Suwayomi가 응답해요.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = 연결, { $time }에 확인: { $state }

## Categories, a section of Settings

categories-title = 카테고리
categories-kept-in-suwayomi = Suwayomi에 저장되어 모든 기기에 적용돼요.
categories-new = 새 카테고리
categories-add = 추가
categories-none = 카테고리를 추가해 서재를 정리하세요.
categories-choose-icon = 아이콘 고르기
categories-is-private = 비공개: 보이게 하기 전까지 작품이 숨겨져요
categories-make-private = 비공개로 설정
categories-order = { $category } 순서
categories-order-hint = 끌거나 위아래 화살표 키를 사용하세요
categories-more = { $category } 더 보기
categories-not-private = 비공개 해제
categories-use-finished = 다 읽은 작품용으로 사용
categories-not-finished = 다 읽은 작품용 해제
categories-is-finished = 다 읽은 작품용
categories-rename = 이름 바꾸기
categories-delete = 삭제
# The dialog for choosing the icon of a category.
categories-icon = 아이콘
categories-icon-where = 메뉴에서 카테고리 옆에 표시돼요.
categories-no-icon = 아이콘 없음
js-lists-category-new-name = { $name }의 새 이름
js-lists-category-rename = 이름 바꾸기
js-lists-category-delete-sure = "{ $name }"을(를) 삭제할까요? 작품은 서재에 남아요.
js-lists-category-delete = 삭제
js-lists-category-icon-for = { $name } 아이콘

## Private categories, a section of Settings

privacy-title = 비공개 카테고리
privacy-about = 비공개 카테고리의 작품은 메뉴에서 비공개 보기를 고르기 전까지 서재, 업데이트, 기록, 북마크, 다운로드, 피드, 메시지에 나타나지 않아요. 카테고리 항목에서 카테고리 옆의 자물쇠로 비공개로 설정하세요.
privacy-no-protection = 공용 화면에서 보이지 않게 숨길 뿐이에요. 보호 기능은 아니에요. 한 번 보이게 하면 작품이 평소처럼 전송되고, Suwayomi 자체에서는 모든 것이 보여요.
privacy-change-pin = PIN 변경
privacy-ask-pin = 보이게 하기 전에 PIN 묻기
privacy-new-pin = 새 PIN
privacy-pin = PIN
privacy-save = 저장
privacy-no-pin = PIN 없음
privacy-show-first = 바꾸려면 먼저 비공개 카테고리를 보이게 하세요.
js-lists-category-moved = { $name }: 이제 { $place }번째예요
