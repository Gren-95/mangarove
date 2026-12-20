#!/bin/sh
# Makes every icon size, the README wordmarks and the social preview from assets/logo/mangarove.svg.
# It draws them in the Chromium of the test image (tests/Dockerfile), so it needs only Docker.
set -e
root=$(cd "$(dirname "$0")/../.." && pwd)
docker image inspect mangarove-tests >/dev/null 2>&1 || docker build -q -t mangarove-tests -f "$root/tests/Dockerfile" "$root/tests" >/dev/null
docker run --rm -v "$root":/src -w /src mangarove-tests python3 -I assets/logo/make-icons.py
