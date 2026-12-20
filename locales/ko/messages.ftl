# Messages that go out without a device: Telegram, notifications and webhooks. They are written
# in the language set under Settings, Automation. Also why downloads were held back, and what
# Komga, Kavita and the check of sources say went wrong.

## Telegram

message-telegram-hello = Mangarove가 연결되었어요. 새 챕터가 이 채팅에 올라와요.
message-telegram-test = Mangarove가 여기로 연락할 수 있어요. 새 챕터가 이 채팅에 올라와요.
# The first line of a message about new chapters.
message-telegram-heading = 새 챕터
# Many new chapters of one title. $first and $last are links to the first and last of them.
message-telegram-chapters = { $count }화, { $first }부터 { $last }까지
# When the message is full. $link is a link named as message-telegram-updates.
message-telegram-more-titles = 외 작품 { $count }개: { $link }
message-telegram-updates = 업데이트
message-telegram-private = { $count ->
   *[other] 비공개 카테고리에 새 챕터 { $count }화
}
# A chapter that was to be downloaded first, and did not download.
message-not-saved = { $chapter } (저장 안 됨)

## Notifications on devices, and webhooks

message-new-chapters-count = { $count ->
   *[other] 새 챕터 { $count }화
}
# The title of a notification when the app does not know what is new.
message-push-new-chapters = 새 챕터
message-push-test = 이 기기에서 알림이 작동해요.
# New chapters of titles that are only counted.
message-push-private = 비공개 카테고리
# The names of titles with news, such as "A, B and C".
message-push-and = { $titles }, { $last }
# "A, B, C and 2 more".
message-push-and-more = { $titles } 외 { $count }개

## Webhooks

# Events, as Settings lists them and as the title of a notification through ntfy.
message-event-new-chapters = 새 챕터
message-event-download-failed = 다운로드 실패
message-event-downloads-finished = 다운로드 완료
message-event-check-finished = 새 챕터 확인 완료
message-event-failing = 작품이나 소스가 계속 실패함
message-event-read-to-end = 작품을 끝까지 읽음
message-event-test = 테스트
# The title of a notification through ntfy. $event is one of the events above.
message-webhook-ntfy-title = Mangarove: { $event }
# The first line of a call.
message-event-test-summary = Mangarove가 이 주소에 연결할 수 있어요.
message-event-check-done = { $titles ->
   *[other] 새 챕터 확인이 끝났어요: 작품 { $titles }개, 확인 실패 { $failed }개
}
message-event-titles-failing = 확인하지 못한 작품
message-event-downloads-failed = { $count ->
    [1] 다운로드 하나가 실패했어요
   *[other] 다운로드 { $count }개가 실패했어요
}
# A title with some of its new chapters.
message-webhook-title = { $title }: { $chapters }
message-webhook-title-more = { $title }: { $chapters } 외 { $count }개
message-webhook-private = 비공개 카테고리에 { $count }개

## Sources

# $why is the source's own error, as it gives it.
message-source-failing = { $source } 소스가 계속 실패해요: { $why }
message-source-no-answer = { $seconds }초 안에 응답 없음

## Room for downloads, shown under Downloads

# $free is a size such as "1.2 GB".
message-disk-full = 디스크가 거의 찼어요. 남은 공간: { $free }.
message-limit-reached = Mangarove가 다운로드할 수 있는 최대 { $limit }화에 도달했어요.

## Komga and Kavita, shown under Settings, Automation. $server is Komga or Kavita.

message-scanner-no-answer = { $server }이(가) 응답하지 않았어요: { $why }
message-scanner-key-refused = { $server }이(가) API 키를 받아들이지 않았어요
message-scanner-status = { $server }이(가) 상태 { $status }(으)로 응답했어요
message-scanner-unexpected = { $server }이(가) 예상과 다르게 응답했어요
message-scanner-unexpected-because = { $server }이(가) 예상과 다르게 응답했어요: { $why }
message-scanner-no-library = { $server }에 그 이름의 라이브러리가 없어요
