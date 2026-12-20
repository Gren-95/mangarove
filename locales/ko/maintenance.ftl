# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = 유지 관리
# Link back to the Settings page.
maintenance-back = 설정
maintenance-intro = Suwayomi와 Mangarove의 유지 관리예요. 대부분 거의 필요하지 않아요.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = 섹션
# The row of links to the parts of the page.
maintenance-nav-backups = 백업
maintenance-nav-clearing = 지우기
maintenance-nav-version = 버전
maintenance-nav-covers = 표지
maintenance-nav-attention = 확인 필요
maintenance-nav-errors = 오류

## Maintenance: backups

maintenance-backup-heading = Suwayomi 백업
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = 백업에는 서재, 카테고리, 읽은 기록, 설정이 담겨요. { $warning } 백업은 이 기기로 바로 다운로드되며 다른 곳에는 보관되지 않아요.
maintenance-backup-intro-warning = 트래커 로그인 정보도 담길 수 있으니 안전한 곳에 보관하고 공유하지 마세요.
# Opens the list of what goes into a backup.
maintenance-backup-choose = 담을 항목 고르기
maintenance-backup-manga = 서재의 작품
maintenance-backup-categories = 카테고리
maintenance-backup-chapters = 챕터와 읽은 기록
maintenance-backup-history = 읽기 기록
maintenance-backup-tracking = 트래커
maintenance-backup-tracking-hint = 트래커 사이트의 로그인 정보가 담길 수 있어요.
maintenance-backup-client-data = Mangarove 같은 앱의 데이터
maintenance-backup-client-data-hint = Suwayomi에 저장된 메모, 숨긴 그룹, 기타 설정이에요.
maintenance-backup-server-settings = Suwayomi 설정
maintenance-backup-make = 백업 만들기
maintenance-backup-unreadable = Suwayomi가 읽을 수 있는 백업 파일이 아니에요. 손상되었거나, 잘렸거나, 다른 앱의 파일일 수 있어요.
maintenance-restore-heading = 백업 확인 또는 복원
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = 백업 파일을 고르세요. 먼저 확인하며, 복원하기 전에는 아무것도 바뀌지 않아요. 최대 { $most } MB.
maintenance-restore-choose = 백업 파일 고르기
maintenance-restore-start = 이 백업 복원
maintenance-restore-dialog-title = 이 백업을 복원할까요?
maintenance-restore-dialog-adds = 백업의 작품, 카테고리, 읽은 기록은 지금 Suwayomi에 있는 것에 추가돼요.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }. Mangarove 같은 앱의 데이터(메모, 숨긴 그룹 등)도 마찬가지예요.
maintenance-restore-dialog-replace = 백업의 설정이 지금 Suwayomi의 설정을 대신해요
maintenance-restore-dialog-undo = 되돌릴 수 없어요. 지금 상태로 되돌리고 싶을 수도 있다면 먼저 백업을 만드세요.
maintenance-restore-cancel = 취소
maintenance-restore-confirm = 복원

## Maintenance: clearing

maintenance-clearing-heading = 지우기
maintenance-clear-images-heading = 캐시된 이미지
maintenance-clear-images-hint = 페이지나 표지가 깨지거나 오래된 것처럼 보일 때, 또는 서버 공간을 확보할 때 도움이 돼요.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = 지우기
maintenance-clear-images-confirm = 캐시된 이미지를 지울까요? 탐색하면서 저장된 페이지와 표지가 삭제되고, 필요할 때 소스에서 다시 가져와요. 다운로드한 챕터와 서재의 표지는 남아요.
maintenance-clear-images = 캐시된 이미지 지우기
maintenance-clear-browser-heading = 내장 브라우저의 쿠키와 캐시
maintenance-clear-browser-hint = Suwayomi는 일부 사이트를 자체 브라우저로 열어요. 소스가 사이트 확인을 계속 통과하지 못하거나 로그인을 계속 요구할 때 지우면 도움이 돼요.
maintenance-clear-browser-confirm = 내장 브라우저의 쿠키와 캐시를 지울까요? 소스 로그인과 통과한 사이트 확인이 잊혀요.
maintenance-clear-browser = 쿠키와 캐시 지우기

## Maintenance: the version of Suwayomi

maintenance-version-heading = Suwayomi 버전
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = 새 버전 확인
maintenance-version-install = 새 버전 설치는 서버 관리자가 해야 해요.
maintenance-version-unknown = Suwayomi가 응답하지 않아서 버전을 알 수 없어요.

## Maintenance: covers

maintenance-covers-heading = 표지
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
   *[other] 표지 { $count }개 보관 중, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = 다운로드한 챕터: { $size }. { $link }
maintenance-downloads-see = 다운로드 보기
maintenance-covers-explain = Mangarove는 모든 표지의 작은 사본을 계속 보관하므로, 소스에서 표지가 바뀌어도 저절로 바뀌지 않아요. 작품 하나의 새 표지를 받으려면 작품 페이지의 기타에서 새 표지를 누르세요.
# The button that confirms, in the question before it.
maintenance-covers-again-yes = 다시 만들기
maintenance-covers-again-confirm = 모든 표지를 다시 만들까요? 탐색할 때 Suwayomi에서 다시 만들어지므로 한동안 느려져요.
maintenance-covers-again = 모든 표지 다시 만들기

## Maintenance: titles that need attention

maintenance-attention-heading = 확인이 필요한 작품
# $cause is an error, often in English.
maintenance-attention-unread = 마지막 확인 결과를 읽지 못했어요: { $cause }
maintenance-attention-none = 확인이 필요한 것이 없어요.
maintenance-attention-hint = 작품을 다른 소스로 옮기거나, 새로 고쳐 소스에 다시 요청하세요.
maintenance-attention-move = 옮기기
maintenance-attention-refresh = 새로 고침
# Under a title, why it needs attention.
maintenance-trouble-no-source = 소스가 설치되지 않음
maintenance-trouble-no-chapters = 챕터가 없음
maintenance-trouble-failed-check = 마지막 새 챕터 확인에서 실패함

## Maintenance: the last errors

maintenance-errors-heading = 최근 오류
maintenance-errors-none = Mangarove를 시작한 뒤로 오류가 없어요.
maintenance-errors-count = { $count ->
   *[other] Mangarove를 시작한 뒤로 오류 { $count }개
}
maintenance-errors-hint = 주소, 키, 토큰은 빠져 있으므로 신고할 때 공유해도 돼요.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }, { $place }, { $times }회
# When the time of an error is not known.
maintenance-some-time = 언젠가
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = 비공개 작품

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file }은(는) 더 새로운 Mangarove가 작성했어요(형식 { $found }, 이 버전은 { $known }까지 알아요). 이 버전이 이해하는 부분만 쓰고, 원래 파일은 { $copy }(으)로 보관해요.
# $cause is an error in English.
maintenance-file-damaged = { $file }을(를) 읽지 못해서({ $cause }) Mangarove가 이 파일 없이 시작했어요.
maintenance-file-damaged-kept = { $file }을(를) 읽지 못해서({ $cause }) Mangarove가 이 파일 없이 시작했어요. 파일은 { $copy }(으)로 보관해요.

## Maintenance: texts for the page's script

js-maintenance-backup-making = 백업을 만드는 중이에요. 서재가 크면 1분 정도 걸릴 수 있어요.
js-maintenance-backup-failed = 백업을 만들지 못했어요. Suwayomi가 바쁘거나 꺼져 있을 수 있어요. 다시 시도하세요.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = 백업 완료: { $name }, { $size }. 안전한 곳에 보관하세요.
js-maintenance-file-too-big = { $name }은(는) { $size }로, 백업 최대 크기보다 커요.
js-maintenance-checking = { $name } 확인 중…
js-maintenance-not-sent = 파일을 보내지 못했어요. 다시 시도하세요.
js-maintenance-too-large = 백업이라기엔 파일이 너무 커요.
js-maintenance-no-answer = Suwayomi가 응답하지 않았어요. 다시 시도하세요.
js-maintenance-readable = { $name }은(는) Suwayomi가 읽을 수 있는 백업이에요.
# $list is a list of names.
js-maintenance-missing-sources = 설치되지 않은 사용 소스: { $list }. 해당 작품은 복원되지만, 소스를 설치하기 전까지 새 챕터를 받지 못해요.
js-maintenance-missing-trackers = 로그인하지 않은 사용 트래커: { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = 시작 대기 중
js-maintenance-step-categories = 카테고리 복원 중
js-maintenance-step-manga = 작품 복원 중
js-maintenance-step-meta = 앱 데이터 복원 중
js-maintenance-step-settings = 설정 복원 중
js-maintenance-step-other = 복원 중
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }: { $done }/{ $total }…
js-maintenance-restored = 백업을 복원했어요.
js-maintenance-restore-failed = 복원하다가 중간에 실패했어요. 지금까지 복원된 것은 남아요.
js-maintenance-sending = 백업 보내는 중…
js-maintenance-restore-not-started = 복원을 시작하지 못했어요. 다시 시도하세요.
js-maintenance-cleared-images = 캐시된 이미지를 지웠어요.
js-maintenance-cleared-browser = 내장 브라우저의 쿠키와 캐시를 지웠어요.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = 확인하는 중…
js-maintenance-version-failed = 새 버전을 확인하지 못했어요. Suwayomi가 인터넷에 연결되어 있지 않을 수 있어요.
js-maintenance-newest = 최신 버전이에요.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = 새 버전이 나왔어요: { $tag }.{ " " }
js-maintenance-what-is-new = 새로운 기능
js-maintenance-covers-again = 탐색할 때 표지가 다시 만들어져요.

## Downloads: the page

downloads-title = 다운로드
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = 자동화
downloads-stored-heading = 서버에 있음
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = Mangarove가 자동 다운로드를 멈췄어요. { $why } { $link }에서 한도를 바꾸세요.
downloads-own = { $count ->
   *[other] 이 중 { $count }화는 Mangarove가 직접 다운로드했어요.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
   *[other] 이 중 { $count }화는 Mangarove가 직접 다운로드했어요(최대 { $limit }화).
}
# $free and $total are sizes such as 120 GB.
downloads-disk = 디스크 공간: { $total } 중 { $free } 남음.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = 디스크 공간: { $total } 중 { $free } 남음, { $warning }.
downloads-disk-nearly-full = 거의 가득 참
downloads-stored-none = 다운로드한 챕터가 없어요.
downloads-stored-summary = 작품 { $titles }개의 { $count }화, 그중 { $read }화 읽음.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = 삭제
downloads-delete-read-confirm = { $count ->
   *[other] 읽은 챕터 { $count }화를 삭제할까요? 북마크한 챕터는 남아요.
}
downloads-delete-read-title = 읽은 챕터 삭제
downloads-delete-read = 읽은 것 삭제
downloads-delete-all-confirm = { $count ->
   *[other] 서버에서 { $count }화를 모두 삭제할까요?
}
downloads-delete-all-title = 모든 다운로드 삭제
downloads-delete-all = 모두 삭제
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count }화
   *[other] { $count }화, { $read }화 읽음
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = { $title }의 읽은 챕터를 삭제할까요?
downloads-title-delete-read-label = { $title }의 읽은 챕터 삭제
# Short button beside each title, next to its icon.
downloads-title-delete-read = 읽음
downloads-title-delete-all-confirm = { $title }의 다운로드한 챕터를 모두 삭제할까요?
downloads-title-delete-all-label = { $title }의 모든 다운로드 삭제
# Short button beside each title, next to its icon.
downloads-title-delete-all = 전체

## Downloads: new chapters

downloads-new-heading = 새 챕터
downloads-new-who = 새 챕터를 자동으로 다운로드하는 주체
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] 챕터를 자동으로 다운로드하는 것은 두 가지예요. { $suwayomi }는 여기서 고른 카테고리에서 확인 중에 찾은 새 챕터를 다운로드할 수 있어요. Suwayomi의 설정이라서 Suwayomi에도 똑같이 적용돼요. { $mangarove }는 { $link }에서 읽는 동안 다음 챕터를 미리 다운로드해 둘 수 있어요(지금은 꺼짐).
   *[other] 챕터를 자동으로 다운로드하는 것은 두 가지예요. { $suwayomi }는 여기서 고른 카테고리에서 확인 중에 찾은 새 챕터를 다운로드할 수 있어요. Suwayomi의 설정이라서 Suwayomi에도 똑같이 적용돼요. { $mangarove }는 { $link } 설정에 따라 읽는 동안 다음 { $ahead }화를 미리 다운로드해 둬요.
}
downloads-new-suwayomi = Suwayomi가 새 챕터 다운로드
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = 기본값
downloads-include-always = 항상
downloads-include-never = 안 함

## Downloads: the queue

downloads-queue-empty = 대기 중인 것이 없어요.
downloads-queue-waiting = { $count }개 대기 중
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count }개 대기 중, { $failed }
downloads-queue-failed = { $count }개 실패
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. 일시 정지됨.
downloads-queue-pause = 일시 정지
# Starts the paused queue again.
downloads-queue-resume = 계속
downloads-queue-retry-all = 모두 다시 시도
# The button that confirms, in the question before it.
downloads-queue-clear-yes = 지우기
downloads-queue-clear-confirm = { $count ->
   *[other] 대기열에서 { $count }화를 모두 뺄까요?
}
downloads-queue-clear = 지우기
downloads-queue-hint = 작품을 열어 챕터를 서버에 저장하세요.
downloads-queue-first-title = 이것 먼저 다운로드
downloads-queue-first = 먼저
downloads-queue-cancel-title = 이 작품 모두 취소
downloads-queue-cancel-label = { $title } 모두 취소
# After the name of a chapter that failed to download.
downloads-item-failed = · 실패
downloads-item-failed-after = { $tries ->
   *[other] · { $tries }번 시도 후 실패
}
downloads-item-retry = 다시 시도
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = 앞으로: { $chapter }
downloads-item-later = 뒤로: { $chapter }
downloads-item-cancel = { $chapter } 취소

## Downloads: texts for the page's script

js-downloads-not-done = 실패했어요. 다시 시도하세요.

## Duplicates: the list

duplicates-title = 중복
duplicates-intro = 서재에 두 번 들어 있을 가능성이 높은 작품이에요. 보통 두 소스에서 온 경우예요. 이러면 진행 상황이 나뉘고, 둘 다 새 챕터를 확인해요. 비교한 뒤 하나만 남기세요. 읽은 기록은 함께 옮겨져요.
duplicates-none = 서재에 두 번 들어 있는 작품은 없는 것 같아요.
# Why titles are thought to be the same.
duplicates-same-name = 같은 이름
duplicates-by-anilist = 다른 이름이 일치 (AniList 기준)
duplicates-similar = 비슷한 이름, 덜 확실함
duplicates-no-source = 소스가 설치되지 않음
duplicates-unread = 안 읽음 { $count }
duplicates-compare = 비교
# Marks a group as not being the same title.
duplicates-dismiss = 같지 않음

## Duplicates: comparing

duplicates-compare-title = 비교
duplicates-nothing-to-compare = 비교할 것이 없어요
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = { $link }에서 서재의 작품을 2~6개 고르세요.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = 챕터
duplicates-open-from-each = 화를 각각 열기
# Labels of the facts about each title.
duplicates-fact-source = 소스
duplicates-fact-status = 상태
duplicates-fact-author = 작가
duplicates-fact-chapters = 챕터
duplicates-fact-newest = 최신
duplicates-fact-missing = 빠진 챕터
duplicates-fact-read = 읽음
duplicates-fact-bookmarked = 북마크함
duplicates-fact-downloaded = 다운로드됨
# The source of a title is not installed.
duplicates-not-installed = 설치 안 됨
duplicates-author-unknown = 알 수 없음
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = 없음
duplicates-more-gaps = 외 빠진 구간 { $count }개
duplicates-date-unknown = 날짜 알 수 없음
duplicates-today = 오늘
duplicates-yesterday = 어제
duplicates-days-ago = { $count ->
   *[other] { $count }일 전
}
duplicates-months-ago = { $count ->
   *[other] { $count }개월 전
}
duplicates-years-ago = { $count ->
   *[other] { $count }년 전
}
duplicates-open = { $chapter } 열기
duplicates-no-chapter = 여기에는 { $number }화가 없어요
duplicates-keep-this = 이것 남기기

## Duplicates: keeping one

duplicates-keep-title = 하나 남기기
duplicates-keep-heading = 이것을 남길까요?
duplicates-keep-counts = { $count ->
   *[other] { $count }화, { $read }화 읽음
}
# A title merged into the one kept, and its source.
duplicates-from = 합칠 작품: { $title } ({ $source })
duplicates-from-no-source = 합칠 작품: { $title } (소스가 설치되지 않음)
duplicates-plan-read = 읽음으로 표시할 챕터: { $count }화.
duplicates-plan-started = 읽던 페이지를 유지하는 챕터: { $count }화.
duplicates-plan-bookmarked = 함께 옮겨지는 북마크: { $count }개.
duplicates-plan-leaves = 카테고리는 함께 옮겨지고, 이 작품은 서재에서 빠져요.
duplicates-plan-nothing-unread = 읽은 챕터가 안 읽음으로 바뀌지 않아요.
duplicates-keep-no-chapters = 이 작품에는 챕터가 없어서 합칠 수 없어요. 다른 작품을 남기세요.
duplicates-delete-downloads = { $count ->
   *[other] 다른 작품에서 다운로드한 { $count }화도 삭제해요. 체크하지 않으면 서버에 남아요.
}

## Duplicates: texts for the page's script

js-duplicates-none = 서재에 두 번 들어 있는 작품은 없는 것 같아요.
