# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [1] { $first }화가 없어요
   *[other] { $first }화부터 { $last }화까지 없어요
}

## Saved searches, under Browse

other-search-needs-name = 저장한 검색에는 이름이 필요해요
other-searches-at-most = 검색은 최대 { $most }개까지 저장할 수 있어요

## Favourites

favourites-title = 즐겨찾기
favourites-shown-as = 즐겨찾기 보기
favourites-by-category = 카테고리별
favourites-together = 모두 함께
favourites-none = 아직 즐겨찾기가 없어요. 작품 페이지에서 별표를 누르거나, 서재에서 선택으로 여러 작품을 고르세요.
favourites-suwayomi-note = 즐겨찾기는 Mangarove가 저장해요. Suwayomi와 그 밖의 앱에는 보이지 않아요.

## The setup walkthrough, on a first start

setup-title = Mangarove 설정하기
setup-step = { $steps }단계 중 { $step }단계
setup-welcome = Mangarove에 오신 것을 환영해요
setup-welcome-text = 시작하기 전에 몇 가지를 골라 주세요. 모두 미리 골라져 있고, 나중에 설정에서 언제든 바꿀 수 있어요.
setup-device-note = 언어와 테마는 이 기기에 저장되므로, 휴대폰이나 컴퓨터마다 따로 정할 수 있어요.
setup-favourites = 즐겨찾기
setup-favourites-text = 가장 좋아하는 작품에 별표를 달아 보세요. 카테고리마다 전용 줄과 필터가 생기고, 모든 카테고리에서 모아 새 챕터가 있는 작품을 먼저 보여 주는 페이지도 생겨요. 작품은 원래 카테고리에 그대로 있어요.
setup-other-sites = 다른 사이트의 정보
setup-other-sites-text = 작품 페이지에 AniList의 토론, 다른 이름, 상세 정보와 MangaUpdates의 최신 챕터와 그룹을 보여 줄 수 있어요. 이를 찾기 위해 Mangarove가 작품 이름을 이 사이트들로 보내요.
setup-ready = 준비 완료
setup-ready-text = 다 됐어요. 탐색에서 소스를 추가해 작품을 찾고, 미리 다운로드나 새 챕터 메시지 등은 설정에서 확인하세요.
setup-back = 뒤로
setup-next = 다음
setup-finish = 읽기 시작

## Background work: a line in the menu, and pages that wait for it

work-dismiss = 이 메시지 숨기기
work-refreshing-one = { $title } 새로 고치는 중
work-refreshing = 작품 새로 고치는 중: { $total }개 중 { $done }개
work-refreshed = { $count ->
   *[other] 작품 { $count }개를 새로 고쳤어요
}
work-refresh-failed = { $count ->
   *[other] { $total }개 중 { $count }개를 새로 고치지 못했어요: { $reason }
}
work-refresh-failed-one = 새로 고치지 못했어요: { $reason }
work-refresh-failed-named = 새로 고치지 못했어요: { $title }. { $reason }
work-moving = { $title } 옮기는 중
work-moving-a-title = 작품 옮기는 중
work-moved = 새 소스로 옮겼어요
work-move-failed = 옮기지 못했어요: { $reason }
work-looking = 저장소에 새 소스를 확인하는 중
work-looked = 소스 목록이 최신이에요
work-look-failed = 저장소가 응답하지 않았어요: { $reason }
work-downloading = 챕터 다운로드 중: { $total }개 중 { $done }개
work-downloaded = 다운로드 완료
work-wait-details = { $source }에서 정보와 챕터를 가져오는 중
work-wait-chapters = { $source }에서 챕터를 가져오는 중
work-wait-note = 페이지를 떠나도 계속되고, 진행 상황은 메뉴에 표시돼요.
