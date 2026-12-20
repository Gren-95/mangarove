# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = 로그인
tracking-signing-in = 로그인하는 중…
tracking-trackers = 트래커
tracking-settings-intro = 읽는 대로 이 사이트들의 독서 목록을 최신으로 유지해요. 작품 페이지의 기타에서 작품을 연결하세요.
tracking-no-tracker-list = Suwayomi가 어떤 트래커가 있는지 알려 주지 않았어요. 나중에 다시 시도하세요.
tracking-none = 이 Suwayomi에는 트래커가 없어요.
tracking-expired = 로그인이 만료되었어요. 다시 로그인하세요.
tracking-signed-in = 로그인됨
tracking-not-signed-in = 로그인 안 됨
tracking-sign-out = 로그아웃
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = { $tracker }에서 로그인
# The name to sign in with, as a hint in the field.
tracking-name = 이름
tracking-name-on = { $tracker } 이름
tracking-password = 비밀번호
tracking-password-on = { $tracker } 비밀번호
tracking-sign-in = 로그인
tracking-kept-by-suwayomi = 이름, 비밀번호, 로그인 정보는 Suwayomi로 보내져 Suwayomi가 보관해요. Mangarove는 보관하지 않아요.
tracking-sign-in-refused = 트래커가 로그인을 받아들이지 않았어요
tracking-password-refused = 트래커가 이름이나 비밀번호를 받아들이지 않았어요

## A title's links, on its page under Other

tracking-heading = 트래킹
tracking-not-reached = 트래커에 전달되지 않았어요. 나중에 다시 시도하세요.
tracking-no-records = Suwayomi가 무엇을 트래킹하는지 알려 주지 않았어요. 나중에 다시 시도하세요.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = AniList 등의 사이트에서 독서 목록을 최신으로 유지하세요. { $link }에서 로그인할 수 있어요.
tracking-sign-in-first-link = 설정의 트래커
tracking-find-on = { $tracker }에서 찾기
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, { $chapter }화
tracking-summary-of = { $status }, { $chapter }/{ $total }화
tracking-summary-score = { $status }, { $chapter }화, 점수 { $score }
tracking-summary-of-score = { $status }, { $chapter }/{ $total }화, 점수 { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = { $tracker } 로그인이 만료되어 진행 상황 전송을 기다리고 있어요. { $link }.
tracking-sign-in-again = 다시 로그인
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = { $tracker }에 로그인하지 않아서 진행 상황 전송을 기다리고 있어요. { $link }.
tracking-behind = 여기서 { $chapter }화까지 읽었지만 { $tracker }에 아직 반영되지 않았어요.
tracking-send-now = 지금 보내기
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker }에서는 { $chapter }화까지 더 읽었어요.
tracking-take-over = 여기서도 읽음으로 표시
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [1] 여기서 { $first }화를 읽음으로 표시해요.
   *[other] 여기서 { $first }화부터 { $last }화까지 { $count }화를 읽음으로 표시해요.
}
tracking-change = 변경
tracking-status = 상태
tracking-last-chapter = 마지막으로 읽은 챕터
tracking-score = 점수
# No score given.
tracking-score-none = 없음
# Dates of reading.
tracking-started = 시작일
tracking-finished = 완료일
tracking-private-on = { $tracker }에서 비공개
tracking-save = 저장
tracking-read-again = { $tracker }에서 다시 읽기
tracking-unlink = 연결 해제

## Finding a title on a tracker

tracking-find = 찾기
tracking-keep-private = { $tracker }에서 비공개로 유지
tracking-no-answer = { $tracker }이(가) 응답하지 않았어요. 나중에 다시 시도하세요.
tracking-nothing-found = 찾은 결과가 없어요. 다른 이름으로 검색해 보세요.
tracking-pick = 이 작품에 해당하는 것을 고르세요. 고르기 전에는 아무것도 연결되지 않아요.
tracking-best-match = 가장 일치
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
   *[other] { $count }화
}
tracking-see-on = { $tracker }에서 보기
tracking-link = 연결

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = 후속작
anilist-relation-prequel = 전작
anilist-relation-parent = 본편
anilist-relation-side-story = 외전
anilist-relation-spin-off = 스핀오프
anilist-relation-alternative = 다른 버전
anilist-relation-character = 같은 등장인물
anilist-relation-summary = 요약
anilist-relation-compilation = 모음집
anilist-relation-contains = 일부 수록
anilist-relation-source = 원작
anilist-relation-adaptation = 각색
anilist-relation-other = 관련 작품
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = 완결
anilist-status-releasing = 연재 중
anilist-status-not-yet-released = 미공개
anilist-status-cancelled = 연재 중단
anilist-status-hiatus = 휴재 중
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = 완결
anilist-status-releasing-alone = 연재 중
anilist-status-not-yet-released-alone = 미공개
anilist-status-cancelled-alone = 연재 중단
anilist-status-hiatus-alone = 휴재 중
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = 소설
anilist-kind-one-shot = 단편
anilist-kind-manhwa = 한국 만화
anilist-kind-manhua = 중국 만화
anilist-kind-manga = 일본 만화
