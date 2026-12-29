"""Shared by the browser tests: the browser, checks, and the made-up data's titles.

Each test file runs on its own: tests/run.sh resets the Suwayomi stand-in and restarts the app
before it, and passes the addresses in the environment."""
import re, json, os, sys, time, urllib.request
from playwright.sync_api import sync_playwright

BASE = os.environ.get("BASE", "")                           # the path the app runs under (BASE_PATH), if any
APP_ROOT = os.environ.get("APP", "http://127.0.0.1:18280")  # Mangarove under test
APP = APP_ROOT + BASE
MOCK = os.environ.get("MOCK", "http://127.0.0.1:18295")    # the Suwayomi stand-in
PROXY_ROOT = os.environ.get("PROXY", "http://127.0.0.1:18290")  # a proxy in front of the app that can fail on purpose
PROXY, PROXY_PORT = PROXY_ROOT + BASE, PROXY_ROOT.rsplit(":", 1)[1]
BROWSER = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("BROWSER", "chromium")
SHOTS = os.environ.get("SHOTS", "")                        # a folder: also save screenshots there

# Titles of tests/mock_suwayomi.py with a role, and their chapters (title * 10000 + number).
LONG_STRIP, MIXED, BIG, MANY_TAGS, NO_TAGS, SPARE, DUPLICATE_NUMBERS, BORDERED = 1, 2, 3, 4, 5, 6, 7, 8
NOT_IN_LIBRARY = 41
LIBRARY_SIZE = 40
WEEKLY = 11  # comes out every week, the last chapter a week ago
READING, FINISHED, LATER = 1, 2, 3

results = []


def ok(name, condition, extra=""):
    results.append(bool(condition))
    print(" ", "PASS" if condition else "FAIL", name, "" if extra == "" else extra, flush=True)


def finish():
    print("ALL PASS" if results and all(results) else f"{results.count(False)} FAILED")
    sys.exit(0 if results and all(results) else 1)


def mock(path, body=None):
    """Talks to the stand-in: /__control, /__extensions, /__log."""
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(MOCK + path, data, {"Content-Type": "application/json"}, method="POST" if data is not None else "GET")
    return json.load(urllib.request.urlopen(request, timeout=10))


def changes(name=None):
    """What was changed in the stand-in, optionally only one kind of change."""
    return [entry for entry in mock("/__log") if name is None or entry["name"] == name]


class Browser:
    def __init__(self, playwright):
        options = {"args": ["--no-sandbox"]} if BROWSER == "chromium" else {}
        self.browser = getattr(playwright, BROWSER).launch(**options)
        self.errors = []

    def page(self, width=1280, height=900, workers="block", hints=False, csp=False):
        # bypass_csp lets wait_for_function evaluate its text; the pages themselves never need it.
        # With csp=True the page's own rules apply, as in a real browser (test_csp checks them).
        context = self.browser.new_context(viewport={"width": width, "height": height}, service_workers=workers, bypass_csp=not csp)
        page = context.new_page()
        if not hints:  # the reader's first-time hints would cover what tests tap
            page.add_init_script("try { localStorage.setItem('reader-hints', 'seen') } catch {}")
        page.on("pageerror", lambda e: self.errors.append(str(e)[:200]))
        page.on("dialog", lambda d: d.accept())
        return page

    def close(self):
        ok("no script errors", not self.errors, self.errors[:3])
        self.browser.close()


def run(test):
    """Runs test(browser) and prints the verdict."""
    with sync_playwright() as playwright:
        browser = Browser(playwright)
        try:
            test(browser)
        finally:
            browser.close()
    finish()


def reader_ready(page):
    page.wait_for_function("document.getElementById('count')?.textContent.includes('/')")


def at(path):
    """A path in the app as the pages write it: under BASE, when it runs under one."""
    return BASE + path


def own(path):
    """A path from a page, without BASE, to compare with the app's own paths."""
    return path[len(BASE):] if BASE and isinstance(path, str) and path.startswith(BASE + "/") else path


def unfold(page):
    """Open every part of Settings, which start folded."""
    page.evaluate("document.querySelectorAll('main, details.settings-section').forEach(d => { d.removeAttribute('data-part'); d.removeAttribute('data-current'); d.open = true; })")


def opened(page):
    return page.evaluate("[...document.querySelectorAll('dialog[open]')].map(d => d.id).join()")


def cookie(page, name):
    return page.evaluate(f"(document.cookie.match(/mangarove_{name}=([^;]*)/) || [])[1] || ''")


def shot(page, name):
    if SHOTS:
        page.screenshot(path=os.path.join(SHOTS, f"{name}-{BROWSER}.png"))


def until(page, check, limit=10.0):
    end = time.time() + limit
    while not check() and time.time() < end:
        page.wait_for_timeout(50)
    return check()


def pick_theme(page, theme):
    """A theme, from its preview in Settings."""
    page.locator(f"[data-card={theme}] label").click()


def select_do(page, what):
    """Something for the titles or chapters chosen: from the bar, or from the menu with the rest."""
    button = page.locator(f"[data-select={what}]")
    if not button.is_visible():
        page.click("[data-open=selection-more]")
    button.click()


def tool(page, selector):
    """A tool of the chapter list, from the menu it is in."""
    page.click("[data-open=chapters-download]" if "download-next" in selector else "[data-open=chapters-more]")
    page.locator(selector).wait_for()


def choose(page, row, choice, panel="filters"):
    """Opens the filters (or panel="order") unless they are, and takes a choice in a row."""
    if not page.locator(f"#{panel}[open]").count():
        page.click(f"[data-open={panel}]")
    page.locator(f"#{panel} [role=group][aria-label='{row}'] a", has_text=re.compile(rf"^{choice}\b")).first.click()


def switch(page, key, value):
    """The same for a filter kept on the device, and closes the panel."""
    if not page.locator("#filters[open]").count():
        page.click("[data-open=filters]")
    page.locator(f"[data-switch={key}] label:has(input[value={value}])").click()
    page.keyboard.press("Escape")


def agree(page, text=None):
    """Says yes in the site's own question (web/nav.js), typing `text` first when it asks for some."""
    page.wait_for_selector("#ask[open]")
    if text is not None:
        page.fill("#ask-field", text)
    page.click("#ask-yes")
