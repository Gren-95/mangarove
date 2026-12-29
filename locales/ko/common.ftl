# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $month } { $day }일
# 1 Dec
date-day-mon = { $mon } { $day }일
# 1 Dec, 14:05
date-day-mon-time = { $mon } { $day }일 { $time }
# Tue 1 Dec
date-wd-day-mon = { $mon } { $day }일 ({ $wd })
# 1 December 2026
date-day-month-year = { $year }년 { $month } { $day }일
# 1 Dec 2026
date-day-mon-year = { $year }년 { $mon } { $day }일
# December 2026
date-month-year = { $year }년 { $month }
# Tuesday, 1 December
date-weekday-day-month = { $month } { $day }일 { $weekday }

month-1 = 1월
month-2 = 2월
month-3 = 3월
month-4 = 4월
month-5 = 5월
month-6 = 6월
month-7 = 7월
month-8 = 8월
month-9 = 9월
month-10 = 10월
month-11 = 11월
month-12 = 12월
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = 1월
month-alone-2 = 2월
month-alone-3 = 3월
month-alone-4 = 4월
month-alone-5 = 5월
month-alone-6 = 6월
month-alone-7 = 7월
month-alone-8 = 8월
month-alone-9 = 9월
month-alone-10 = 10월
month-alone-11 = 11월
month-alone-12 = 12월
month-short-1 = 1월
month-short-2 = 2월
month-short-3 = 3월
month-short-4 = 4월
month-short-5 = 5월
month-short-6 = 6월
month-short-7 = 7월
month-short-8 = 8월
month-short-9 = 9월
month-short-10 = 10월
month-short-11 = 11월
month-short-12 = 12월

# Monday is 1.
weekday-1 = 월요일
weekday-2 = 화요일
weekday-3 = 수요일
weekday-4 = 목요일
weekday-5 = 금요일
weekday-6 = 토요일
weekday-7 = 일요일
weekday-short-1 = 월
weekday-short-2 = 화
weekday-short-3 = 수
weekday-short-4 = 목
weekday-short-5 = 금
weekday-short-6 = 토
weekday-short-7 = 일

## Words shared by many pages

common-library = 서재
common-settings = 설정
common-to-top = 맨 위로
common-about = 정보
common-signed-in = { $user }(으)로 로그인됨.
common-sign-out = 로그아웃
common-cancel = 취소
common-ok = 확인
common-show = 보기
common-close = 닫기
common-try-again = 다시 시도
common-go-to-library = 서재로 가기
common-titles = { $count ->
   *[other] 작품 { $count }개
}
common-minutes = { $count ->
   *[other] { $count }분
}
common-hours = { $count }시간
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = 안 읽음 { $count }

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = 본문으로 건너뛰기
# Names the menu for screen readers.
common-nav-main = 주 메뉴
common-show-categories = 카테고리 보기
common-show-categories-title = 카테고리 보기 또는 숨기기
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = 대기 { $waiting }개, 실패 { $failed }개
common-downloads-failed = 실패 { $count }개
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = 더보기

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = 탐색
place-updates = 업데이트
place-history = 기록
place-bookmarks = 북마크
place-downloads = 다운로드
place-device = 이 기기
place-device-short = 이 기기
place-calendar = 캘린더
place-stats = 통계
place-favourites = 즐겨찾기

## Private categories and blurred covers, switched in the menu

common-hide-private = 비공개 숨기기
common-hide-private-title = 비공개 카테고리를 다시 숨겨요
common-show-private = 비공개 보기
common-show-private-title = 비공개 카테고리 보기
common-blur-switch = 표지 흐리게
common-blur-switch-title = 모든 표지를 흐리게 하거나 다시 보여요
# The dialog that shows private categories: for how long.
common-show-private-for = 기간
common-show-private-visit = 이번 방문 동안
# A title from a private category, opened while those are out of sight.
common-out-of-sight = 숨겨짐
common-out-of-sight-text = 비공개 카테고리에 있는 작품이에요. 열려면 비공개 카테고리를 보이게 하세요.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = 이 주소에 접속할 수 있는 누구나 Mangarove를 사용할 수 있어요.
common-open-warning = { $first } 자체 로그인을 쓰려면 AUTH_USER와 AUTH_PASSWORD_HASH를 설정하거나, 앞단에 로그인을 요구하는 프록시를 두세요. 방법은 Mangarove 저장소의 docs/reverse-proxy.md에 있어요.
common-open-warning-ok = 알겠어요

## Filter menus. $menu is the name of the menu.

common-filters = 필터
common-filters-clear = 필터 지우기
common-filter-any = 전체
common-filter-only = 이것만
common-filter-hide = 숨기기
common-filter-show = 표시
common-filter-hidden = { $name }: 숨김
common-filter-remove = 필터 제거: { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = 기본값
common-filter-descending = { $name }, 내림차순
common-filter-ascending = { $name }, 오름차순

## Keys, as About and the reader list them

common-key-right = 오른쪽 화살표
common-key-left = 왼쪽 화살표
common-key-down = 아래쪽 화살표
common-key-up = 위쪽 화살표
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } 또는 { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - 및 +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = 서재 검색
common-shortcut-next = 다음 챕터
common-shortcut-previous = 이전 챕터
common-shortcut-scroll = 자동 스크롤 시작 또는 정지
common-shortcut-speed = 스크롤 중 느리게 및 빠르게
common-shortcut-leave = 뷰어 나가기
common-letters-off = 글자나 기호 하나로 된 단축키는 설정에서 꺼져 있어요. 화살표, Space, Page Up, Page Down, Esc는 계속 작동해요.

## About, in Settings

common-about-text = Suwayomi 서재를 위한 빠른 웹 뷰어예요.
common-about-keyboard = 키보드
common-about-website = 웹사이트
# What changed in this version.
common-about-new = 새로운 기능
common-about-source = 소스 코드
common-about-report = 문제 신고
common-about-donate = Mangarove 후원하기
common-about-license = GPL-3.0 라이선스의 자유 소프트웨어예요.
# In place of Suwayomi's version.
common-about-not-answering = 응답 없음
common-about-untested = Mangarove는 Suwayomi { $oldest }부터 { $newest }까지의 빌드로 테스트했고, { $version }은 테스트하지 않았어요. 대부분 잘 작동하겠지만, 문제가 생기면 신고해 주세요.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = Suwayomi가 이해하지 못했어요: { $fields }. API가 바뀌었으니 신고해 주세요.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = 아직 확인 안 함
common-dot-answering = 응답함
common-dot-slow = 느리게 응답함
common-dot-unsure = 한 번 응답하지 않음
common-dot-failing = 응답하지 않음
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, { $seconds }초 걸림
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }: { $error }
common-dot-checked = { $state }. { $date }에 확인함

## Pages that did not load

common-failure-title = 이 페이지를 불러오지 못했어요
common-failure-unreachable = Mangarove가 Suwayomi에 연결할 수 없어요
# $address is the address Mangarove asked, as code.
common-failure-down = Mangarove는 모든 것을 Suwayomi를 통해 읽는데, { $address }에 요청했지만 응답이 없었어요. 보통 원인은 다음과 같아요:
common-failure-down-starting = Suwayomi가 실행 중이 아니거나 아직 시작하는 중이에요. 1분 정도 걸릴 수 있어요.
common-failure-down-address = SUWAYOMI_URL이 다른 곳을 가리키고 있어요. 컨테이너 안에서 localhost는 그 컨테이너 자신이에요. Suwayomi 컨테이너의 이름이나 주소를 쓰세요.
common-failure-down-login = Suwayomi가 로그인을 요구해요. SUWAYOMI_AUTH, SUWAYOMI_USER, SUWAYOMI_PASSWORD를 설정하세요.

# Why a chapter did not open: a title, and what helps.
common-why-down = Suwayomi가 응답하지 않았어요
common-why-down-advice = Mangarove는 모든 것을 Suwayomi를 통해 읽는데, Suwayomi가 다시 시작하는 중일 수 있어요. 잠시 후 다시 시도하세요.
common-why-login = Suwayomi가 로그인을 거부했어요
common-why-login-advice = Suwayomi가 로그인을 요구하는데, Mangarove의 로그인 정보를 받아들이지 않았어요. 서버에서 SUWAYOMI_AUTH, SUWAYOMI_USER, SUWAYOMI_PASSWORD를 확인한 뒤 Mangarove를 다시 시작하세요.
common-why-unknown = 이 챕터는 더 이상 없어요
common-why-unknown-advice = 이 링크를 만든 뒤 작품의 챕터 목록이 바뀌었어요. 작품을 열어 챕터를 다시 찾으세요.
common-why-gone = 소스에서 이 챕터가 사라졌어요
common-why-gone-advice = 소스에서 챕터를 삭제했거나 번호를 바꿨어요. 챕터 목록을 새로 고치면 보통 새 번호로 다시 찾을 수 있어요.
common-why-source = 소스에 문제가 있어요
common-why-source-advice = 나중에 다시 시도하거나 작품을 다른 소스로 옮기세요.
common-said-uninstalled = 확장 프로그램이 더 이상 설치되어 있지 않아요. 다시 설치하거나 작품을 다른 소스로 옮기세요.
common-said-slow = 사이트가 응답하는 데 너무 오래 걸렸어요.
common-said-busy = 짧은 시간에 너무 많이 방문해서 사이트가 잠시 쉬어 달라고 해요.
common-said-blocked = 사이트가 접속을 거부했어요. 로봇인지 확인하려는 경우가 많아요.
common-said-login = 사이트에서 로그인을 요구해요. 소스 설정에서 할 수 있어요.
common-said-gone = 사이트에 더 이상 없어요.
common-said-broken = 지금 사이트 자체에 장애가 있어요.
common-said-unreachable = 사이트를 찾을 수 없거나 연결할 수 없어요. 멈췄거나 주소가 바뀌었을 수 있어요.
common-said-empty = 이 소스에는 이 작품의 챕터가 없어요.
common-said-changed = 사이트가 바뀌어서 확장 프로그램이 읽을 수 없어요. 보통 확장 프로그램을 업데이트하면 해결돼요.
common-said-unclear = 소스에서 문제가 생겼어요.
common-said-details = 기술 정보

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = 새 챕터

## Texts for scripts

js-common-ok = 확인
js-common-cancel = 취소
js-common-failed = 실패했어요. 다시 시도하세요.
js-common-pin-wrong = PIN이 맞지 않아요.
js-common-pin-too-many = 잘못 입력한 횟수가 너무 많아요. 몇 분 뒤에 다시 시도하세요.
# Under a search field: the searches made before on this device.
js-common-recent = 최근 검색
js-common-recent-clear = 지우기
js-common-recent-remove = 최근 검색에서 { $search } 삭제

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = 나만의 만화 서재

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = 로그인
common-login-user = 이름
common-login-password = 비밀번호
common-login-button = 로그인
common-login-wrong = 이름과 비밀번호가 일치하지 않아요.
common-login-resting = { $minutes ->
   *[other] 시도 횟수가 너무 많아요. { $minutes }분 뒤에 다시 시도하세요.
}
# The form was sent from another site.
common-login-elsewhere = Mangarove 자체 페이지에서 로그인하세요.
common-login-failed = 로그인하지 못했어요. 서버가 세션을 저장하지 못했어요. 서버 로그를 확인하세요.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = 먼저 로그인하세요.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = { $provider }(으)로 로그인
common-login-oidc-down = { $provider }이(가) 응답하지 않아서 지금은 이 방법으로 로그인할 수 없어요. 나중에 다시 시도하세요.
common-login-oidc-refused = { $provider }에서 로그인을 허용하지 않았거나 로그인이 중단되었어요.
common-login-oidc-stale = 이 로그인은 다른 곳에서 시작되었거나 너무 오래전에 시작되었어요. 여기서 다시 시작하세요.
common-login-oidc-token = { $provider }이(가) 응답했지만 응답을 검증할 수 없었어요. 이유는 서버 로그에 있어요.
common-login-oidc-group = 그곳에는 로그인되어 있지만 Mangarove를 사용할 수 있는 그룹에 속해 있지 않아요.
# On the login page after signing out.
common-login-signed-out = 로그아웃했어요.
common-updates-fresh = 새 화가 있는 작품 { $count }개
common-find = 전체 검색
common-find-what = 작품, 페이지, 설정
js-common-find-sources = 모든 소스에서 “{ $text }” 검색
