"""Back in the reader leads to the title, and Back there to the page the reader was opened from."""
from common import *


def into_reader(g, way):
    """Library, then the page `way` in the menu, then a chapter from it."""
    g.goto(APP + "/")
    g.goto(APP + way)
    g.locator("main a[href*='/r/']:visible").first.click()
    g.wait_for_url("**/r/*")
    reader_ready(g)


def back(g, taps=1, where="#top"):
    with g.expect_navigation():
        g.evaluate("([where, n]) => { const a = document.querySelector(where + ' a[data-back]'); for (let i = 0; i < n; i++) a.click() }", [where, taps])
    g.wait_for_timeout(600)  # time for a step too many
    return own(g.url.removeprefix(APP))


def title_of(g):
    return own(g.locator("#top a[data-back]").get_attribute("href"))


def other_chapter(g):
    first = g.url
    with g.expect_navigation():
        g.evaluate("location.replace([...document.querySelectorAll('#toc a')].map(a => a.href).find(h => h !== location.href))")
    reader_ready(g)
    return g.url != first


def test(browser):
    g = browser.page(390, 844)
    for way in ("/updates", "/updates?unread=0", "/history"):
        for taps in (1, 3):
            into_reader(g, way)
            title = title_of(g)
            at_title = back(g, taps)
            ok(f"{taps} tap(s) on Back in the reader from {way}: its title", at_title == title, at_title)
            at_last = back(g, taps, "main")
            ok(f"and Back there: {way}", at_last == way, at_last)

    into_reader(g, "/updates")
    title = title_of(g)
    ok("after another chapter", other_chapter(g) and back(g) == title, g.url)
    g.reload()
    ok("the title loaded again still leads to Updates", back(g, 1, "main") == "/updates", g.url)

    # From the title itself: one title in the history, not two, and never the reader.
    way = f"/m/{MIXED}"
    into_reader(g, way)
    steps = g.evaluate("history.length")
    ok("opened from its title, back to it", other_chapter(g) and back(g, 3) == way, g.url)
    ok("without a step more in the history", g.evaluate("history.length") == steps)

    # From Updates, out to the title, into a chapter from there and out again.
    into_reader(g, "/updates")
    title = title_of(g)
    back(g)
    g.locator("main a[href*='/r/']:visible").first.click()
    g.wait_for_url("**/r/*")
    reader_ready(g)
    ok("a chapter opened from that title leads back to it", back(g) == title, g.url)
    ok("and then to Updates, not to a chapter", back(g, 1, "main") == "/updates", g.url)

    # The button after the last page of the latest chapter, also with a chapter left behind this one
    # in the history.
    for way, chapter_behind in (("/updates", False), (f"/m/{MIXED}", False), ("/updates", True), (f"/m/{MIXED}", True)):
        into_reader(g, way)
        title = title_of(g)
        latest = g.evaluate("document.querySelector('#toc a').href")
        with g.expect_navigation():
            g.evaluate("([to, push]) => push ? location.assign(to + '?again') : location.replace(to)", [latest, chapter_behind])
        reader_ready(g)
        for _ in range(200):
            if g.evaluate("!document.querySelector('#end').hidden && document.querySelector('#end a').getBoundingClientRect().bottom <= innerHeight"):
                break
            g.mouse.wheel(0, 3000)
            g.wait_for_timeout(50)
        g.locator("#end a").click()
        g.wait_for_url(f"**{title}", timeout=5000)
        g.wait_for_timeout(1000)
        behind = " with a chapter behind it" if chapter_behind else ""
        ok(f"the button at the end, from {way}{behind}: the title", own(g.url.removeprefix(APP)) == title, g.url)
        g.locator("main a[data-back]").first.click()
        g.wait_for_timeout(1500)
        ok("and Back there leads to no chapter", "/r/" not in g.url, g.url)

    # The browser's own step back, as a phone's gesture, still goes where the chapter was opened.
    into_reader(g, "/updates")
    g.go_back()
    ok("the browser's own Back leads to Updates", own(g.url.removeprefix(APP)) == "/updates", g.url)

    # Opened again without the browser knowing from where, as after signing in.
    into_reader(g, "/updates")
    title = title_of(g)
    g.goto(g.url)
    ok("the stand-in for signing in: no page before this one", g.evaluate("document.referrer") == "")
    reader_ready(g)
    ok("another chapter, then the title", other_chapter(g) and back(g) == title, g.url)
    ok("and Updates, not the chapter before signing in", back(g, 1, "main") == "/updates", g.url)

    g = browser.page(390, 844)
    g.goto(APP + f"/r/{MIXED * 10000 + 3}")
    reader_ready(g)
    ok("opened from nowhere, it leads to its title", back(g) == f"/m/{MIXED}", g.url)
    ok("and that to the library", back(g, 1, "main").split("?")[0] == "/", g.url)


run(test)
