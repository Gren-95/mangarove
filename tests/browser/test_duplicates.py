"""Titles in the library twice: found (same name, similar names, not when the authors differ),
hidden for good when they are not the same, compared side by side, and merged into the one kept
without anything read becoming unread. Adding a title that is there already says so."""
from common import *

SAME, SAME_TOO = 26, 38          # the same name and author (tests/mock_suwayomi.py TWICE)
NEAR, NEAR_TOO = 27, 39          # the second adds "(Official)"
OTHER_WORK, OTHER_AUTHOR = 29, 37  # the same name by someone else: not a duplicate
COPY_OF_TEN = 60                 # in another source, not in the library


def facts(g, title):
    """The facts of one column of the comparison, by name."""
    return g.evaluate("""(id) => Object.fromEntries([...document.querySelectorAll(`[data-title="${id}"] .compare-facts dt`)]
        .map(dt => [dt.textContent, dt.nextElementSibling.textContent]))""", title)


def test(browser):
    g = browser.page()
    g.goto(APP + "/?sort=title")
    ok("the library says some titles may be there twice", "2 titles may be in your library twice" in g.inner_text("#duplicates-note"), g.inner_text("#duplicates-note"))
    g.click("#duplicates-note a")
    groups = g.evaluate("[...document.querySelectorAll('#duplicates > li')].map(li => [li.dataset.group, li.querySelector('p').textContent])")
    ok("the same name comes first, similar names after, less certain", groups == [[f"{SAME}-{SAME_TOO}", "Same name"], [f"{NEAR}-{NEAR_TOO}", "Similar names, less certain"]], groups)
    ok("the same name by another author is a different work", f"/m/{OTHER_AUTHOR}" not in g.inner_html("#duplicates"))

    # Not the same: gone for good
    g.click(f"[data-dismiss='{NEAR}-{NEAR_TOO}']")
    g.wait_for_function("document.querySelectorAll('#duplicates > li').length === 1")
    meta = [e for e in changes("setGlobalMeta") if e["variables"]["k"] == "mangarove_not_duplicates"]
    ok("'Not the same' is kept in Suwayomi, for every device", meta and meta[-1]["variables"]["v"] == f"{NEAR}-{NEAR_TOO}", meta[-1:] if meta else meta)
    g.reload()
    ok("and the group stays hidden", g.locator("#duplicates > li").count() == 1)
    g.goto(APP + "/?sort=title")
    ok("the library counts one now", "One title may be" in g.inner_text("#duplicates-note"))

    # Compare
    g.goto(APP + "/duplicates")
    g.click("#duplicates > li a:has-text('Compare')")
    g.wait_for_url(f"**/duplicates/compare?ids={SAME},{SAME_TOO}")
    a, b = facts(g, SAME), facts(g, SAME_TOO)
    ok("side by side: source, status, author, chapters, newest, missing, read, bookmarked, downloaded",
       list(a) == ["Source", "Status", "Author", "Chapters", "Newest", "Missing", "Read", "Bookmarked", "Downloaded"] and a["Author"] == b["Author"], a)
    shared = min(int(a["Chapters"]), int(b["Chapters"]))
    links = g.evaluate("[...document.querySelectorAll('[data-open-chapter]')].map(a => a.getAttribute('href'))")
    links = [own(l) for l in links]
    ok("the same chapter opens from each, the newest both have", links == [f"/r/{SAME * 10000 + shared}", f"/r/{SAME_TOO * 10000 + shared}"], links)
    g.fill("#compare-chapter", "2")
    g.click("#compare-chapter ~ button")
    links = g.evaluate("[...document.querySelectorAll('[data-open-chapter]')].map(a => a.getAttribute('href'))")
    links = [own(l) for l in links]
    ok("or any chapter asked for", links == [f"/r/{SAME * 10000 + 2}", f"/r/{SAME_TOO * 10000 + 2}"], links)

    # Keep one: everything of the other is read, the kept one had some read already
    count_b = int(b["Chapters"])
    read_a = int(a["Read"])
    g.evaluate("""(ids) => fetch('/api/chapters', {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'},
        body: JSON.stringify({ids, action: 'read'})})""", [SAME_TOO * 10000 + n for n in range(1, count_b + 1)])
    g.goto(APP + f"/duplicates/compare?ids={SAME},{SAME_TOO}")
    g.click(f"[data-title='{SAME}'] a:has-text('Keep this one')")
    ok("before anything changes, it says what will", "Chapters to mark as read" in g.inner_text("#keep-plan") and "Nothing read becomes unread" in g.inner_text("#keep-plan"))
    before = len(mock("/__log"))
    g.click("button[data-keep]")
    g.wait_for_url(f"**/m/{SAME}")
    log = mock("/__log")[before:]
    unread = [e for e in log if e["name"] == "updateChapters" and e["variables"].get("p", {}).get("isRead") is False]
    marked = [i for e in log if e["name"] == "updateChapters" and e["variables"].get("p", {}).get("isRead") for i in e["variables"]["ids"]]
    left = [e["variables"]["id"] for e in log if e["name"] == "updateManga" and e["variables"].get("in") is False]
    ok("the other title leaves the library", left == [SAME_TOO], left)
    ok("nothing read becomes unread", not unread, unread)
    ok("read chapters come along, only those not read yet", all(i // 10000 == SAME and i % 10000 > read_a for i in marked) and len(marked) == max(0, min(int(a["Chapters"]), count_b) - read_a), (marked, read_a, count_b))
    g.goto(APP + "/duplicates")
    ok("and the group is gone", g.locator("#duplicates > li").count() == 0 and g.locator("#no-duplicates").is_visible())

    # Adding a title that is in the library already
    g.goto(APP + f"/m/{COPY_OF_TEN}")
    ok("a title about to be added says it seems to be there already", g.locator("#already-there a[href$='/m/10']").count() == 1)
    g.click("#already-there a:has-text('Compare')")
    ok("and compares them", g.locator(".compare-facts").count() == 2 and g.url.endswith(f"ids={COPY_OF_TEN},10"))
    g.goto(APP + f"/m/{NOT_IN_LIBRARY}")
    ok("a title that is not there says nothing", g.locator("#already-there").count() == 0)

    # Any titles, chosen in the library
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    g.click(f"#cards li[data-id='{MIXED}']")
    g.click(f"#cards li[data-id='{BIG}']")
    g.click("[data-select='compare']")
    g.wait_for_url("**/duplicates/compare**")
    ok("any titles chosen in the library can be compared", g.locator(".compare-facts").count() == 2)
    phone = browser.page(390, 844)
    phone.goto(APP + f"/duplicates/compare?ids={MIXED},{BIG}")
    width = phone.evaluate("document.documentElement.scrollWidth")
    ok("on a phone the columns come one under the other, nothing sideways", width <= 390, width)


run(test)
