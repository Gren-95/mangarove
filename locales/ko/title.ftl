# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = 뒤로
# The cover; it opens a larger view.
title-larger-cover = 표지 크게 보기
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = { $chapter } 읽기
title-continue = { $chapter } 이어 읽기
# Every chapter is read: from the last one again.
title-reread = { $chapter } 다시 읽기
title-in-library = 서재에 있음
title-remove = 삭제
title-remove-question = 이 작품을 서재에서 삭제할까요?
title-add = 서재에 추가
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = 이미 서재에 있는 것 같아요:
# After a title in that list: the source it is read from.
title-already-from = { $source }에서
title-source-not-installed = 소스가 설치되지 않음
title-compare = 비교
title-refresh = 새로 고침
title-refresh-hint = 소스에 새 챕터 확인
title-share = 공유
title-share-hint = 링크 공유 또는 복사
title-source-gone = 이 작품의 소스가 더 이상 설치되어 있지 않아서 새 챕터를 받지 못해요. 옮기기로 다른 소스를 고르세요.

## Tabs: About, Comments, Other

title-tabs = 이 작품 더 보기
title-tab-about = 정보
title-tab-comments = 댓글
title-tab-other = 기타
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $source }에서 { $status }
title-no-tags = 아직 태그가 없어요.
title-tag-in-library = 서재에서 { $tag } 태그가 있는 작품
# A small search button after a tag.
title-tag-in-source = 이 소스에서 { $tag }
title-tag-in-source-hint = 이 소스에서 찾기
# Unfolds the tags; $count is how many there are.
title-show-all = { $count }개 모두 보기
title-show-fewer = 접기
# Unfold and fold a long text.
title-more = 더보기
title-less = 접기
title-no-description = 소스에서 설명을 제공하지 않아요.
title-loading = 불러오는 중…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = 점수, 리뷰, 포럼 글을 AniList에서 가져올 수 있어요. { $link }에서 켜세요.
title-comments-off-link = 설정의 자동화
title-move = 다른 소스로 옮기기
title-open-at-source = 소스 사이트에서 열기
title-new-cover = 새 표지
title-new-cover-hint = 소스의 현재 표지 가져오기
title-categories = 카테고리
title-note = 메모
title-note-hint = 이 작품에 대한 나만의 메모
title-edit-note = 편집
title-add-note = 메모 추가
title-note-example = 예: 토너먼트에서 멈춤
title-note-kept = Suwayomi에 저장되어 모든 기기에 보여요. 서재 검색은 메모도 찾아요.
title-cancel = 취소
title-save = 저장
title-done = 완료
# The larger cover.
title-cover-of = { $title } 표지
# The name of the file when the cover is saved.
title-cover-file = { $title } 표지

## Where the text comes from, such as "From AniList"

title-from = 출처: { $source }

## AniList: names and facts in the About tab

title-also-called = 다른 이름
title-all-names = 모든 이름
title-fewer-names = 이름 접기
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $year }년 { $kind }, { $status }
    [ky] { $year }년 { $kind }
    [ks] { $kind }, { $status }
    [ys] { $year }년, { $status }
    [y] { $year }년
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = 글·그림: { $names }
title-facts-story-and-art = 글: { $story }, 그림: { $art }
title-facts-story = 글: { $names }
title-facts-art = 그림: { $names }
title-more-from-anilist = AniList에서 더 보기
title-description = 설명
title-tags = 태그
title-related = 관련 작품
title-similar = 비슷한 작품
title-search-sources = 내 소스에서 검색
title-name-opens-search = 이름을 누르면 내 소스에서 검색해요.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = 이 작품에 대한 점수, 리뷰, 포럼 글이에요. 찾아보면 작품 이름이 AniList로 전송돼요.
title-find-on-anilist = AniList에서 찾기
title-mu-ask = 어디서든 나온 최신 챕터와 이 작품을 번역하는 그룹이에요. 찾아보면 작품 이름이 MangaUpdates로 전송돼요.
title-find-on-mu = MangaUpdates에서 찾기
# $name is the name that was looked for.
title-anilist-none = AniList에 { $name }(이)라는 작품이 없어요.
title-mu-none = MangaUpdates에 { $name }(이)라는 작품이 없어요.
title-which = 어느 것인가요?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
   *[other] { $count }화
}
# After a title found: other names it has.
title-candidate-also = 다른 이름: { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $year }년 { $kind }
title-this-one = 이거예요
title-another-name = 다른 이름으로 찾기
title-another-name-mu = MangaUpdates에서 다른 이름으로 찾기
title-look-for-name = 이 이름으로 찾기
title-not-on-anilist = AniList에 없어요
title-not-on-mu = MangaUpdates에 없어요
title-open-on-anilist = AniList에서 열기
title-open-on-mu = MangaUpdates에서 열기
title-not-this = 이 작품이 아닌가요?
title-marked-not-on-anilist = AniList에 없음으로 표시했어요.
title-marked-not-on-mu = MangaUpdates에 없음으로 표시했어요.
title-look-again = 다시 찾기
title-anilist-down = AniList가 응답하지 않았어요. Mangarove의 나머지 기능은 평소처럼 작동해요. 나중에 다시 시도하세요.
title-mu-down = MangaUpdates가 응답하지 않았어요. Mangarove의 나머지 기능은 평소처럼 작동해요. 나중에 다시 시도하세요.
title-try-again = 다시 시도

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = 평균 점수 { $score }
title-readers = 독자 { $count }명
title-reviews = 리뷰
title-review = { $user }, { $score }/100
title-review-helpful = { $user }, { $score }/100, { $rated }명 중 { $helpful }명이 도움이 됐다고 평가
title-forum = 포럼
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
   *[other] 답글 { $replies }개, 최근 { $when }
}
title-ago-today = 오늘
title-ago-yesterday = 어제
title-ago-days = { $count ->
   *[other] { $count }일 전
}
title-ago-months = { $count ->
   *[other] { $count }개월 전
}
title-no-discussion = 아직 리뷰나 글이 없어요.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = 최신 챕터: { $number }화.
title-mu-newest-complete = 최신 챕터: { $number }화, 완결.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, 현재 { $newest }화.
title-mu-behind-by = 내 소스가 { $count }화 뒤처졌어요
title-mu-has-it = 내 소스에 있어요.
title-mu-no-number = MangaUpdates가 아직 챕터 번호를 몰라요.
# $groups is the list of groups.
title-mu-translated-by = 번역: { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (중단)
title-mu-releases = 최근 공개
title-mu-release = { $chapter }화
title-mu-release-by = { $chapter }화, { $groups }

## A chapter with no web page

title-not-on-web = 웹에 없음
title-no-web-page = 이 챕터의 웹 페이지가 없어요
title-no-web-address = 소스에서 웹 주소를 제공하지 않아요.
title-back-to-chapter = 챕터로 돌아가기

## The chapter list

title-chapter-count = { $count ->
   *[other] { $count }화
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count }개 표시
title-newest-first = 최신순
title-oldest-first = 오래된순
title-groups = 그룹
title-groups-hint = 이 작품을 번역하는 그룹을 고르고 순서를 정해요
title-next-5 = 다음 5화
title-next-5-hint = 안 읽은 다음 5화 다운로드
title-all-unread = 안 읽은 챕터 전부
title-all-unread-hint = 안 읽은 챕터 모두 다운로드
title-no-chapters = 소스가 챕터를 보내지 않았어요. 새로 고침으로 다시 요청하세요.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
   *[other] 숨긴 그룹의 챕터 { $count }화는 표시하지 않았어요.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
   *[other] 다른 그룹의 같은 챕터 { $count }개는 표시하지 않았어요.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
   *[other] 챕터 사이의 공지 { $count }개를 제외했어요.
}
title-show-notes = 보기
title-keep-notes = 항상 여기에 표시
title-notes-kept = 이 작품은 챕터 사이의 공지를 항상 표시해요.
title-leave-notes-out = 설정대로 제외
title-all-read = 모든 챕터를 읽었어요.
title-none-match = 이 필터에 맞는 챕터가 없어요.
# Where a chapter is missing.
title-look-elsewhere = 다른 소스에서 찾기

## Order and filters of the chapter list

title-order = 순서
title-order-by = 정렬 기준
title-by-source = 소스 순서
title-by-number = 번호순
title-by-date = 업로드 날짜순
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = 안 읽음
title-filter-bookmarked = 북마크함
title-filter-downloaded = 다운로드됨
title-filter-device = 이 기기에 있음
title-select = 선택
title-select-hint = 여러 챕터를 골라 한 번에 변경해요
title-where-stopped = 멈춘 곳
title-where-stopped-hint = 다음에 읽을 챕터로 스크롤
# Short for chapter, in the field for a chapter number.
title-chapter-short = 화
title-go-to-number = 챕터 번호로 이동
title-go-to = 챕터로 이동

## A chapter in the list

title-stopped-at-page = { $page }페이지에서 멈춤
title-bookmarked = 북마크함
title-on-device = 이 기기에 있음
title-on-server = 서버에 있음
# A button that marks the chapter read or unread.
title-read-chapter = 읽음: { $chapter }
title-read-or-unread = 읽음 또는 안 읽음
title-more-for = { $chapter } 더보기

## Choosing several chapters

title-selected = 선택한 챕터
title-all-shown = 표시된 모든 챕터
title-all-shown-hint = 표시된 챕터 모두 선택
title-read = 읽음
title-mark-read = 읽음으로 표시
title-unread = 안 읽음
title-mark-unread = 안 읽음으로 표시
title-bookmark = 북마크
title-unbookmark = 북마크 해제
title-remove-bookmarks = 북마크 삭제
title-download = 다운로드
title-download-to-server = 서버에 다운로드
title-keep-here = 여기에 보관
title-keep-on-device = 이 기기에 보관
title-delete = 삭제
title-delete-from-server = 서버에서 삭제

## The groups of a title

title-groups-about = 한 챕터를 여러 그룹이 냈을 때는 마지막으로 읽은 그룹으로 이어서 읽어요. 그 그룹의 챕터가 없으면 이 목록의 첫 번째 그룹을 골라요. 숨긴 그룹은 목록, 읽기, 개수에서 제외돼요.
# Chapters with no group named by the source.
title-no-group = 그룹 이름 없음
title-group-up = { $group } 위로 이동
title-group-down = { $group } 아래로 이동
title-reset = 초기화

## The menu of a chapter

title-chapter = 챕터
title-remove-bookmark = 북마크 삭제
title-keep-next-5 = 이 챕터와 다음 4화를 이 기기에 보관
title-drop-from-device = 이 기기에서 삭제
title-read-before = 이전 챕터 모두 읽음으로 표시

## In scripts

js-title-show-notes = 보기
js-title-hide-notes = 숨기기
js-title-failed = 실패했어요. 다시 시도하세요.
js-title-added = 서재에 추가했습니다.
js-title-removed = 서재에서 뺐습니다.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = { $name }: 읽음으로 표시함
js-title-done-unread = { $name }: 안 읽음으로 표시함
js-title-done-bookmark = { $name }: 북마크함
js-title-done-unbookmark = { $name }: 북마크 삭제됨
js-title-done-delete = { $name }: 서버에서 삭제됨
js-title-done-download = { $name }: 다운로드 대기열에 추가됨
js-title-marked-read = { $n ->
   *[other] { $n }화를 읽음으로 표시했어요
}
js-title-no-such-chapter = 여기에는 그런 챕터가 없어요.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
   *[other] { $n }화
}
js-title-delete-question = { $n ->
   *[other] 서버에서 { $n }화를 삭제할까요?
}
js-title-delete = 삭제
js-title-download-question = { $n ->
   *[other] 서버에 { $n }화를 다운로드할까요?
}
js-title-download = 다운로드
js-title-edit-note = 편집
js-title-add-note = 메모 추가
js-title-note-saved = 메모 저장됨
js-title-note-removed = 메모 삭제됨
js-title-link-copied = 링크 복사됨
js-title-copy-link = 링크 복사:
js-title-done = 완료
js-title-new-cover = 표지를 새로 가져왔어요
js-title-discussion-failed = 토론을 불러오지 못했어요.
js-title-mu-failed = MangaUpdates 정보를 불러오지 못했어요.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = 읽음으로 표시
js-title-unlink-question = 이 작품과 { $name }의 연결을 해제할까요? 진행 상황이 더 이상 전송되지 않아요.
js-title-unlink = 연결 해제
js-title-remove-there-question = { $name }의 목록에서도 삭제할까요?
js-title-remove-there = 그곳에서도 삭제
js-title-keep-there = 그곳에는 남기기

## Favourites

title-favourite = 즐겨찾기
title-favourite-hint = 이 작품을 즐겨찾기에 추가하거나 빼요. 카테고리는 그대로예요.
