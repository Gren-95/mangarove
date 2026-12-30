# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = 서재
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
   *[other] 작품 { $count }개 검색
}
library-search-label = 작품 검색
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = 전체
library-categories = 카테고리
library-edit-categories = 카테고리 편집
library-select = 선택
library-select-hint = 여러 작품을 골라 한 번에 변경해요
library-favourites = 즐겨찾기
library-other-titles = 다른 작품
library-favourite = 즐겨찾기
library-favourite-hint = 선택한 작품을 모두 즐겨찾기에 추가해요
library-unfavourite = 즐겨찾기 해제
library-unfavourite-hint = 선택한 작품을 모두 즐겨찾기에서 빼요
library-unread = 안 읽음
library-not-started = 시작 안 함
library-downloaded = 다운로드됨
# Name of the filter menu of publishing status.
library-status = 상태
# Name of the filter menu of sources.
library-source = 소스
library-tags = 태그
library-sort-by = 정렬 기준
library-sort-recent = 최근 읽음
library-sort-unread = 안 읽은 챕터 많은 순
library-sort-added = 추가한 날짜
library-sort-title = 제목

## The covers

library-duplicates = { $count ->
    [1] 서재에 두 번 들어 있을 수 있는 작품이 하나 있어요
   *[other] 서재에 두 번 들어 있을 수 있는 작품이 { $count }개 있어요
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count }화 다운로드됨
library-tags-hint = 한 번 탭하면 태그가 있는 작품, 다시 탭하면 태그가 없는 작품을 보여요.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = 선택한 작품
library-select-all = 표시된 작품 모두 선택
library-all-shown = 표시된 모든 작품
library-mark-read-hint = 모든 챕터를 읽음으로 표시
library-mark-read = 읽음
library-mark-unread-hint = 모든 챕터를 안 읽음으로 표시
library-mark-unread = 안 읽음
library-download-hint = 안 읽은 챕터 다운로드
library-download = 다운로드
library-delete-downloads-hint = 다운로드한 챕터 삭제
library-delete-downloads = 다운로드 삭제
library-refresh-hint = 소스에 새 챕터 확인
library-refresh = 새로 고침
library-move-hint = 다른 소스로 옮기기
library-move = 옮기기
library-compare-hint = 작품 2~6개를 나란히 비교
library-compare = 비교
library-remove-hint = 서재에서 삭제
library-remove = 삭제
library-done = 완료
library-categories-hint = 선택한 모든 작품에 적용돼요. 반쯤 체크된 상자는 일부 작품만 해당된다는 뜻이에요.
library-download-text = 선택한 각 작품의 다음 안 읽은 챕터.
library-next-5 = 다음 5화
library-next-10 = 다음 10화
library-all-unread = 안 읽은 챕터 전부

## An empty library, and searches that find nothing

library-empty = 서재가 비어 있어요
library-empty-text = 소스에서 작품을 찾아 추가하거나, 예전 서재를 복원하세요.
library-find = 탐색에서 작품 찾기
library-restore = 예전에 서재가 있었나요? Suwayomi 자체 페이지의 설정, 백업에서 Suwayomi 백업을 복원하세요.
library-none-filtered = 이 필터에 맞는 작품이 없어요.
library-none = 맞는 작품이 없어요. 검색어를 줄이거나 다른 카테고리를 고르세요.

## Publishing status of a title, from its source

status-ongoing = 연재 중
status-completed = 완결
status-hiatus = 휴재 중
status-cancelled = 연재 중단
status-licensed = 정식 출판
status-unknown = 상태 알 수 없음

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = 안 읽음
library-chapters-bookmarked = 북마크함
library-chapters-downloaded = 다운로드됨
library-chapters-device = 이 기기에 있음
library-chapters-by-source = 소스 순서
library-chapters-by-number = 번호
library-chapters-by-date = 업로드 날짜

## Texts the library's script fills in

js-library-selected = { $n }개 선택함
js-library-undo = 실행 취소
js-library-undo-failed = 실행 취소하지 못했어요.
js-library-failed = 실패했어요. 다시 시도하세요.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
   *[other] 작품 { $count }개를 변경하지 못했어요: { $reason }
}
js-library-not-refreshed = { $count ->
   *[other] 작품 { $count }개를 새로 고치지 못했어요: { $reason }
}
js-library-not-removed = { $count ->
   *[other] 작품 { $count }개를 삭제하지 못했어요: { $reason }
}
js-library-not-queued = { $count ->
   *[other] 작품 { $count }개를 대기열에 넣지 못했어요: { $reason }
}
js-library-mark-read-question = { $count ->
   *[other] 작품 { $count }개의 모든 챕터를 읽음으로 표시할까요?
}
js-library-mark-read = 읽음으로 표시
js-library-mark-unread-question = { $count ->
   *[other] 작품 { $count }개의 모든 챕터를 안 읽음으로 표시할까요?
}
js-library-mark-unread = 안 읽음으로 표시
js-library-delete-question = { $count ->
   *[other] 서버에서 작품 { $count }개의 다운로드한 챕터를 삭제할까요?
}
js-library-delete = 삭제
js-library-compare-count = 비교할 작품을 2~6개 고르세요.
js-library-refreshing = { $count ->
   *[other] 백그라운드에서 작품 { $count }개를 새로 고치는 중이에요. 진행 상황은 메뉴에 표시돼요.
}
js-library-removed = { $count ->
   *[other] 서재에서 작품 { $count }개를 삭제했어요.
}
# $name is the category.
js-library-added-to = { $count ->
   *[other] { $name }에 작품 { $count }개를 추가했어요.
}
js-library-removed-from = { $count ->
   *[other] { $name }에서 작품 { $count }개를 삭제했어요.
}
js-library-downloading = { $count ->
   *[other] 작품 { $count }개를 다운로드하는 중이에요. 다운로드에서 확인하세요.
}
library-continue-reading = 이어서 읽기
library-resume-unread = 읽지 않은 화 { $count }개

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = 완독
finished-title = 다 읽은 작품
finished-count = { $count ->
   *[other] 다 읽은 작품 { $count }개를 { $shelf }(으)로 옮길 수 있습니다
}
finished-explain = 모두 끝까지 읽은 완결 작품입니다. 지금 있는 카테고리에서는 빠집니다.
finished-why = 모두 읽었고, 완결된 작품입니다.
# A hint on the button that moves one title.
finished-leaves = 지금 있는 카테고리에서는 빠집니다
finished-move = { $shelf }(으)로 옮기기
finished-moved = { $shelf }(으)로 옮겼습니다.
finished-stay = 그대로 두기
finished-stay-all = 모두 그대로 두기
