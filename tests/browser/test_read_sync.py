"""Chapters read in Mangarove marked read in Komga and Kavita, against stand-ins: off by default,
found by their files (a group first in the name, characters a file name cannot hold), chapters
without a file left out, one that a server does not show yet waiting for its scan, and nothing
lost while the servers are down. The test app has both set (tests/run.sh)."""
from common import *

SEND = "([url, body]) => fetch((document.documentElement.dataset.base || '') + url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
CONFIG = {"ahead": 0, "clean": False, "notify": False, "categories": [], "quiet": False, "quiet_from": "", "quiet_to": "",
          "source_checks": 1, "private_names": False, "download_new": False, "download_new_most": 10, "limit": 0, "at_limit": "stop"}
ODD_NAME = 12
TEAM_TIDE, NIGHT_OWLS, NOT_DOWNLOADED, ALSO_NIGHT_OWLS = MIXED * 10000 + 56, MIXED * 10000 + 49, MIXED * 10000 + 50, MIXED * 10000 + 63
ODD_FIRST = ODD_NAME * 10000 + 1
# Whether a chapter shows as downloaded on its title's page.
DOWNLOADED = "id => fetch((document.documentElement.dataset.base || '') + '/m/%d').then(r => r.text()).then(t => new DOMParser().parseFromString(t, 'text/html').querySelector(`li.chapter[data-id='${id}']`)?.hasAttribute('data-saved') ?? false)" % ODD_NAME


def read_there():
    return mock("/__others")["read"]


def has(chapter):
    marked = read_there()
    return ["komga", chapter] in marked and ["kavita", chapter] in marked


def wait_for(check, limit=20.0):
    end = time.time() + limit
    while time.time() < end and not check():
        time.sleep(0.5)
    return check()


def status(g):
    g.goto(APP + "/settings")
    return g.text_content("#read-sync") or ""


def test(browser):
    g = browser.page()
    g.goto(APP + "/settings#automation")
    ok("the choice shows with Komga and Kavita set, off by default",
       g.locator("input[name=read_sync][value='']").is_checked() and g.locator("#read-sync").count() == 0)
    # What both servers know of: the chapters downloaded so far.
    unfold(g)
    with g.expect_navigation():
        g.click("#scan-now")
    g.evaluate(SEND, ["/api/chapters", {"ids": [NIGHT_OWLS], "action": "read"}])
    time.sleep(4)
    ok("while off, nothing is marked read there", read_there() == [], read_there())

    ok("it can be switched on", g.evaluate(SEND, ["/api/automation", CONFIG | {"read_sync": True}]) == 204)
    text = status(g)
    ok("Settings shows it on, with nothing sent yet", g.locator("input[name=read_sync][value='1']").is_checked() and text.count("nothing sent yet") == 2, text)

    # Read in the reader, and marked read from the list: found by file, the group first in its name
    g.evaluate(SEND, ["/api/progress", {"id": TEAM_TIDE, "page": 4, "read": True}])
    g.evaluate(SEND, ["/api/chapters", {"ids": [NOT_DOWNLOADED], "action": "read"}])
    ok("a chapter finished in the reader is marked read in Komga and in Kavita", wait_for(lambda: has(TEAM_TIDE)), read_there())
    time.sleep(3)
    ok("one without a file is left out", not any(c == NOT_DOWNLOADED for _, c in read_there()), read_there())
    ok("and each only once", len(read_there()) == 2, read_there())
    text = status(g)
    ok("Settings says when, and that nothing waits", text.count("last sent just now") == 2 and "wait" not in text, text)

    # Downloaded but not scanned there yet: it waits, then goes after the scan
    mock("/__others", {"frozen": True})
    g.evaluate(SEND, ["/api/chapters", {"ids": [ODD_FIRST], "action": "download"}])
    ok("a new chapter downloads", wait_for(lambda: g.evaluate(DOWNLOADED, ODD_FIRST)))
    time.sleep(3)
    g.evaluate(SEND, ["/api/chapters", {"ids": [ODD_FIRST], "action": "read"}])
    time.sleep(4)
    text = status(g)
    ok("one a server does not show yet waits for its scan", text.count("1 chapter waits") == 2 and not has(ODD_FIRST), text)
    mock("/__others", {"frozen": False})
    unfold(g)
    with g.expect_navigation():
        g.click("#scan-now")
    ok("after the scan it is found, though its title needs characters a file name cannot hold", wait_for(lambda: has(ODD_FIRST)), read_there())

    # Down: kept, and sent once they answer
    mock("/__others", {"down": True})
    g.evaluate(SEND, ["/api/chapters", {"ids": [ALSO_NIGHT_OWLS], "action": "read"}])
    time.sleep(4)
    text = status(g)
    ok("while the servers are down it waits, and Settings says why",
       "Komga answered with status 503" in text and "Kavita answered with status 503" in text and g.locator("#read-sync [role=alert]").count() == 2, text)
    mock("/__others", {"down": False})
    ok("nothing is lost: it is sent once they answer", wait_for(lambda: has(ALSO_NIGHT_OWLS)), read_there())
    text = status(g)
    ok("and nothing waits any more", "wait" not in text and "503" not in text, text)

    ok("it can be switched off", g.evaluate(SEND, ["/api/automation", CONFIG]) == 204)


if __name__ == "__main__":
    run(test)
