#!/bin/bash
# Browser tests in Chromium and Firefox, against a Suwayomi stand-in with made-up data, so they
# never touch a real library. Needs Docker and Linux (the containers share the host network).
#
#   bash tests/run.sh               every test
#   bash tests/run.sh test_reader   one file of tests/browser
#   SHOTS=1 bash tests/run.sh       also save screenshots in tests/shots
#   bash tests/run.sh screenshots   make the pictures in docs/screenshots again (Chromium only)
#   BASE_PATH=/manga bash tests/run.sh   the same, with Mangarove under a path
set -u
cd "$(dirname "$0")/.."
root=$PWD
if [ $# -gt 0 ]; then tests=("$@"); else tests=($(cd tests/browser && ls test_*.py | sed 's/\.py$//')); fi
echo "building the app and the test image..."
docker build -q -t mangarove:test . >/dev/null || exit 1
docker build -q -t mangarove-tests -f tests/Dockerfile tests >/dev/null || exit 1
# The built-in login, for test_login: a hash made by the app's own command.
auth_hash=$(printf 'open sesame\n' | docker run --rm -i mangarove:test mangarove --hash-password) || exit 1
out=$(mktemp -d)
shots=""; [ -n "${SHOTS:-}" ] && { mkdir -p tests/shots; shots=/t/shots; }
mkdir -p docs/screenshots
cleanup() { docker rm -f $(docker ps -aq --filter label=mangarove-tests) >/dev/null 2>&1; }
trap cleanup EXIT
cleanup

wait_for() { for _ in $(seq 100); do curl -sf -o /dev/null "$1" && return 0; sleep 0.1; done; echo "no answer from $1"; return 1; }

# One set per browser, on its own ports, so both run at the same time without meeting.
suite() {
  local browser=$1 n=$2
  local mock=$((18295 + n)) app=$((18280 + n)) proxy=$((18290 + n)) auth=$((18300 + n)) oidc=$((18305 + n))
  docker run -d --label mangarove-tests --name "mt-mock-$browser" --network host -v "$root/tests":/t:ro \
    mangarove-tests python3 /t/mock_suwayomi.py $mock >/dev/null
  docker run -d --label mangarove-tests --name "mt-app-$browser" --network host --memory 512m --read-only --tmpfs /data:uid=3000 --tmpfs /downloads:size=16m \
    -e LISTEN=127.0.0.1:$app -e SUWAYOMI_URL=http://127.0.0.1:$mock -e PUBLIC_URL=https://new.example/ \
    -e TELEGRAM_API=http://127.0.0.1:$mock/telegram -e ANILIST_API=http://127.0.0.1:$mock/anilist -e MANGAUPDATES_API=http://127.0.0.1:$mock/mangaupdates \
    -e KOMGA_URL=http://127.0.0.1:$mock/komga -e KOMGA_API_KEY=komga-key -e KAVITA_URL=http://127.0.0.1:$mock/kavita -e KAVITA_API_KEY=kavita-key \
    -e KAVITA_LIBRARIES=Manga -e SCAN_CHECK_EVERY=2 -e TRACK_RETRY_EVERY=2 -e DOWNLOADS_DIR=/downloads \
    -e PUSH_ENDPOINTS=http://127.0.0.1:$mock/push/ -e NEW_CHAPTERS_EVERY=2 -e BASE_PATH="${BASE_PATH:-}" mangarove:test >/dev/null
  # The same app with a login, for test_login.
  docker run -d --label mangarove-tests --name "mt-auth-$browser" --network host --memory 512m --read-only --tmpfs /data:uid=3000 \
    -e LISTEN=127.0.0.1:$auth -e SUWAYOMI_URL=http://127.0.0.1:$mock -e AUTH_USER=reader -e "AUTH_PASSWORD_HASH=$auth_hash" \
    -e BASE_PATH="${BASE_PATH:-}" mangarove:test >/dev/null
  # And with signing in through the stand-in identity provider, for test_oidc.
  docker run -d --label mangarove-tests --name "mt-oidc-$browser" --network host --memory 512m --read-only --tmpfs /data:uid=3000 \
    -e LISTEN=127.0.0.1:$oidc -e SUWAYOMI_URL=http://127.0.0.1:$mock -e PUBLIC_URL="http://127.0.0.1:$oidc${BASE_PATH:-}" \
    -e OIDC_ISSUER=http://127.0.0.1:$mock/oidc -e OIDC_CLIENT_ID=mangarove -e OIDC_CLIENT_SECRET=client-secret \
    -e OIDC_ALLOWED_GROUPS=readers -e OIDC_PROVIDER_NAME="Test ID" -e BASE_PATH="${BASE_PATH:-}" mangarove:test >/dev/null
  docker run -d --label mangarove-tests --name "mt-run-$browser" --network host --ipc host --memory 1500m -v "$root/tests":/t -v "$root/docs/screenshots":/screenshots \
    -e PYTHONDONTWRITEBYTECODE=1 -e BASE="${BASE_PATH:-}" -e APP=http://127.0.0.1:$app -e AUTH_APP=http://127.0.0.1:$auth -e OIDC_APP=http://127.0.0.1:$oidc -e MOCK=http://127.0.0.1:$mock -e PROXY=http://127.0.0.1:$proxy -e SHOTS=$shots \
    mangarove-tests sleep infinity >/dev/null
  wait_for http://127.0.0.1:$mock/__log || return
  wait_for http://127.0.0.1:$auth/healthz || return
  wait_for http://127.0.0.1:$oidc/healthz || return
  for test in "${tests[@]}"; do
    # Every file starts from the same data, with an app that remembers nothing.
    curl -sf -X POST -d '{}' http://127.0.0.1:$mock/__reset >/dev/null
    docker restart -t 1 "mt-app-$browser" >/dev/null
    wait_for http://127.0.0.1:$app/healthz || return
    local start=$SECONDS
    docker exec "mt-run-$browser" timeout 300 python3 -W ignore "/t/browser/$test.py" "$browser" >"$out/$test-$browser.log" 2>&1
    local verdict
    verdict=$(tail -1 "$out/$test-$browser.log" | grep -E "ALL PASS|FAILED")
    printf '%-9s %-16s %3ss  %s\n' "$browser" "$test" $((SECONDS - start)) "${verdict:-CRASHED}"
    grep FAIL "$out/$test-$browser.log" | sed 's/^/            /'
    [ -n "$verdict" ] || tail -5 "$out/$test-$browser.log" | sed 's/^/            /'
  done
}

start=$SECONDS
if [ "${tests[*]}" = screenshots ]; then suite chromium 0 & wait; else suite chromium 0 & suite firefox 1 & wait; fi
echo "done in $((SECONDS - start))s; logs in $out"
! grep -lqE "FAILED|Traceback" "$out"/*.log
