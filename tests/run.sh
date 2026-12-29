#!/bin/bash
# Browser tests in Chromium and Firefox, against a Suwayomi stand-in with made-up data, so they
# never touch a real library. Needs Docker and Linux (the containers share the host network).
#
#   bash tests/run.sh               every test, in Chromium
#   BROWSERS="chromium firefox" bash tests/run.sh   in Firefox too, for a bug that may be one browser's
#   bash tests/run.sh test_reader   one file of tests/browser
#   SHOTS=1 bash tests/run.sh       also save screenshots in tests/shots
#   bash tests/run.sh screenshots   make the pictures in docs/screenshots again (Chromium only)
#   BASE_PATH=/manga bash tests/run.sh   the same, with Mangarove under a path
#   LANES=4 bash tests/run.sh       tests at once in each browser (default 3), each lane with its own
#                                   stand-in and apps; shared out by how long each took last time
set -u
cd "$(dirname "$0")/.."
root=$PWD
if [ $# -gt 0 ]; then tests=("$@"); else tests=($(cd tests/browser && ls test_*.py | sed 's/\.py$//')); fi
echo "building the app and the test image..."
# The quick build: no link-time optimisation and no unit tests in the image (they run on their own).
docker build -q --build-arg PROFILE=quick --build-arg UNIT_TESTS=0 -t mangarove:quick . >/dev/null || exit 1
docker build -q -t mangarove-tests -f tests/Dockerfile tests >/dev/null || exit 1
# The built-in login, for test_login: a hash made by the app's own command.
auth_hash=$(printf 'open sesame\n' | docker run --rm -i mangarove:quick mangarove --hash-password) || exit 1
out=$(mktemp -d)
shots=""; [ -n "${SHOTS:-}" ] && { mkdir -p tests/shots; shots=/t/shots; }
mkdir -p docs/screenshots
cleanup() { docker rm -f $(docker ps -aq --filter label=mangarove-tests) >/dev/null 2>&1; }
trap cleanup EXIT
cleanup

# The apps start with the setup walkthrough gone through, so it does not cover every page;
# test_setup brings it back. (999: done whatever version of it there is.)
seeded=(--entrypoint sh mangarove:quick -c 'printf %s "{\"version\":1,\"config\":{\"setup\":999}}" > /data/automation.json && exec mangarove')

wait_for() { for _ in $(seq 100); do curl -sf -o /dev/null "$1" && return 0; sleep 0.1; done; echo "no answer from $1"; return 1; }

# One set per lane, on its own ports, so all of them run at the same time without meeting.
suite() {
  local browser=$1 n=$2 lane=$1-$2
  shift 2
  local mine=("$@")
  local app=$((18280 + n)) mock=$((18300 + n)) proxy=$((18320 + n)) auth=$((18340 + n)) oidc=$((18360 + n))
  docker run -d --label mangarove-tests --name "mt-mock-$lane" --network host -v "$root/tests":/t:ro \
    mangarove-tests python3 /t/mock_suwayomi.py $mock >/dev/null
  docker run -d --label mangarove-tests --name "mt-app-$lane" --network host --memory 512m --read-only --tmpfs /data:uid=3000 --tmpfs /downloads:size=16m \
    -e LISTEN=127.0.0.1:$app -e SUWAYOMI_URL=http://127.0.0.1:$mock -e PUBLIC_URL=https://new.example/ \
    -e TELEGRAM_API=http://127.0.0.1:$mock/telegram -e ANILIST_API=http://127.0.0.1:$mock/anilist -e MANGAUPDATES_API=http://127.0.0.1:$mock/mangaupdates \
    -e KOMGA_URL=http://127.0.0.1:$mock/komga -e KOMGA_API_KEY=komga-key -e KAVITA_URL=http://127.0.0.1:$mock/kavita -e KAVITA_API_KEY=kavita-key \
    -e KAVITA_LIBRARIES=Manga -e SCAN_CHECK_EVERY=2 -e TRACK_RETRY_EVERY=2 -e DOWNLOADS_DIR=/downloads \
    -e PUSH_ENDPOINTS=http://127.0.0.1:$mock/push/ -e NEW_CHAPTERS_EVERY=2 -e CHECK_STUCK_AFTER=2 -e BASE_PATH="${BASE_PATH:-}" "${seeded[@]}" >/dev/null
  # The same app with a login, for test_login.
  docker run -d --label mangarove-tests --name "mt-auth-$lane" --network host --memory 512m --read-only --tmpfs /data:uid=3000 \
    -e LISTEN=127.0.0.1:$auth -e SUWAYOMI_URL=http://127.0.0.1:$mock -e AUTH_USER=reader -e "AUTH_PASSWORD_HASH=$auth_hash" \
    -e BASE_PATH="${BASE_PATH:-}" "${seeded[@]}" >/dev/null
  # And with signing in through the stand-in identity provider, for test_oidc.
  docker run -d --label mangarove-tests --name "mt-oidc-$lane" --network host --memory 512m --read-only --tmpfs /data:uid=3000 \
    -e LISTEN=127.0.0.1:$oidc -e SUWAYOMI_URL=http://127.0.0.1:$mock -e PUBLIC_URL="http://127.0.0.1:$oidc${BASE_PATH:-}" \
    -e OIDC_ISSUER=http://127.0.0.1:$mock/oidc -e OIDC_CLIENT_ID=mangarove -e OIDC_CLIENT_SECRET=client-secret \
    -e OIDC_ALLOWED_GROUPS=readers -e OIDC_PROVIDER_NAME="Test ID" -e BASE_PATH="${BASE_PATH:-}" "${seeded[@]}" >/dev/null
  docker run -d --label mangarove-tests --name "mt-run-$lane" --network host --ipc host --memory 1500m -v "$root/tests":/t -v "$root/docs/screenshots":/screenshots \
    -e PYTHONDONTWRITEBYTECODE=1 -e BASE="${BASE_PATH:-}" -e APP=http://127.0.0.1:$app -e AUTH_APP=http://127.0.0.1:$auth -e OIDC_APP=http://127.0.0.1:$oidc -e MOCK=http://127.0.0.1:$mock -e PROXY=http://127.0.0.1:$proxy -e SHOTS=$shots \
    mangarove-tests sleep infinity >/dev/null
  wait_for http://127.0.0.1:$mock/__log || return
  wait_for http://127.0.0.1:$auth/healthz || return
  wait_for http://127.0.0.1:$oidc/healthz || return
  for test in "${mine[@]}"; do
    # Every file starts from the same data, with an app that remembers nothing.
    curl -sf -X POST -d '{}' http://127.0.0.1:$mock/__reset >/dev/null
    docker restart -t 1 "mt-app-$lane" >/dev/null
    wait_for http://127.0.0.1:$app/healthz || return
    # Something in the downloads folder, for the sizes shown; the restart emptied it.
    docker exec -u 0 "mt-app-$lane" sh -c 'mkdir -p "/downloads/mangas/Harbor Comics (EN)/Ember Station" && head -c 3145728 /dev/zero > "/downloads/mangas/Harbor Comics (EN)/Ember Station/Chapter 7.cbz" && chmod -R a+rX /downloads'
    local start=$SECONDS
    docker exec "mt-run-$lane" timeout 300 python3 -W ignore "/t/browser/$test.py" "$browser" >"$out/$test-$browser.log" 2>&1
    local verdict
    verdict=$(tail -1 "$out/$test-$browser.log" | grep -E "ALL PASS|FAILED")
    printf '%-9s %-16s %3ss  %s\n' "$browser" "$test" $((SECONDS - start)) "${verdict:-CRASHED}"
    echo "$test $((SECONDS - start))" >>"$out/timings"
    grep FAIL "$out/$test-$browser.log" | sed 's/^/            /'
    [ -n "$verdict" ] || tail -5 "$out/$test-$browser.log" | sed 's/^/            /'
  done
}

# Longest first, each to the lane with the least so far, by the times of the last run
# (tests/.timings, not kept in git); a test not timed yet counts as 10 s.
lanes=${LANES:-3}
read -ra browsers <<<"${BROWSERS:-chromium}"
timings=tests/.timings
[ -f "$timings" ] || : >"$timings"
plan=$(for test in "${tests[@]}"; do echo "$test $(awk -v t="$test" '$1 == t { print $2 }' "$timings" | tail -1)"; done |
  awk '{ print $1, ($2 == "" ? 10 : $2) }' | sort -k2,2nr |
  awk -v lanes="$lanes" '{ best = 0; for (i = 1; i < lanes; i++) if (load[i] < load[best]) best = i; load[best] += $2; print best, $1 }')
lane_tests() { echo "$plan" | awk -v l="$1" '$1 == l { print $2 }'; }

start=$SECONDS
if [ "${tests[*]}" = screenshots ]; then
  suite chromium 0 screenshots & wait
else
  for l in $(seq 0 $((lanes - 1))); do
    mapfile -t mine < <(lane_tests "$l")
    [ ${#mine[@]} -gt 0 ] || continue
    for b in "${!browsers[@]}"; do suite "${browsers[$b]}" $((b * lanes + l)) "${mine[@]}" & done
  done
  wait
fi
echo "done in $((SECONDS - start))s; logs in $out"
# This run's times for the next one: the slower browser's, for each test that ran.
if [ -s "$out/timings" ]; then
  { awk '{ if ($2 > t[$1]) t[$1] = $2 } END { for (k in t) print k, t[k] }' "$out/timings"
    awk 'NR == FNR { ran[$1] = 1; next } !($1 in ran)' "$out/timings" "$timings"; } | sort >"$timings.new" && mv "$timings.new" "$timings"
fi
! grep -lqE "FAILED|Traceback" "$out"/*.log
