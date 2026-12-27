"""Maintenance: a backup is made and arrives as a download, never kept by the browser; a damaged
backup file is refused, and so is one too large; a restore asks first, and a cancelled one changes
nothing; clearing asks first; a newer Suwayomi is found; a title's new cover at its source comes
when asked for; titles that need attention; the last errors, without addresses or tokens."""
import gzip, json, os, tempfile, urllib.error, urllib.request
from common import *

ERROR_TITLE = 5  # fails in the last check (tests/mock_suwayomi.py "failed_check")
BROKEN_CHAPTER = MIXED * 10000 + 4

# A short fingerprint of what an address answers, fetched past every cache.
FINGERPRINT = """async (url) => {
    const bytes = new Uint8Array(await (await fetch(url, {cache: 'no-store'})).arrayBuffer());
    return bytes.reduce((h, b) => (h * 31 + b) >>> 0, bytes.length);
}"""


def too_large():
    """Sends 65 MB, more than a backup may be, straight to the server (a browser tab would need
    the memory twice). The answer, or None when the server cut the upload off."""
    request = urllib.request.Request(APP + "/api/maintenance/check", b"\0" * (65 << 20), {"x-mangarove": "1", "content-type": "application/octet-stream"})
    try:
        return urllib.request.urlopen(request, timeout=30).status
    except urllib.error.HTTPError as error:
        return error.code
    except OSError:
        return None


def test(browser):
    g = browser.page()
    folder = tempfile.mkdtemp()

    # Reached from Settings
    g.goto(APP + "/settings")
    unfold(g)
    g.click("#maintenance-link")
    g.wait_for_url("**/maintenance")
    ok("Settings leads to Maintenance", g.inner_text("h1") == "Maintenance")
    ok("each part starts folded", g.locator(".settings-section[open]").count() == 0 and g.locator(".settings-section").count() == 6)
    unfold(g)
    ok("it says a backup can hold sign-ins", "sign-ins to trackers" in g.inner_text("#backup"))

    # A backup, without trackers
    g.click("#backup details summary")
    g.uncheck("[data-flag=includeTracking]")
    with g.expect_download() as download:
        g.click("#backup-make")
    file = download.value
    saved = os.path.join(folder, "backup.tachibk")
    file.save_as(saved)
    content = json.loads(gzip.decompress(open(saved, "rb").read()))
    ok("the backup arrives as a download, with Suwayomi's name for it", file.suggested_filename.startswith("suwayomi_") and file.suggested_filename.endswith(".tachibk"), file.suggested_filename)
    ok("what goes in was chosen: no trackers, the rest", content["flags"]["includeTracking"] is False and content["flags"]["includeManga"] is True and content["flags"]["includeChapters"] is True, content["flags"])
    until(g, lambda: "Backup made" in g.inner_text("#backup-state"))
    ok("and the page says it is made", "Backup made" in g.inner_text("#backup-state"), g.inner_text("#backup-state"))
    headers = g.evaluate("""async () => {
        const own = await fetch('/api/maintenance/backup', {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: '{"includeManga": true, "includeCategories": true, "includeChapters": true, "includeTracking": true, "includeHistory": true, "includeClientData": true, "includeServerSettings": true}'});
        const other = await fetch('/api/maintenance/backup', {method: 'POST', headers: {'content-type': 'application/json'}, body: '{}'});
        return [own.headers.get('cache-control'), own.headers.get('content-disposition'), other.status];
    }""")
    ok("the browser never keeps it", headers[0] == "no-store", headers)
    ok("it is sent only as a download, and only to a page of Mangarove itself", headers[1].startswith("attachment;") and headers[2] == 400, headers)

    # A damaged backup file
    damaged = os.path.join(folder, "damaged.tachibk")
    data = open(saved, "rb").read()
    open(damaged, "wb").write(data[: len(data) // 2])
    g.set_input_files("#backup-file", damaged)
    until(g, lambda: "not a backup" in g.inner_text("#backup-checked"))
    ok("a damaged backup is refused, in plain words", "not a backup Suwayomi can read" in g.inner_text("#backup-checked"), g.inner_text("#backup-checked"))
    ok("and cannot be restored", g.locator("#restore-start").is_hidden())
    ok("a file larger than the limit is refused", too_large() == 413)
    ok("nothing was restored", not changes("restoreBackup"))

    # A good one: checked first
    g.set_input_files("#backup-file", saved)
    until(g, lambda: "can read" in g.inner_text("#backup-checked"))
    ok("a good backup is checked, and says which sources are missing", "can read" in g.inner_text("#backup-checked") and "Old Source" in g.inner_text("#backup-checked"), g.inner_text("#backup-checked"))

    # A restore that is cancelled
    g.click("#restore-start")
    ok("restoring asks first, and says what is lost", g.locator("#restore-dialog").is_visible() and "cannot be undone" in g.inner_text("#restore-dialog") and "replace" in g.inner_text("#restore-dialog"))
    g.click("#restore-cancel")
    g.wait_for_timeout(500)
    ok("a cancelled restore changes nothing", not changes("restoreBackup") and g.locator("#restore-dialog").is_hidden())

    # And one that goes ahead
    g.click("#restore-start")
    g.click("#restore-confirm")
    until(g, lambda: "restored" in g.inner_text("#restore-state"), 15)
    restores = changes("restoreBackup")
    ok("a confirmed restore sends the file to Suwayomi, as a file", len(restores) == 1 and restores[0]["variables"]["b"]["size"] == len(data), restores)
    ok("and follows it to the end", g.inner_text("#restore-state") == "The backup is restored.", g.inner_text("#restore-state"))

    # Clearing
    g.click("[data-clear=images]")
    agree(g)
    until(g, lambda: "cleared" in g.inner_text("#clear-state"))
    ok("cached images are cleared", len(changes("clearCachedImages")) == 1 and "Cached images" in g.inner_text("#clear-state"))
    g.click("[data-clear=browser]")
    agree(g)
    until(g, lambda: "built-in browser" in g.inner_text("#clear-state"))
    ok("and the cookies and cache of the built-in browser", len(changes("clearCookiesAndCache")) == 1)
    ok("both say first what is lost", "Downloaded chapters" in g.get_attribute("[data-clear=images]", "data-confirm") and "forgotten" in g.get_attribute("[data-clear=browser]", "data-confirm"))

    # The version
    ok("the version of Suwayomi shows", "v2.1.1867" in g.inner_text("#server-version"), g.inner_text("#server-version"))
    g.click("[data-check-version]")
    until(g, lambda: "newer" in g.inner_text("#version-state"))
    ok("a newer one on the same channel is found", "v2.1.1900" in g.inner_text("#version-state") and "1950" not in g.inner_text("#version-state"), g.inner_text("#version-state"))

    # A new cover
    before = g.evaluate(FINGERPRINT, f"/cover/{MIXED}")
    mock("/__control", {"new_covers": [MIXED]})
    ok("a new cover at the source does not show by itself", g.evaluate(FINGERPRINT, f"/cover/{MIXED}?again") == before)
    g.goto(APP + f"/m/{MIXED}")
    g.click("#tab-other")
    g.click("[data-new-cover]")
    until(g, lambda: changes("fetchManga") and g.evaluate("document.getElementById('toast').textContent"))
    ok("New cover asks the source for the title's details", [e["variables"]["id"] for e in changes("fetchManga")] == [MIXED])
    ok("and the cover is new", g.evaluate(FINGERPRINT, f"/cover/{MIXED}?after") != before)
    ok("on the page too", "?v=" in (g.get_attribute(".cover img", "src") or ""), g.get_attribute(".cover img", "src"))

    # Titles that need attention, and the last errors
    mock("/__control", {"failed_check": [ERROR_TITLE], "fail_pages": {str(BROKEN_CHAPTER): "HTTP error 403 for url (https://cdn.example.com/p/1.jpg?token=abc123) from 10.0.0.9:4567"}})
    g.goto(APP + f"/r/{BROKEN_CHAPTER}", wait_until="domcontentloaded")
    g.goto(APP + "/maintenance")
    unfold(g)
    row = g.locator(f"#troubled li[data-id='{ERROR_TITLE}']")
    ok("a title that failed in the last check needs attention", row.count() == 1 and "failed in the last check" in row.inner_text(), g.inner_text("#attention"))
    ok("with Move and Refresh next to it", row.locator(f"a[href$='/m/{ERROR_TITLE}/move']").count() == 1 and row.locator("button[data-manga-do=refresh]").count() == 1)
    g.click("#errors details summary")
    errors = g.inner_text("#error-list")
    ok("the last errors are listed", "HTTP error 403" in errors, errors)
    ok("without addresses or tokens", "cdn.example.com" not in errors and "abc123" not in errors and "10.0.0.9" not in errors, errors)
    row.locator("button[data-manga-do=refresh]").click()
    until(g, lambda: changes("fetchMangaAndChapters"))
    ok("Refresh asks the source", [e["variables"]["id"] for e in changes("fetchMangaAndChapters")] == [ERROR_TITLE])

    # All covers again
    g.wait_for_timeout(500)  # the page reloads after Refresh
    g.goto(APP + "/maintenance")
    unfold(g)
    g.click("[data-covers-all]")
    agree(g)
    until(g, lambda: "again" in g.inner_text("#covers-space"))
    ok("all covers can be made again", "made again" in g.inner_text("#covers-space"))
    ok("and come back when seen", g.evaluate(f"fetch('/cover/{SPARE}', {{cache: 'no-store'}}).then(r => r.ok)"))

    phone = browser.page(390, 844)
    phone.goto(APP + "/maintenance")
    unfold(phone)
    if SHOTS:
        phone.screenshot(path=os.path.join(SHOTS, f"maintenance-{BROWSER}.png"), full_page=True)
    width = phone.evaluate("document.documentElement.scrollWidth")
    ok("on a phone nothing sticks out sideways", width <= 390, width)


run(test)
