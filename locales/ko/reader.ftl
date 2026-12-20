# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = 뒤로
reader-chapters = 챕터
reader-auto = 자동 스크롤
# Tooltip; (s) is the key for it.
reader-auto-key = 자동 스크롤 (s)
reader-bookmark = 이 챕터 북마크
# Tooltip of the bookmark button.
reader-bookmark-short = 챕터 북마크
reader-keep = 이 기기에 보관
reader-full = 전체 화면
# Tooltip; (f) is the key for it.
reader-full-key = 전체 화면 (f)
reader-settings = 설정
reader-previous = 이전 챕터
reader-next = 다음 챕터
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = 챕터 및 페이지
# Tooltip of the page count; (c) is the key for it.
reader-count-key = 챕터 (c)

## At the end of the last chapter

reader-end-finished = 이 작품을 다 읽었어요.
reader-end-latest = 최신 챕터였어요.

## Pages and chapters that did not load

reader-failed-page = 불러오지 못한 페이지
reader-try-again = 다시 시도
reader-try-all-again = 모두 다시 시도
reader-stuck = 다음 챕터를 불러오지 못했어요.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = 자동 스크롤 중
reader-auto-stop = 스크롤 정지
# Tooltips; the key is in brackets.
reader-auto-stop-key = 정지 (s)
reader-slower = 느리게
reader-slower-key = 느리게 (-)
reader-faster = 빠르게
reader-faster-key = 빠르게 (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = 뷰어 사용법
reader-hint-bars = 페이지를 탭하면 메뉴 막대가 나타나거나 사라져요.
reader-hint-count = 페이지 번호를 탭하면 챕터 목록이 열려요.
reader-hint-gear = 톱니바퀴에서 설정을 바꾸고 챕터를 이 기기에 보관할 수 있어요.
reader-hints-done = 알겠어요

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = 페이지로 이동, 저장 또는 공유 (g)
reader-page = 페이지
reader-close = 닫기
reader-go-to-page = 페이지로 이동
reader-go = 이동
reader-save-page = 이 페이지 저장
reader-share-page = 이 페이지 공유
reader-page-error = 페이지를 가져오지 못했어요. 다시 시도하세요.

## Keyboard shortcuts, the list opened with ?

reader-keys = 키보드 단축키
reader-key-next = 다음 챕터
reader-key-previous = 이전 챕터
reader-key-turn = 페이지 모드: 페이지 넘기기
reader-key-down = 아래로 스크롤
reader-key-zoom = 확대, 축소, 원래대로
reader-key-auto = 자동 스크롤 시작 또는 정지
reader-key-speed = 자동 스크롤 중: 빠르게, 느리게
reader-key-chapters = 챕터
reader-key-page = 페이지로 이동
reader-key-full = 전체 화면
reader-key-bookmark = 챕터 북마크
reader-key-back = 작품으로 돌아가기
reader-key-list = 이 목록
reader-zoom-note = 두 손가락, 두 번 탭, 또는 Ctrl과 마우스 휠로도 확대할 수 있어요.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = 그룹 이름 없음
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = 다른 그룹
# Description of a page picture for screen readers.
reader-page-alt = { $total }페이지 중 { $page }페이지
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = 이 소스에는 { $first }화가 없어요.
reader-gap-many = 이 소스에는 { $first }화부터 { $last }화까지 없어요.
reader-other-sources = 다른 소스에서 찾기

## A chapter that did not open

reader-source-said = 소스 메시지: { $cause }
reader-update-offer = 이 소스의 업데이트가 있어요. 업데이트하면 보통 해결돼요.
reader-update = 업데이트
reader-refresh = 챕터 목록 새로 고침
reader-open-title = 작품 열기
reader-move = 다른 소스로 옮기기
# Back to the title's page.
reader-title = 작품
reader-library = 서재로 가기
reader-skip = 다음 챕터로 건너뛰기
reader-refresh-on-title = 작품 페이지에서 챕터 목록 새로 고침

## Texts the reader's script fills in

js-reader-page-retrying = { $n }페이지를 불러오지 못했어요. 다시 시도하는 중…
js-reader-page-failed = { $n }페이지를 불러오지 못했어요
js-reader-page-loading = { $n }페이지 불러오는 중…
js-reader-not-on-device = 다음 챕터가 이 기기에 없어요.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }: { $total }페이지 중 { $page }페이지, 챕터
js-reader-count-pair = { $shown }: { $total }페이지 중 { $first }페이지와 { $second }페이지, 챕터
js-reader-bookmarked = 북마크함
js-reader-bookmark-removed = 북마크 삭제됨
js-reader-failed = 실패했어요. 다시 시도하세요.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/분
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, { $total }페이지 중 { $page }페이지
js-reader-go-to-page = 페이지로 이동 (1~{ $total })
