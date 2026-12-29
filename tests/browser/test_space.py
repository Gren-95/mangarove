"""Room for downloads: Mangarove stops downloading by itself on a nearly full disk and says so,
the server's space is shown, and the device keeps to a limit and can remove what was read.
The app under test has a downloads disk of 16 MB, which counts as nearly full."""
from common import *

SEND = "([url, body]) => fetch(url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
CONFIG = {"ahead": 3, "clean": False, "notify": False, "categories": [], "quiet": False, "quiet_from": "", "quiet_to": "",
          "source_checks": 1, "private_names": False, "download_new": True, "download_new_most": 10, "limit": 100, "at_limit": "oldest"}
A, B, C = (SPARE * 10000 + n for n in (1, 2, 3))
KEPT = "JSON.parse(localStorage.getItem('on-device') || '{}')"


def test(browser):
    g = browser.page(workers="allow")
    g.goto(APP + "/settings#automation")
    ok("the new choices are saved", g.evaluate(SEND, ["/api/automation", CONFIG]) == 204)
    ok("a limit that is not offered is refused", g.evaluate(SEND, ["/api/automation", CONFIG | {"limit": 7}]) == 400)
    g.reload()
    ok("and shown under Automation", g.is_checked("input[name='download_new'][value='1']") and (g.input_value("select[name=limit]") == "100")
       and g.is_checked("input[name='at_limit'][value='oldest']"))

    # Reading asks for the next chapters, but the disk is nearly full
    before = len(changes("enqueueChapterDownloads")) + len(changes("enqueueChapterDownload"))
    ok("reading is saved", g.evaluate(SEND, ["/api/progress", {"id": MIXED * 10000 + 31, "page": 0, "read": True}]) in (200, 204))
    g.wait_for_timeout(1500)
    after = len(changes("enqueueChapterDownloads")) + len(changes("enqueueChapterDownload"))
    ok("nothing is downloaded by itself on a nearly full disk", after == before, (before, after))
    g.goto(APP + "/downloads")
    ok("the Downloads page says why", "disk is nearly full" in g.inner_text("#held"))
    space = g.inner_text("#space")
    ok("and shows the disk and Mangarove's own share", "of 100 at most" in space and "free of 16 MB" in space and "nearly full" in space, space)
    ok("and what the downloads take", g.inner_text("#space-used") == "3 MB" and "3 MB" in g.inner_text("#stored li"), space)

    # The device: a limit, then making room, then removing what was read
    g.goto(APP + "/offline")
    g.wait_for_function("navigator.serviceWorker.ready.then(() => true)")
    g.reload()
    g.wait_for_function("navigator.serviceWorker.controller !== null", timeout=15000)
    g.select_option("#device-limit", str(250 << 20))
    rules = g.evaluate("JSON.parse(localStorage.getItem('device-rules'))")
    ok("the device limit is kept in this browser", rules["limit"] == 250 << 20 and rules["full"] == "stop", rules)
    g.evaluate("localStorage.setItem('device-rules', JSON.stringify({limit: 1, full: 'stop', dropRead: false}))")
    g.evaluate(f"keepChapters(['{A}', '{B}'])")
    g.wait_for_function(f"'{A}' in {KEPT}", timeout=60000)
    g.wait_for_function("document.getElementById('toast').textContent.includes('limit for this device')")
    ok("at the limit the device stops and says so", list(g.evaluate(KEPT)) == [str(A)], g.evaluate(KEPT))
    g.evaluate(f"onDevice.edit((all) => {{ all['{A}'].isRead = true; }})")
    g.evaluate("localStorage.setItem('device-rules', JSON.stringify({limit: 1, full: 'oldest', dropRead: false}))")
    g.evaluate(f"keepChapters(['{B}'])")
    g.wait_for_function(f"'{B}' in {KEPT}", timeout=60000)
    ok("or removes the oldest read chapter to make room", list(g.evaluate(KEPT)) == [str(B)], g.evaluate(KEPT))
    g.goto(APP + "/offline")
    heading = g.inner_text("#device-list h2")
    ok("the device shows the space of each title", " · " in heading and ("KB" in heading or "MB" in heading), heading)
    ok("and in all", "kept" in g.inner_text("#device-space"))

    g.check("#device-drop-read")
    g.evaluate("localStorage.setItem('device-rules', JSON.stringify({...JSON.parse(localStorage.getItem('device-rules')), limit: 0}))")
    g.evaluate(f"saveProgress({{id: {B}, page: 4, read: true}})")
    g.wait_for_function(f"!('{B}' in {KEPT})")
    ok("a chapter read to the end is removed from the device, when chosen", True)
    g.evaluate(SEND, ["/api/automation", CONFIG | {"ahead": 0, "download_new": False, "limit": 0, "at_limit": "stop"}])


run(test)
