# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = 자동화
automation-intro = 서버에 저장되어 모든 기기에 적용돼요. 서버가 알아서 하는 일이에요.
# The two choices of many settings here.
automation-off = 끔
automation-on = 켬
# Opens the longer explanation under a setting.
automation-more = 자세히 보기

## Downloads

automation-downloads = 다운로드
automation-ahead = 읽는 동안 다음 챕터를 미리 다운로드
automation-ahead-help = 서재에 있는 작품에 적용돼요.
automation-clean = 읽은 뒤 그 챕터 삭제
automation-keep = 보관
automation-delete = 삭제
automation-clean-help = 직접 다운로드했거나 북마크한 챕터는 삭제되지 않아요.
automation-download-new = 새 챕터를 알리기 전에 다운로드
automation-download-new-help = 새 챕터 항목에서 고른 카테고리, 또는 서재 전체의 새 챕터예요. 메시지는 최대 30분까지 다운로드를 기다린 뒤, 저장되지 않은 챕터를 알려 줘요. 읽은 뒤 삭제 설정은 이 챕터에도 적용돼요.
automation-new-most = 확인할 때마다 작품당 새 챕터 최대 개수
automation-new-most-help = 방금 옮긴 작품이 챕터 수백 개를 다운로드하지 않도록 해요.
automation-limit = Mangarove가 직접 다운로드해 보관하는 최대 챕터 수
automation-no-limit = 제한 없음
automation-at-limit = 한도에 도달하면
automation-at-limit-stop = 멈추고 알리기
automation-at-limit-oldest = 가장 오래된 읽은 챕터 삭제
automation-at-limit-help = Mangarove가 직접 다운로드한 챕터만 세고 삭제해요. 디스크를 확인할 수 있으면(DOWNLOADS_DIR) 디스크가 거의 찼을 때는 어떤 경우에도 멈춰요.

## Chapters

automation-chapters = 챕터
automation-notes = 챕터 사이의 공지 제외
automation-notes-only = 공지만
automation-notes-all = 모두
automation-notes-help = 45.5화나 0화 같은 챕터는 휴재, 연기, 예고 같은 공지인 경우가 많아요. 다음 챕터가 나오거나 작품이 완결되면 안 읽음으로 세지 않고, 이어서 읽을 때 건너뛰어요. 공지만을 고르면 짧은 챕터와 공지라고 이름 붙은 챕터만 제외하고 외전은 남겨요. 읽음으로 표시되지는 않으며, 작품마다 남겨 둘 수 있어요.

## Sources

automation-sources = 소스
automation-source-checks = 각 소스가 아직 응답하는지 확인
# How often sources are asked.
automation-every-hours = { $count ->
    [1] 매시간
   *[other] { $count }시간마다
}
automation-daily = 매일
automation-source-checks-help = 한 번에 소스 하나씩, 인기 목록의 첫 페이지를 요청해요. 결과는 각 소스 옆에 점으로 표시돼요.

## Other sites

automation-other-sites = 다른 사이트
automation-anilist = AniList의 작품 정보 더 보기
automation-anilist-help = AniList의 점수, 리뷰, 포럼 글을 보여 주고, AniList에 연결된 작품은 다른 이름, 세부 정보, 관련 작품도 보여 줘요. 다른 이름은 다른 소스에서 작품을 찾거나 서재에 두 번 들어간 작품을 찾는 데도 도움이 돼요. 작품을 처음 찾아볼 때는 제목이 다른 회사인 AniList로 전송되고, 그 뒤로는 AniList 번호만 전송돼요. 계정은 필요 없어요.
automation-mangaupdates = MangaUpdates의 최신 챕터와 그룹
automation-mangaupdates-help = 작품 페이지에 MangaUpdates가 아는 최신 챕터를 보여 줘서 소스가 뒤처졌는지, 어떤 그룹이 번역하는지 알 수 있어요. 작품을 처음 찾아볼 때는 제목이 다른 회사인 MangaUpdates로 전송되고, 그 뒤로는 며칠마다 MangaUpdates 번호만 전송돼요. 계정은 필요 없어요.

## Komga and Kavita

automation-scanners = Komga 및 Kavita
automation-scan-after = 다운로드 후 스캔
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = Komga나 Kavita가 Suwayomi의 다운로드도 읽는다면, 챕터를 다운로드하거나 삭제하자마자 Mangarove가 스캔을 요청할 수 있어요. 서버에서 설정하세요: { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = 다음 다운로드 후 스캔해요.
# $ago is a time such as "3 min ago".
automation-scan-last = 마지막 스캔 요청: { $ago }.
automation-scan-now = 지금 스캔
automation-read-sync = 그곳에서도 챕터를 읽음으로 표시
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = 아직 보낸 것이 없어요.
automation-read-sync-last = 마지막 전송: { $ago }.
automation-read-sync-waiting = { $count ->
   *[other] { $count }화가 대기 중이에요.
}
automation-read-sync-help = Mangarove에서 읽은 챕터는 Komga와 Kavita에서도 읽음으로 표시돼요. 파일로 챕터를 찾기 때문에 CBZ로 다운로드한 챕터만 해당돼요. 서버에 아직 보이지 않는 챕터는 다음 스캔까지 최대 일주일 기다리며, 서버가 꺼져 있어도 잃어버리는 것은 없어요. Komga나 Kavita에서 읽어도 Mangarove는 바뀌지 않아요.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = 방금
automation-ago-minutes = { $count }분 전
automation-ago-hours = { $count }시간 전
automation-ago-days = { $count }일 전

## New chapters: messages and notifications

automation-new-chapters = 새 챕터
automation-notify = 새 챕터 알림 받기
automation-notify-help = 아래에서 켠 기기의 알림으로, 그리고 연결되어 있으면 Telegram으로 알려요. 챕터를 실제로 열 수 있게 되면 확인당 메시지 하나를 보내요.
automation-categories = 이 카테고리만
automation-categories-help = 아무것도 체크하지 않으면 서재 전체를 알려요.
automation-quiet = 방해 금지
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = 시작
automation-quiet-to = 종료
automation-quiet-help = 메시지는 그때까지 기다렸다가, 그동안 나온 챕터를 메시지 하나로 보내요. 시간은 서버 기준이에요.
automation-private = 비공개 카테고리
automation-private-count = 개수만
automation-private-names = 작품 이름 표시
automation-private-help = 이름이 없으면 메시지에 "비공개 카테고리에 새 챕터 1화"라고 표시돼요.
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = 메시지 언어
automation-language-default = 기본값 (English)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (미완성)
automation-language-help = 기기에서 언어를 가져올 수 없는 Telegram, 기기 알림, 웹훅에 쓰여요.

## Notifications on this device

automation-push = 이 기기의 알림
automation-push-no-key = 서버가 알림용 키를 만들지 못했어요. 이유는 서버 로그에 있어요.
automation-push-looking = 확인하는 중…
automation-push-switch-on = 켜기
automation-push-test = 테스트 알림 보내기
automation-push-help = 위에서 설정한 새 챕터를 Mangarove가 닫혀 있을 때도 알려요. iPhone이나 iPad에서는 먼저 Mangarove를 홈 화면에 추가하세요. 알림은 브라우저 제조사(Google, Mozilla, Apple, Microsoft)의 푸시 서비스를 거치지만 작품 이름은 담기지 않아요. 알림이 오면 앱이 Mangarove에 새 소식을 물어봐요.
automation-push-devices = 기기
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , { $day }부터
automation-push-some-time = 얼마 전
automation-push-remove = 삭제
automation-push-remove-label = { $device } 삭제
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $system }의 { $browser }
automation-push-device-unknown = 브라우저
automation-push-unknown = 이 브라우저의 푸시 서비스는 Mangarove가 모르는 서비스예요
automation-push-not-on = 이 기기는 켜져 있지 않아요

## Telegram

automation-telegram-refused = Telegram이 마지막 메시지를 영구적으로 거부했어요: { $why }. 봇이 차단되었거나 토큰이 바뀌었을 수 있어요.
automation-telegram-test = 테스트 메시지 보내기
automation-telegram-unset = 새 챕터 메시지를 받으려면 서버에서 TELEGRAM_BOT_TOKEN과 TELEGRAM_CHAT_ID를 설정하세요.
automation-telegram-server = 서버에서 TELEGRAM_BOT_TOKEN과 TELEGRAM_CHAT_ID로 설정되어 있어서 여기서 바꿀 수 없어요.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = 연결됨: { $bot }이(가) { $chat }에게 메시지를 보내요.
automation-telegram-token-end = …{ $end }(으)로 끝나는 토큰
automation-telegram-disconnect = 연결 해제
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = 봇 만들기: Telegram에서 { $botfather }을(를) 열고 { $command }을(를) 보낸 다음, 이름과 bot으로 끝나는 사용자 이름을 정하세요. 토큰을 답장으로 보내 줘요.
automation-telegram-step-token = 여기에 토큰을 붙여 넣으세요. 토큰은 서버에 남고, 마지막 네 글자만 표시돼요.
automation-telegram-token-label = 봇 토큰
automation-telegram-check = 확인
# $open is a button that opens the bot.
automation-telegram-step-start = 봇을 열고 시작을 누르세요: { $open }
automation-telegram-open = @{ $bot } 열기
automation-telegram-group = 그룹에서 쓰려면 봇을 그룹에 추가하고 그곳에 { $code }을(를) 보내세요. 코드는 10분 동안 한 번만 쓸 수 있어요.
automation-telegram-waiting = 시작을 누르기를 기다리는 중…
automation-telegram-chat-example = 채팅 ID (예: 123456789)
automation-telegram-chat-label = 채팅 ID
automation-telegram-connect = 연결
# Why a bot could not be connected.
automation-telegram-on-server = Telegram이 서버에서 설정되어 있어요
automation-telegram-not-token = 봇 토큰처럼 보이지 않아요. 토큰에는 123456:ABC-DEF… 처럼 콜론이 들어 있어요.
automation-telegram-token-refused = Telegram이 이 토큰을 받아들이지 않았어요. @BotFather에서 다시 복사하세요.
automation-telegram-webhook = 이 봇은 메시지를 다른 프로그램(웹훅)으로 넘기기 때문에 Mangarove가 코드를 볼 수 없어요. 대신 채팅 ID를 입력하세요.
automation-telegram-other-reader = 다른 프로그램이 이 봇의 메시지를 읽고 있어서 Mangarove가 코드를 볼 수 없어요. 대신 채팅 ID를 입력하세요.
automation-telegram-expired = 코드가 만료되었어요. 다시 시작하세요.
automation-telegram-not-chat = 채팅 ID는 123456789나 -1001234567890 같은 숫자이거나, @mychannel 같은 채널 이름이에요
automation-telegram-token-first = 먼저 봇 토큰을 붙여 넣으세요
# $why is Telegram's answer.
automation-telegram-no-welcome = 환영 메시지가 도착하지 않았어요: { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = 내 채팅

## Webhooks

automation-webhooks = 웹훅
automation-webhooks-intro = 무슨 일이 생기면 Mangarove가 이 주소들을 호출해요. Home Assistant, ntfy, Discord, n8n 등에 쓸 수 있어요. 각 호출은 웹훅의 비밀 키로 서명되며, 확인 방법은 Mangarove 저장소의 docs/automation.md에 있어요. 비공개 카테고리의 작품은 메시지와 마찬가지로 개수만 알려요.
automation-webhook-test = 테스트
automation-webhook-copy-title = 호출에 서명하는 비밀 키 복사
automation-webhook-copy = 비밀 키 복사
automation-webhook-remove-label = 웹훅 삭제
automation-webhook-remove = 삭제
automation-webhook-local = 이 컴퓨터나 내 네트워크에 있는 주소예요. 의도한 주소가 맞는지 확인하세요.
automation-webhook-switch-on = 켜기
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = { $since }부터 실패하고 있어요. 몇 번 더 시도하고, 3일이 지나면 꺼져요.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $mon } { $day }일 { $time } UTC
automation-webhook-address = 주소
# The kind of message a webhook gets.
automation-webhook-form = 폼
automation-webhook-json = JSON (Home Assistant, n8n 등)
# Which events call the webhook.
automation-webhook-when = 호출 시점
automation-webhook-categories = 이 카테고리의 작품만
automation-webhook-categories-help = 아무것도 체크하지 않으면 서재 전체예요.
automation-webhook-add = 웹훅 추가
automation-webhook-choose-event = 이벤트를 하나 이상 고르세요
automation-webhook-most = 웹훅은 최대 { $count }개
automation-webhook-none = 그런 웹훅이 없어요
automation-webhook-not-address = http:// 또는 https://로 시작하는 주소를 쓰세요
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = 3일 동안 실패해서 꺼졌어요: { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = 10초 안에 응답 없음
automation-webhook-redirect = { $status }: 다른 주소로의 리디렉션을 따라가지 않았어요
automation-webhook-status = 수신자가 { $status }(으)로 응답했어요

## Scripts on the Automation settings

js-automation-failed = 실패했어요. 다시 시도하세요.
js-automation-saved = 저장됨
js-automation-sent-telegram = 보냈어요. Telegram을 확인하세요.
js-automation-push-ios = iPhone이나 iPad에서는 Mangarove를 홈 화면에 추가한 뒤, 그곳에서 알림을 켜세요.
js-automation-push-none = 이 브라우저는 알림을 받을 수 없어요.
js-automation-push-blocked = 이 사이트의 알림이 차단되어 있어요. 브라우저의 사이트 설정에서 알림을 허용한 뒤 돌아오세요.
js-automation-push-switch-off = 끄기
js-automation-push-switch-on = 켜기
js-automation-push-on = 이 기기에서 켜짐.
js-automation-push-off = 이 기기에서 꺼짐.
# $why is what went wrong.
js-automation-failed-because = 실패했어요: { $why }
js-automation-push-sent = 보냈어요. 곧 나타날 거예요.
# On the button after copying a secret.
js-automation-copied = 복사됨
js-automation-webhook-remove = 이 웹훅을 삭제할까요?
js-automation-webhook-remove-yes = 삭제
js-automation-webhook-sent = 보냈어요. 수신자가 응답했어요.
js-automation-webhook-failed = 도착하지 않았어요: { $why }
js-automation-telegram-stop = Telegram으로 메시지 보내기를 멈출까요? 봇 자체는 그대로 남아요.
js-automation-telegram-stop-yes = 멈추기

## Favourites

automation-favourites-heading = 즐겨찾기
automation-favourites = 즐겨찾기
automation-favourites-help = 가장 좋아하는 작품에 별표를 달아요. 서재에 전용 줄과 필터가 생기고, 전용 페이지도 생겨요. 작품은 원래 카테고리에 그대로 있어요.
automation-favourite-ahead = 즐겨찾기 작품에서 미리 다운로드할 챕터 수
automation-favourite-ahead-same = 다른 작품과 같게
automation-favourite-ahead-help = 즐겨찾기에는 위의 숫자 대신 이 값을 써요. 가장 자주 보는 작품을 언제든 바로 읽을 수 있어요.
automation-favourites-only = 즐겨찾기만
automation-favourites-only-help = 메시지와 알림은 선택한 카테고리에 있는 즐겨찾기 작품의 새 챕터만 알려요.
