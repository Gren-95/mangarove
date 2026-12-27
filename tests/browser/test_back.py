"""The way back out of the reader: always to the page it was opened from."""
from common import *


def into_reader(g, way):
    """Library, then the page `way` in the menu, then a chapter from it."""
    g.goto(APP + "/")
    g.goto(APP + way)
    g.locator("main a[href*='/r/']:visible").first.click()
    g.wait_for_url("**/r/*")
    reader_ready(g)


def back(g, taps=1):
    with g.expect_navigation():
        g.evaluate("n => { const a = document.querySelector('#top a[data-back]'); for (let i = 0; i < n; i++) a.click() }", taps)
    g.wait_for_timeout(600)  # time for a step too many
    return own(g.url.removeprefix(APP))


def test(browser):
    g = browser.page(390, 844)
    for way in ("/updates", "/updates?unread=0", "/history", f"/m/{MIXED}"):
        into_reader(g, way)
        at_first = back(g)
        ok(f"back from the reader leads to {way}", at_first == way, at_first)
        into_reader(g, way)
        at_last = back(g, 3)
        ok(f"tapped more than once it still leads to {way}", at_last == way, at_last)

    into_reader(g, "/updates")
    first = g.url
    with g.expect_navigation():
        g.evaluate("location.replace([...document.querySelectorAll('#toc a')].map(a => a.href).find(h => h !== location.href))")
    reader_ready(g)
    ok("after another chapter too", g.url != first and back(g) == "/updates", g.url)

    # Opened again without the browser knowing from where, as after signing in.
    into_reader(g, "/updates")
    g.goto(g.url)
    ok("the stand-in for signing in: no page before this one", g.evaluate("document.referrer") == "")
    reader_ready(g)
    ok("back still leads to Updates", back(g) == "/updates", g.url)

    # And from a page come back to, the next chapter opens and closes the same.
    g.locator("main a[href*='/r/']:visible").first.click()
    g.wait_for_url("**/r/*")
    reader_ready(g)
    ok("a second time as well", back(g) == "/updates", g.url)

    g = browser.page(390, 844)
    g.goto(APP + f"/r/{MIXED * 10000 + 3}")
    reader_ready(g)
    ok("opened from nowhere, it leads to its title", back(g) == f"/m/{MIXED}", g.url)


run(test)
