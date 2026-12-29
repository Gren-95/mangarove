# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = 탐색
# The label of the search buttons, for screen readers.
browse-search = 검색
browse-back = 뒤로
# The button that opens the page of installed sources.
browse-manage = 소스 관리
browse-manage-hint = 소스를 추가하고, 켜고 끄거나, 설정을 바꾸거나, 삭제해요
browse-search-all = 모든 소스 검색
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = 최신 작품
browse-latest-hint = 소스에 최근 추가되거나 업데이트된 작품
browse-latest-none = 최신 작품을 보여 주는 소스가 없거나 지금 응답하는 소스가 없어요.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = 성인용 숨기기
browse-hide-mature-hint = 성인 전용 소스를 빼요
browse-hide-source = 최신 작품에서 { $source } 빼기
browse-saved = 저장한 검색
browse-no-sources = 아직 소스가 없어요
browse-no-sources-text = 소스는 작품을 가져오는 사이트예요. 각 소스는 확장 기능에 들어 있고, 확장 기능은 저장소에서 받아요.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
   *[other] 소스 { $count }개가 응답하지 않아요
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = 각 소스가 아직 응답하는지 가끔씩 확인해요.
browse-only-answering = 응답하는 소스만
browse-checking = 확인하는 중…
browse-check-now = 지금 확인
# While a search through every source runs; the page counts up as they answer.
browse-searching = 소스 { $count }개 검색 중

## Source updates, at the top of Browse

browse-up-to-date = 소스가 최신 상태예요.
browse-updates = { $count ->
   *[other] 소스 업데이트 { $count }개
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = { $when }에 확인함.
browse-not-looked = Mangarove를 시작한 뒤로 업데이트를 확인하지 않았어요.
browse-look-hint = 확장 기능 저장소에 새 버전 확인
browse-look-now = 지금 확인
browse-update-all = 모두 업데이트
# The state of one source update.
browse-update-waiting = 대기 중
browse-update-running = 업데이트 중…
browse-update-failed = 실패
browse-try-again = 다시 시도
browse-update-available = 업데이트 있음
# Shown when an update waited too long for Suwayomi.
browse-update-busy = Suwayomi가 이 소스로 계속 바빠요. 나중에 다시 시도하세요
browse-obsolete = { $count ->
   *[other] 확장 기능 { $count }개가 더 이상 업데이트되지 않아요
}
browse-obsolete-text = 사이트가 바뀌면 이 확장 기능은 영영 작동하지 않아요. 작품을 다른 소스로 옮기세요.
browse-move-all = 모두 옮기기
browse-move = 옮기기
browse-obsolete-unused = 서재에서 이 소스를 쓰는 작품이 없어요.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = 일치 결과
browse-exact = 정확히 일치
browse-all-results = 모든 결과
browse-in-library = 서재에 있음
browse-show = 보기
browse-show-all = 전체
browse-show-owned = 서재에 있음
browse-show-not-owned = 서재에 없음
browse-elsewhere = 다른 소스로 서재에 있음
browse-hide = 탐색에서 숨기기
browse-hide-title = 탐색에서 { $title } 숨기기
browse-hide-dupes = 중복 숨기기
browse-hide-dupes-hint = 다른 소스로 이미 가진 작품 빼기
browse-show-hidden = 숨긴 작품 보기
# Under a title found under another of its names.
browse-other-name = 다른 이름 (AniList 기준)
browse-saved-remove = 저장한 검색 { $name } 삭제
browse-remove = 삭제

## One source

browse-check = 확인
browse-check-hint = 지금 이 소스가 응답하는지 확인
browse-move-source = 모든 작품 옮기기
browse-move-source-hint = 서재에서 이 소스의 모든 작품을 다른 소스로 옮겨요
# For screen readers: the tabs Popular and Latest.
browse-lists = 목록
browse-popular = 인기
browse-latest = 최신
browse-search-source = { $source } 검색
browse-filters = 필터
browse-filters-count = 필터 ({ $count })
browse-save-search = 검색 저장
browse-save-search-hint = 이 검색과 필터를 이름을 붙여 저장해요. 모든 기기에 적용돼요
# $filters are the names of the filters, as the source calls them.
browse-lost = 이 소스에 저장한 검색의 일부 필터가 더 이상 없어서 제외했어요: { $filters }.
browse-asking = { $source }에서 작품을 불러오는 중이에요
browse-no-exact-page = 이 페이지에는 정확히 일치하는 결과가 없어요. 비슷한 결과 { $count }개는 모든 결과에 있어요.
browse-nothing = 찾은 결과가 없어요. 검색어를 줄여 보세요.
browse-nothing-here = 이 소스에는 여기 보여 줄 것이 없어요.
# For screen readers: the links to other pages of results.
browse-pages = 페이지
browse-previous = 이전
browse-more = 작품 더 보기
browse-next = 다음
browse-loading = 불러오는 중
browse-clear = 지우기
browse-show-results = 결과 보기

## Sources: installed extensions, adding them, and repositories

sources-title = 소스
sources-tab-installed = 설치됨
sources-add = 소스 추가
sources-repos = 저장소
sources-browse = 탐색
sources-settings = 설정
sources-remove = 삭제
sources-cancel = 취소
sources-no-extensions = 아직 설치된 확장 기능이 없어요. 소스는 확장 기능에 들어 있어요.
sources-installed-text = 확장 기능마다 소스가 하나 이상 들어 있어요. 끈 소스는 설치된 채로 남지만 탐색에서는 사라져요.
sources-titles = { $count ->
    [0] 서재에 작품 없음
   *[other] 서재에 작품 { $count }개
}
# $repo is the name or address of a repository.
sources-from = 출처: { $repo }
sources-obsolete = 더 이상 업데이트되지 않음
# Opens the list of sources of one extension.
sources-own = { $count ->
    [1] 소스
   *[other] 소스 { $count }개
}
sources-switch-on = { $source } 켜기
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] 작품 없음
   *[other] 작품 { $count }개
}
sources-remove-warning = 서재의 { $titles }이(가) { $extension }을(를) 쓰고 있어요. 이 확장 기능이 없으면 새 챕터를 받지 못하고, 다운로드하지 않은 챕터는 열리지 않아요. 먼저 다른 소스로 옮기세요.
sources-move-first = 먼저 옮기기
sources-remove-anyway = 그래도 삭제
sources-in-use = { $count ->
    [1] 서재의 작품 하나가 이 확장 기능을 쓰고 있어요. 먼저 옮기거나 그래도 삭제하세요.
   *[other] 서재의 작품 { $count }개가 이 확장 기능을 쓰고 있어요. 먼저 옮기거나 그래도 삭제하세요.
}
sources-remove-failed = 삭제되지 않았어요. Suwayomi 메시지: { $cause }
sources-failed = 실패했어요. Suwayomi 메시지: { $cause }

## Adding sources

sources-need-repo = 먼저 저장소가 필요해요
sources-need-repo-text = 소스는 확장 기능에 들어 있고, 확장 기능은 다른 사람들이 관리하는 목록인 저장소에서 받아요. 저장소를 추가하면 제공하는 것이 여기에 나타나요.
sources-add-repo = 저장소 추가
sources-search = 확장 기능 검색
sources-language = 언어
sources-languages-in-use = 사용 중인 언어
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = 사용 중인 언어 ({ $languages })
sources-all-languages = 모든 언어
sources-found = { $count ->
   *[other] 확장 기능 { $count }개
}
sources-found-left-out = { $count ->
   *[other] 확장 기능 { $count }개
}. 콘텐츠 경고가 있는 { $left }개는 제외했어요.
sources-hide-warned = 콘텐츠 경고 숨기기
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = 방금 저장소가 응답하지 않아서 이 목록은 오래된 것일 수 있어요. { $cause }
sources-look-timeout = 30초 안에 응답 없음
sources-nothing-offered = 저장소에 아직 제공하는 것이 없어요. 나중에 다시 확인하거나, 저장소 항목에서 주소를 확인하세요.
sources-nothing-fits = 맞는 것이 없어요. 검색어를 줄이거나 모든 언어를 고르세요.
sources-page = { $pages }페이지 중 { $page }페이지
sources-warning = 콘텐츠 경고
sources-warning-adults = 성인 전용 작품이에요
sources-warning-some-adults = 일부 작품이 성인 전용이에요
# That an extension is installed.
sources-installed = 설치됨
sources-install = 설치
sources-install-failed = 설치되지 않았어요. Suwayomi 메시지: { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = Suwayomi가 설치하지 않았어요. 저장소에 더 이상 없을 수 있어요. 새 버전을 확인하고 다시 시도하세요.
sources-install-unread = 설치했지만 소스를 읽을 수 없었어요: { $cause }
sources-languages-question = 설치했어요. { $count }개 언어의 소스가 있어요. 어떤 언어를 쓸까요?
sources-languages-others = 나머지는 설치된 채로 꺼져 있어요. 나중에 설치됨 탭에서 바꿀 수 있어요.
sources-switch-on-chosen = 켜기
sources-browse-popular = 인기 작품 탐색
sources-open = 열기
sources-choose-language = 언어를 하나 이상 고르세요.

## The settings of one source

sources-settings-text = 이 소스의 설정이며 Suwayomi에 저장돼요. 바꾸면 바로 저장돼요.
sources-no-settings = 이 소스에는 설정이 없어요.
sources-not-saved = 저장되지 않았어요. Suwayomi 메시지: { $cause }

## Repositories

sources-repo-warning = 소스는 확장 기능에 들어 있고, 확장 기능은 저장소에서 받아요. 확장 기능은 다른 사람이 작성한 코드이며 Suwayomi가 있는 서버에서 실행돼요. 신뢰하는 저장소만 추가하세요.
sources-repo-no-suggestions = Mangarove는 저장소를 추천하지 않아요. 저장소 주소는 보통 index.min.json으로 끝나요.
sources-repo-before = 추가하기 전에
sources-repo-used = { $count ->
    [0] 이 저장소에서 받은 확장 기능이 없어요
   *[other] 확장 기능 { $count }개를 이 저장소에서 받았어요
}
sources-repo-remove-hint = 이 저장소 삭제
sources-repo-what = 저장소란?
sources-repo-add-label = 주소로 저장소 추가
sources-repo-add = 추가
sources-repo-understood = 확장 기능은 다른 사람의 코드이며 서버에서 실행된다는 것을 이해했어요.
sources-repo-not-address = 웹 주소가 아니에요. 저장소 주소는 https://로 시작해요
sources-repo-added-already = 이미 추가한 저장소예요.
sources-repo-unreadable = Suwayomi가 그 주소에서 저장소를 읽지 못했어요. Suwayomi 메시지: { $cause }

## Names of the languages of extensions

sources-lang-many = 다국어
sources-lang-en = 영어
sources-lang-es = 스페인어
sources-lang-es-419 = 스페인어 (라틴 아메리카)
sources-lang-fr = 프랑스어
sources-lang-de = 독일어
sources-lang-it = 이탈리아어
sources-lang-pt = 포르투갈어
sources-lang-pt-br = 포르투갈어 (브라질)
sources-lang-ru = 러시아어
sources-lang-uk = 우크라이나어
sources-lang-pl = 폴란드어
sources-lang-tr = 튀르키예어
sources-lang-ar = 아랍어
sources-lang-ja = 일본어
sources-lang-ko = 한국어
sources-lang-zh = 중국어
sources-lang-zh-hans = 중국어 (간체)
sources-lang-zh-hant = 중국어 (번체)
sources-lang-id = 인도네시아어
sources-lang-vi = 베트남어
sources-lang-th = 태국어

## Moving one title to another source

moving-title = 다른 소스로 옮기기
# $title is the title being moved.
moving-heading = { $title } 옮기기
moving-text = 다른 소스에서 같은 작품을 고르세요. 읽은 챕터, 북마크, 카테고리도 함께 옮겨져요.
moving-look-for = 찾을 작품
# $names are other names of the title, from AniList.
moving-other-names = 이 이름으로 찾지 못하면 { $names }(으)로도 찾아요.
moving-to-itself = 작품을 자기 자신으로 옮길 수는 없어요
moving-no-chapters-short = 새 소스에 챕터가 없어요
moving-confirm = 이 작품을 옮길까요?
# Above the old and the new title.
moving-from = 원래
moving-to = 새로
moving-not-installed = 소스가 설치되지 않음
moving-chapters = { $count }화
moving-plan-read = 읽음으로 표시할 챕터: { $count }화. 원래 소스에서 읽은 챕터: { $read }화.
moving-plan-started = 읽던 페이지를 유지하는 챕터: { $count }화.
moving-plan-bookmarks = 함께 옮겨지는 북마크: { $count }개.
moving-plan-leaves = 원래 작품은 서재에서 빠져요. 이미 다운로드한 챕터는 서버에 남아요.
moving-no-chapters = 새 소스에 이 작품의 챕터가 없어서 옮길 수 없어요.
moving-use-in-list = 옮기기 목록에서 이것 사용
moving-move = 작품 옮기기

## Moving many titles at once

moving-many-title = 작품 옮기기
moving-many-heading = { $count ->
   *[other] 작품 { $count }개를 다른 소스로 옮기기
}
moving-many-none = 옮길 작품이 없어요.
# $titles are the first five titles.
moving-titles-and-more = { $titles } 외 { $count }개
moving-sources-order = 이 소스들에서 이 순서로 찾기
moving-sources-order-text = 각 작품을 첫 번째 소스에서 찾고, 없으면 다음 소스에서 찾아요. 수락하기 전에는 아무것도 옮겨지지 않아요.
moving-source-up = { $source } 위로 이동
moving-source-down = { $source } 아래로 이동
moving-look = 찾기
moving-list-title = 작품 옮기는 중
moving-list-empty = 옮기는 작품이 없어요. 서재에서 작품을 고르고 옮기기를 누르세요.
moving-list-count = { $count ->
   *[other] 작품 { $count }개.
}
moving-list-looking = { $count }개 더 찾는 중.
moving-list-summary = 옮김 { $moved }, 확인 필요 { $check }, 찾지 못함 { $missing }, 실패 { $failed }, 건너뜀 { $skipped }.
moving-accept-sure = 모든 챕터를 유지하는 정확한 일치 { $count }개 수락
moving-clear = 목록 지우기
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, { $chapters }화, { $read }화 읽음
moving-looking = 찾는 중…
moving-did-not-move = 옮기지 못함: { $why }
moving-skipped = 건너뜀
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, { $chapters }화
moving-candidate-author = { $source }, { $chapters }화, { $author }
moving-similar = 비슷한 이름
moving-missing = { $count }화 없음
moving-other-matches = { $count ->
   *[other] 다른 일치 { $count }개
}
moving-moving = 옮기는 중…
moving-moved = 옮김
moving-no-match = 일치 없음
moving-accept = 수락
moving-choose-another = 다른 것 고르기
moving-by-hand = 직접 찾기
moving-skip = 건너뛰기
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = 찾지 못했어요. { $errors }
moving-not-in-sources = 고른 소스에 이 이름의 작품이 없어요
moving-gone = Suwayomi에서 작품이 사라졌어요
moving-source-no-answer = { $source }: 응답 없음

## Texts for scripts

js-browse-failed = 실패했어요. 다시 시도하세요.
js-browse-loading = 작품을 더 불러오는 중이에요
js-browse-the-end = 더 이상 작품이 없어요
js-browse-hidden = 탐색에서 숨겼어요. 작품을 옮길 때는 계속 보여요.
js-browse-source-hidden = 최신 작품에서 뺐어요. 숨긴 항목을 표시하면 되돌릴 수 있어요.
js-browse-searched = 소스 { $total }개 중 { $done }개 검색함
js-browse-found-in = 소스 { $total }개 중 { $count }개에서 찾음
js-browse-no-exact = 정확히 일치하는 결과 없음
js-browse-nothing = 찾은 결과가 없어요. 검색어를 줄여 보세요.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
   *[other] 비슷한 결과 { $count }개는 모든 결과에 있어요
}
js-browse-no-answer = { $count }개가 응답하지 않음
js-browse-no-filters = 이 소스에는 필터가 없어요.
js-browse-filters-failed = 필터를 불러오지 못했어요. 닫고 다시 시도하세요.
js-browse-checking = 확인하는 중…
js-browse-save-as = 이 검색을 저장할 이름:
js-browse-save = 저장
js-browse-updating = 업데이트 중…
js-browse-installing = 설치 중…
js-browse-installed = 설치됨
js-browse-try-again = 다시 시도
js-browse-choose-language = 언어를 하나 이상 고르세요.
js-browse-remove-extension = { $name }을(를) 삭제할까요?
js-browse-remove = 삭제
js-browse-saving = 저장 중…
js-browse-saved = 저장됨
js-browse-adding = 추가 중…
js-browse-add = 추가
js-browse-remove-repo = 이 저장소를 삭제할까요?
js-browse-remove-repo-used = { $count ->
    [1] 이 저장소를 삭제할까요? 여기서 받은 확장 기능은 남지만 더 이상 업데이트되지 않아요.
   *[other] 이 저장소를 삭제할까요? 여기서 받은 확장 기능 { $count }개는 남지만 더 이상 업데이트되지 않아요.
}
js-browse-choose-source = 소스를 하나 이상 고르세요.
