"""Komga and Kavita asked to scan after downloads, against stand-ins: what Settings says, Scan
now, one scan for a batch of downloads and one after deleting, the libraries chosen, and a server
that is down. The test app has both set (tests/run.sh), Kavita for its "Manga" library only."""
from common import *

SEND = "([url, body]) => fetch((document.documentElement.dataset.base || '') + url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
ONE_BATCH = [["komga", "0A1"], ["komga", "0B2"], ["kavita", "1"]]


def scans():
    return mock("/__others")["scans"]


def part(g):
    g.goto(APP + "/settings#automation")
    return g.text_content("#scanners") or ""


def wait_for_scans(count, limit=30.0):
    end = time.time() + limit
    while time.time() < end and len(scans()) < count:
        time.sleep(0.5)
    return scans()


def test(browser):
    g = browser.page()
    text = part(g)
    ok("Settings names both, and the libraries chosen", "Komga" in text and "Kavita, Manga" in text and "scans after the next downloads" in text, text)
    ok("the API keys never show", "komga-key" not in g.content() and "kavita-key" not in g.content())
    ok("nothing is asked before anything changes", scans() == [])

    # Scan now
    unfold(g)
    with g.expect_navigation():
        g.click("#scan-now")
    ok("Scan now asks both: every Komga library, Kavita's Manga only", scans() == ONE_BATCH, scans())
    ok("and Settings says when", (g.text_content("#scanners") or "").count("last scan asked for just now") == 2, g.text_content("#scanners"))

    # Downloads: one scan for the batch, once the number holds still
    first = MIXED * 10000 + 60
    g.evaluate(SEND, ["/api/chapters", {"ids": [first, first + 1, first + 2], "action": "download"}])
    found = wait_for_scans(2 * len(ONE_BATCH))
    ok("after downloads, they are asked to scan by themselves", found[len(ONE_BATCH):] == ONE_BATCH, found)
    time.sleep(5)
    ok("once for the batch, not once a chapter", len(scans()) == 2 * len(ONE_BATCH), scans())

    # Deleting downloads changes the number too
    g.evaluate(SEND, ["/api/chapters", {"ids": [first], "action": "delete"}])
    found = wait_for_scans(3 * len(ONE_BATCH))
    ok("and after deleting", len(found) == 3 * len(ONE_BATCH), found)

    # Down
    mock("/__others", {"down": True})
    unfold(g)
    with g.expect_navigation():
        g.click("#scan-now")
    text = g.text_content("#scanners") or ""
    ok("a server that does not answer is named, with what it said", "Komga answered with status 503" in text and "Kavita answered with status 503" in text, text)
    ok("as an alert", g.locator("#scanners [role=alert]").count() == 2)
    mock("/__others", {"down": False})


if __name__ == "__main__":
    run(test)
