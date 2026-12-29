"""The download queue (pause, order, try again) and what Suwayomi checks for new chapters."""
from common import *

OTHER = 8  # a second title with unread chapters


def order(g):
    return g.evaluate("[...document.querySelectorAll('.queue-row')].map(r => +r.dataset.id)")


def changed(g, name):
    """Waits until the stand-in saw this change, and returns its last one."""
    until(g, lambda: changes(name), 5)
    return changes(name)[-1]["variables"] if changes(name) else None


def test(browser):
    g = browser.page()
    g.goto(APP + "/downloads")
    g.evaluate("send('/api/downloads', { op: 'stop' })")  # paused, so the queue stays put
    until(g, lambda: changes("stopDownloader"))
    for title in (MIXED, OTHER):
        g.goto(APP + f"/m/{title}?order=old&by=source&f=")
        tool(g, "button[data-download-next='5']")
        g.click("button[data-download-next='5']")
        g.wait_for_url("**/downloads")
    rows = order(g)
    ok("the queue is grouped by title", g.locator("#queue section").count() == 2 and len(rows) >= 7, len(rows))
    ok("the menu counts what waits", f"{len(rows)}" in g.inner_text("aside a[href$='/downloads']"), g.inner_text("aside a[href$='/downloads']"))
    ok("a paused queue says so, with Go on", "Paused" in g.inner_text("#queue") and g.locator("[data-queue=start]").count() == 1)
    shot(g, "downloads-queue")

    ok("one line for each title, its chapters on request", g.locator(".queue-row:visible").count() == 0)
    for n in range(2):
        g.locator("[data-queue=chapters]").nth(n).click()
    ok("which stay open while the list follows the queue", g.locator(".queue-row:visible").count() == len(rows))
    g.wait_for_timeout(2500)
    ok("also after it was fetched again", g.locator(".queue-row:visible").count() == len(rows))

    first = rows[0]
    g.locator(f".queue-row[data-id='{first}'] [data-queue=down]").click()
    g.wait_for_function(f"document.querySelectorAll('.queue-row')[1]?.dataset.id === '{first}'")
    ok("Later moves a chapter down one place", changed(g, "reorderChapterDownload") == {"id": first, "to": 1})
    g.locator("#queue section").nth(1).locator("[data-queue=first]").click()
    g.wait_for_function(f"document.querySelector('#queue section').dataset.manga === '{OTHER}'")
    ok("First puts a whole title in front", True)
    rows = order(g)
    g.locator(f".queue-row[data-id='{rows[-1]}']").drag_to(g.locator(f".queue-row[data-id='{rows[0]}']"))
    g.wait_for_function(f"document.querySelector('.queue-row').dataset.id === '{rows[-1]}'", timeout=5000)
    ok("a chapter can be dragged to another place", changed(g, "reorderChapterDownload") == {"id": rows[-1], "to": 0})

    # A chapter queued elsewhere shows up while the page is open
    g.evaluate(f"send('/api/chapters', {{ ids: [{MIXED * 10000 + 60}], action: 'download' }})")
    g.wait_for_function(f"!!document.querySelector('.queue-row[data-id=\"{MIXED * 10000 + 60}\"]')", timeout=6000)
    ok("the queue follows changes made elsewhere", True)

    # Failed downloads
    failing = order(g)[0]
    mock("/__control", {"fail_downloads": [failing]})
    g.click("[data-queue=start]")
    g.wait_for_function("document.querySelector('#queue').innerText.includes('failed after 3 tries')", timeout=10000)
    ok("a failed download says so, with its tries", g.locator(f".queue-row[data-id='{failing}'] [data-queue=retry]").count() == 1)
    mock("/__control", {"fail_downloads": []})
    g.locator(f".queue-row[data-id='{failing}'] [data-queue=retry]").click()
    until(g, lambda: changes("enqueueChapterDownloads") and failing in changes("enqueueChapterDownloads")[-1]["variables"]["ids"], 5)
    ok("Try again puts it back in the queue", failing in changes("dequeueChapterDownloads")[-1]["variables"]["ids"])
    g.click("[data-queue=stop]")
    g.locator("#queue section").first.locator("[data-queue=cancel_title]").click()
    until(g, lambda: changes("dequeueChapterDownloads") and len(changes("dequeueChapterDownloads")[-1]["variables"]["ids"]) > 1, 5)
    ok("Cancel all takes a whole title out", True)
    g.click("[data-queue=clear]")
    agree(g)
    g.wait_for_function("document.querySelector('#queue').innerText.includes('Nothing is waiting')", timeout=6000)
    ok("Clear empties the queue", changes("clearDownloader"))

    # New chapters downloaded by Suwayomi, per category
    g.check("#auto-download")
    ok("Suwayomi can download new chapters by itself", changed(g, "setSettings")["s"]["autoDownloadNewChapters"] is True)
    g.select_option(f"select[data-include=download][data-category='{READING}']", "INCLUDE")
    ok("always for one category", changed(g, "updateCategory") == {"id": READING, "p": {"includeInDownload": "INCLUDE"}})

    # What is checked for new chapters
    g.goto(APP + "/updates")
    toggle = g.locator("main a:has-text('Unread only')")
    ok("Updates opens on what is unread", toggle.get_attribute("aria-current") == "true" and g.locator(".upd").count() > 0 and g.locator(".upd[data-read]").count() == 0)
    toggle.click()
    g.wait_for_url("**/updates?unread=0")
    ok("and shows read chapters too on request", toggle.get_attribute("aria-current") is None and g.locator(".upd").count() > 0)
    toggle.click()
    g.wait_for_url("**/updates")
    g.click("[data-open=what-is-checked]")
    g.select_option("#what-is-checked select[data-rule=globalUpdateInterval]", "24")
    # An earlier change of settings is in the log already, so wait for this very one.
    setting = lambda name: changes("setSettings")[-1]["variables"]["s"].get(name)
    until(g, lambda: setting("globalUpdateInterval") == 24, 5)
    ok("how often to check", setting("globalUpdateInterval") == 24)
    g.uncheck("#what-is-checked [data-rule=excludeNotStarted]")
    until(g, lambda: setting("excludeNotStarted") is False, 5)
    ok("which titles to leave out", setting("excludeNotStarted") is False)
    g.select_option(f"select[data-include=update][data-category='{FINISHED}']", "EXCLUDE")
    ok("never check a category", changed(g, "updateCategory") == {"id": FINISHED, "p": {"includeInUpdate": "EXCLUDE"}})
    g.click(f"[data-check-category='{FINISHED}']")
    ok("check one category now", changed(g, "updateLibrary") == {"c": [FINISHED]})
    g.wait_for_timeout(2500)  # the stand-in's check takes two seconds, then the page loads again
    g.goto(APP + "/updates")
    g.click("[data-open=what-is-checked]")
    skipped = g.inner_text("#what-is-checked")
    ok("why titles were left out", "in finished, which is never checked" in skipped.lower(), skipped[-300:])
    ok("a check of one category leaves the others alone", "Reading" not in skipped.split("Left out of the last check")[-1])


run(test)
