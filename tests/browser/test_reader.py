"""The reader: progress, the way out, the exact place, pages that fail, and scrolling by itself."""
from common import *

FIRST, SECOND, LAST = LONG_STRIP * 10000 + 1, LONG_STRIP * 10000 + 2, LONG_STRIP * 10000 + 3
PLACE = """(() => {
  const mid = innerHeight / 2;
  const part = [...document.querySelectorAll('.part')].filter(p => p.getBoundingClientRect().top <= mid).pop();
  const pages = [...part.querySelectorAll('.page')];
  const i = pages.findLastIndex(x => x.getBoundingClientRect().top <= mid);
  const r = pages[i].getBoundingClientRect();
  return [part.dataset.id, i, (mid - r.top) / r.height];
})()"""


def steady(g):
    """The place once pages stop loading and moving it."""
    last = None
    for _ in range(30):
        now = g.evaluate(PLACE)
        if last and now[:2] == last[:2] and abs(now[2] - last[2]) < 1e-4:
            return now
        last = now
        g.wait_for_timeout(300)
    return last


def past_first_page(g):
    g.mouse.move(640, 300)
    g.mouse.wheel(0, 300)  # a real gesture: only then is reading counted
    g.evaluate("scrollBy(0, document.querySelector('.part .page').getBoundingClientRect().height + 2000)")
    g.wait_for_function("document.getElementById('count').textContent.startsWith('2 ')")


def test(browser):
    g = browser.page(1280, 900)
    g.goto(APP + f"/r/{FIRST}")
    reader_ready(g)
    toc = g.evaluate("[...document.querySelectorAll('#toc a')].map(a => +a.getAttribute('href').split('/').pop())")
    ok("the chapter list in the reader is newest first", toc == [LAST, SECOND, FIRST], toc)
    ok("no progress bar unless chosen", not g.locator("#progress").is_visible())
    shot(g, "reader")

    # The next chapter joins on at the end, and the address follows the chapter being read
    g.mouse.move(640, 300)
    g.mouse.wheel(0, 300)
    g.evaluate("(() => { const p = document.querySelector('.part'); scrollTo(0, p.offsetTop + p.offsetHeight + 200) })()")
    g.wait_for_function(f"document.querySelectorAll('.part').length === 2 && location.pathname.endsWith('/r/{SECOND}')", timeout=15000)
    ok("the next chapter joins on, and the address follows", True)
    ok("a chapter scrolled past is marked read", any(e["variables"]["id"] == FIRST and e["variables"]["p"].get("isRead") for e in changes("updateChapter")))
    mock("/__reset", {})

    # Reading is saved, and the title shows it on the way back, at once
    g.goto(APP + f"/m/{LONG_STRIP}")
    made = g.evaluate("document.documentElement.dataset.made")
    g.click(f".chapter[data-id='{FIRST}'] a")
    reader_ready(g)
    past_first_page(g)
    g.keyboard.press("Escape")  # the bars hide while scrolling; Esc is the same back arrow
    g.wait_for_url(f"**/m/{LONG_STRIP}")
    g.wait_for_function(f"document.documentElement.dataset.made !== '{made}'")
    ok("going back shows the new progress without a refresh", "Stopped at page 2" in g.inner_text(f".chapter[data-id='{FIRST}']"))

    # A slow save: the back arrow waits for it, and the reader never reloads itself meanwhile
    mock("/__control", {"slow_writes": 0.8})
    loads = []
    g.on("request", lambda r: loads.append(r.url) if r.is_navigation_request() and "/r/" in r.url else None)
    g.click(f".chapter[data-id='{SECOND}'] a")
    reader_ready(g)
    past_first_page(g)
    g.keyboard.press("Escape")
    g.wait_for_url(f"**/m/{LONG_STRIP}")
    ok("the reader never reloads itself while saving", len(loads) == 1, loads)
    g.wait_for_function(f"document.querySelector('.chapter[data-id=\"{SECOND}\"]').textContent.includes('Stopped at page 2')", timeout=5000)
    ok("a slow save still shows on the title", True)
    mock("/__control", {"slow_writes": 0})
    g.go_back()  # forward into the reader is gone; the browser's own back leaves it
    g.goto(APP + f"/m/{LONG_STRIP}")

    # The end of the last chapter
    p = browser.page(390, 844)
    p.goto(APP + f"/r/{LAST}")
    reader_ready(p)
    p.wait_for_function("(() => { scrollTo(0, document.documentElement.scrollHeight); const e = document.getElementById('end'); return !e.hidden && e.getBoundingClientRect().bottom <= innerHeight + 2 })()")
    end = p.evaluate("(() => { const e = document.getElementById('end').getBoundingClientRect(); const b = document.querySelector('#end a').getBoundingClientRect(); return [e.height, innerHeight, b.height, document.getElementById('end-text').textContent] })()")
    ok("after the last chapter: half a screen, a big Back button, and why", end[0] >= end[1] / 2 - 1 and end[2] >= 44 and "finished this title" in end[3], end)
    shot(p, "reader-end")
    p.click("#end a")
    p.wait_for_url(f"**/m/{LONG_STRIP}")
    p.goto(APP + f"/r/{FIRST}")
    reader_ready(p)
    ok("no end area while a next chapter exists", p.locator("#end").is_hidden())

    # The exact place in a tall page, also at another width
    g.goto(APP + f"/r/{SECOND}")
    reader_ready(g)
    g.mouse.move(640, 450)
    g.mouse.wheel(0, 300)
    g.evaluate("scrollBy(0, 14000)")
    before = steady(g)
    g.wait_for_timeout(500)  # the place is written 400 ms after scrolling stops
    g.reload()
    reader_ready(g)
    after = steady(g)
    ok("a refresh comes back to the same place", before[:2] == after[:2] and abs(before[2] - after[2]) < 0.01, (before, after))
    g.set_viewport_size({"width": 700, "height": 900})
    g.reload()
    reader_ready(g)
    narrow = steady(g)
    ok("also at another width", before[:2] == narrow[:2] and abs(before[2] - narrow[2]) < 0.01, narrow)
    g.set_viewport_size({"width": 1280, "height": 900})

    # The progress bar
    g.click("#top [data-open=settings]", force=True)
    g.evaluate("document.documentElement.classList.remove('immersed')")
    g.evaluate("document.querySelectorAll('#settings details').forEach(d => d.open = true)")  # the progress bar is folded under Screen
    g.locator("#settings label:has(input[name=progress][value=on])").click()
    g.keyboard.press("Escape")
    g.mouse.wheel(0, 600)
    g.wait_for_timeout(300)
    scale = g.evaluate("new DOMMatrix(getComputedStyle(document.querySelector('#progress div')).transform).a")
    ok("the progress bar shows how far the chapter is read", g.locator("#progress").is_visible() and 0 < scale < 1, scale)

    # Pages that do not load: two tries by themselves, then a button, without moving the view
    f = browser.page(1280, 900)
    failing = {"on": True, "urls": []}

    def images(route):
        url = route.request.url
        page = int(url.split("?")[0].split("/")[-1])
        if f"c={LAST}" in url and page in (1, 2) and failing["on"]:
            failing["urls"].append(url)
            return route.fulfill(status=502)
        route.continue_()
    f.route("**/img/**", images)
    f.clock.install()  # the pauses between tries (2 s and 6 s) are skipped
    f.goto(APP + f"/r/{LAST}")
    f.wait_for_selector(".page-failed")
    ok("a page that fails says so and tries again by itself", "Trying again" in f.inner_text(".page-failed"))
    for tries in (4, 6):
        f.clock.run_for(6100)
        until(f, lambda: len(failing["urls"]) >= tries, 5)
    f.wait_for_selector(".page-failed [data-retry]:visible")
    ok("after two tries it asks, with Try all again for several",
       f.locator(".page-failed [data-retry]:visible").count() == 2 and f.locator(".page-failed [data-retry-all]:visible").count() == 2)
    ok("each try asks anew", len(set(failing["urls"])) >= 6)
    f.locator(".page-failed").first.scroll_into_view_if_needed()
    f.evaluate("scrollBy(0, -200)")
    failing["on"] = False
    f.locator(".page-failed [data-retry-all]").first.focus()
    anchor = f.evaluate("document.querySelector('.part .page:last-child').getBoundingClientRect().top")
    f.keyboard.press("Enter")
    f.wait_for_function("!document.querySelector('.page-failed')", timeout=15000)
    moved = f.evaluate("document.querySelector('.part .page:last-child').getBoundingClientRect().top") - anchor
    ok("Try all again brings them back without moving the view", abs(moved) < 2, moved)

    # Scrolling by itself
    a = browser.page(1000, 900)
    a.goto(APP + f"/r/{SECOND}")
    reader_ready(a)
    a.keyboard.press("s")
    a.wait_for_timeout(300)
    y0, t0 = a.evaluate("[scrollY, performance.now()]")
    a.wait_for_timeout(1500)
    y1, t1 = a.evaluate("[scrollY, performance.now()]")
    rate = (y1 - y0) / (t1 - t0) / (900 * 4 / 60000)
    ok("s scrolls by itself at the chosen speed", a.locator("#autoscroll").is_visible() and abs(rate - 1) < 0.25, f"{rate:.2f}x")
    a.keyboard.press("+")
    ok("+ makes it faster, and is kept", a.inner_text("#auto-speed") == "6/min" and cookie(a, "speed") == "6")
    a.mouse.move(500, 450)
    a.mouse.wheel(0, 200)
    a.wait_for_timeout(200)
    ok("scrolling by hand stops it", not a.locator("#autoscroll").is_visible())
    a.evaluate("document.cookie = 'mangarove_autostop=chapter; path=/'; document.documentElement.dataset.autostop = 'chapter'; document.documentElement.dataset.speed = '16'")
    a.evaluate("(() => { const p = document.querySelector('.part'); scrollTo(0, p.offsetTop + p.offsetHeight - innerHeight - 800) })()")
    a.wait_for_timeout(300)
    a.keyboard.press("s")
    a.wait_for_function("document.getElementById('autoscroll').hidden", timeout=15000)
    edge = a.evaluate("document.querySelector('.part').getBoundingClientRect().bottom - innerHeight")
    ok("with Stop chosen it stops at the end of the chapter", abs(edge) < 40, edge)


run(test)
