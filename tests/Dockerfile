# The browsers and Playwright, for tests/run.sh.
FROM mcr.microsoft.com/playwright/python:v1.66.1-resolute
RUN pip install --no-cache-dir playwright==1.66.1
# axe-core, the accessibility rule engine that test_axe.py runs in each page: one script, pinned by
# version and by the checksum of npm's package (MPL-2.0). Only in this test image, never in the app.
ARG AXE_VERSION=4.14.1
ARG AXE_SHA256=e6b0ce02b84d892e2e33e403485e7f3d6c29e2be6df65daf44d89ba564139745
RUN curl -fsSL -o /tmp/axe.tgz "https://registry.npmjs.org/axe-core/-/axe-core-${AXE_VERSION}.tgz" \
 && echo "${AXE_SHA256}  /tmp/axe.tgz" | sha256sum -c - \
 && mkdir -p /opt/axe && tar xzf /tmp/axe.tgz -C /opt/axe --strip-components=1 package/axe.min.js package/LICENSE \
 && rm /tmp/axe.tgz
