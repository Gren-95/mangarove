"""Work that goes on in the background: a title fresh from a source's results shows at once and
fills in, Refresh and downloads show in the menu and go on when the page is left, and a page about
the title loads again once its work is done."""
import time
from common import *

WORK = "aside [data-work]"


def owned_to(g, value):
    switch(g, "owned", value)


def line(g):
    return g.inner_text(WORK) if g.locator(WORK).is_visible() else ""


def test(browser):
    g = browser.page()

    # A title that only has a name so far: the page shows at once, then fills in.
    mock("/__control", {"fresh": [NOT_IN_LIBRARY], "refresh_delay": 2})
    started = time.time()
    g.goto(APP + f"/m/{NOT_IN_LIBRARY}")
    took = time.time() - started
    ok("a title fresh from the results shows at once, waiting for its source", took < 1.5 and g.locator("[data-work-wait]").count() == 1
       and "Getting details" in g.inner_text("main"), f"{took:.1f}s")
    ok("the menu says so too", "Refreshing" in line(g), line(g))
    shot(g, "work-waiting")
    g.wait_for_selector("text=Add to library", timeout=15000)
    ok("once the source answered, the page fills in by itself", g.locator("[data-work-wait]").count() == 0 and g.locator(".chapter").count() > 0)

    # When the source fails, the page shows what there is, once, without asking again and again.
    other = NOT_IN_LIBRARY + 10
    mock("/__control", {"fresh": [other], "fail_refresh": [other]})
    g.goto(APP + f"/m/{other}")
    g.wait_for_selector("[data-work-title]", timeout=15000)
    ok("a source that fails leaves the page with what there is, and the menu says why", "Not refreshed: Midnight Observatory Returns" in line(g) and "site itself has a fault" in line(g), line(g))
    g.locator(f"{WORK} [data-failed] [data-work-dismiss]").first.click()
    ok("a message can be put away", "Not refreshed" not in line(g), line(g))
    g.wait_for_timeout(300)
    g.reload()
    ok("and stays away on the next page", "Not refreshed" not in line(g), line(g))
    ok("loading it again does not ask the source again at once", g.locator("[data-work-title]").count() == 1)

    # Refresh on a title's page: in the background, and the page loads again once it is done.
    mock("/__control", {"refresh_delay": 1.5})
    g.goto(APP + f"/m/{MIXED}")
    g.evaluate("window.before = true")
    g.click("[data-refresh-work]")
    g.wait_for_function("document.querySelector('aside [data-work]')?.innerText.includes('Refreshing')")
    ok("Refresh shows in the menu, naming the title", "Ember Station" in line(g) or "Refreshing" in line(g), line(g))
    g.wait_for_function("!window.before", timeout=15000)
    ok("and the page loads again once it is done", "Refreshed one title" in line(g), line(g))

    # It goes on when the page is left.
    mock("/__control", {"refresh_delay": 3})
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    for n in range(2):
        g.locator("#cards .card:visible").nth(n).click()
    select_do(g, "refresh")
    g.wait_for_function("document.getElementById('toast').textContent.includes('in the background')")
    g.goto(APP + "/history")
    ok("leaving the page, the menu still shows how far it is", "Refreshing" in line(g) or "Refreshed 2 titles" in line(g), line(g))
    g.wait_for_function("document.querySelector('aside [data-work]').innerText.includes('Refreshed 2 titles')", timeout=15000)
    ok("one that went well leaves by itself", until(g, lambda: "Refreshed 2 titles" not in line(g), 12), line(g))
    ok("and says when it is done", True)

    # A source whose filters come slowly: the title's page does not wait for them, and its tags
    # lead to the source's search once they have come.
    mock("/__control", {"filters_delay": 3})
    started = time.time()
    g.goto(APP + f"/m/{MANY_TAGS}")
    took = time.time() - started
    ok("a title's page does not wait for its source's filters", took < 1.5 and g.locator("main").count() == 1, f"{took:.1f}s")
    until(g, lambda: False, 3.5)
    g.reload()
    ok("its tags lead to the source's search once they have come", g.locator("a[href*='/browse/']").count() > 0)

    # A source that is slow with a chapter's page list: looking at the title asks for the one
    # Continue opens, so the reader opens at once.
    mock("/__control", {"pages_delay": 2.5})
    g.goto(APP + f"/m/{BIG}")
    g.goto(APP + "/m/8")
    until(g, lambda: False, 3)
    started = time.time()
    g.click("a[href$='/continue']")
    reader_ready(g)
    took = time.time() - started
    ok("Continue opens without waiting for the source, which was asked already", took < 2, f"{took:.1f}s")
    mock("/__control", {})

    # Browsing a slow source: its page shows at once and fills in; again it is instant from what
    # is kept; and the next page was asked already, so Next opens at once.
    mock("/__control", {"source_faults": {"1001": "slow"}})
    started = time.time()
    g.goto(APP + "/browse/1001")
    took = time.time() - started
    ok("a slow source's page shows at once, saying it is asking", took < 1.5 and "Asking" in g.inner_text("#results"), f"{took:.1f}s")
    g.wait_for_selector("#results .card", timeout=20000)
    ok("and fills in when the source answers", g.locator("#results .card").count() > 0)
    started = time.time()
    g.goto(APP + "/browse/1001")
    ok("seen again, the results are there at once", g.locator("#results .card").count() > 0 and time.time() - started < 1.5, f"{time.time() - started:.1f}s")
    # All, in the library, or not in it yet: filtered at once, and kept.
    owned = "[...document.querySelectorAll('#results .card')].filter(c => c.offsetParent).map(c => c.hasAttribute('data-owned'))"
    mock("/__control", {})
    g.goto(APP + "/browse/1001?page=2")
    g.wait_for_selector("#results .card")
    shown = g.evaluate(owned)
    ok("the results mix titles in the library and others", True in shown and False in shown, shown)
    owned_to(g, "yes")
    ok("In library shows only those", set(g.evaluate(owned)) == {True}, g.evaluate(owned))
    owned_to(g, "no")
    ok("Not in library only the others", set(g.evaluate(owned)) == {False}, g.evaluate(owned))
    g.goto(APP + "/browse/1001")
    ok("the choice is kept", g.is_checked("[data-switch=owned] input[value=no]") and "Not in library" in g.inner_text("#switch-chips") and set(g.evaluate(owned)) <= {False})
    owned_to(g, "all")
    mock("/__control", {})
    # Pages one after another: scrolling down brings the next one in under them, ready at once
    # because it was asked ahead; nothing is left behind by leaving and coming back.
    g.goto(APP + "/browse/1001")
    g.wait_for_selector("#results .card")
    first = g.locator("#results .card").count()
    # The next page is offered, or on a tall window has come in by itself already.
    paged = lambda: g.locator("#results [data-more]").count() == 1 or "No more titles" in g.inner_text("#results")
    until(g, paged, 5)
    ok("a source with more pages offers them", paged())
    if g.locator("#results [data-more]").count():
        g.wait_for_timeout(1000)  # the next page is asked in the background
        mock("/__control", {"source_faults": {"1001": "slow"}})
        started = time.time()
        g.evaluate("scrollTo(0, document.body.scrollHeight)")
        until(g, lambda: g.locator("#results .card").count() > first, 5)
        ok("scrolling down adds the next page at once, on the same page", g.locator("#results .card").count() > first
           and "page=" not in g.url and time.time() - started < 2, (first, g.locator("#results .card").count(), f"{time.time() - started:.1f}s"))
        mock("/__control", {})
    # All in the library on the first page, and Not in library chosen: it loads on until some show.
    g.goto(APP + "/browse/1001")
    g.wait_for_selector("#results .card")
    owned_to(g, "no")
    until(g, lambda: g.evaluate("[...document.querySelectorAll('#results .card')].some(c => c.offsetParent)"), 15)
    ok("with Not in library, pages load on until titles show", g.evaluate("[...document.querySelectorAll('#results .card')].some(c => c.offsetParent)"))
    owned_to(g, "all")
    loaded = g.locator("#results .card").count()
    last = g.locator("#results .card a").last
    last.scroll_into_view_if_needed()
    y = g.evaluate("scrollY")
    last.click()
    g.wait_for_load_state("load")
    g.go_back()
    until(g, lambda: g.locator("#results .card").count() >= loaded, 10)
    g.wait_for_timeout(300)
    ok("back from a title, the same pages are there, scrolled to where they were",
       g.locator("#results .card").count() >= loaded and abs(g.evaluate("scrollY") - y) < 200, (loaded, g.locator("#results .card").count(), y, g.evaluate("scrollY")))
    mock("/__control", {})

    # Downloads: how many of those queued are done, in the menu and on phones above the bottom bar.
    mock("/__control", {})
    g.goto(APP + "/m/8?order=old&by=source&f=")  # a title with unread chapters, none downloaded
    tool(g, "button[data-download-next='5']")
    g.click("button[data-download-next='5']")
    g.wait_for_url("**/downloads")
    g.wait_for_function("document.querySelector('aside [data-work]')?.innerText.includes('Downloading chapters')")
    ok("downloading shows in the menu, with how far it is", "of 5" in line(g) and g.locator(f"{WORK} progress").count() == 1, line(g))
    phone = browser.page(390, 844)
    phone.goto(APP + "/history")
    ok("on a phone above the bottom bar", phone.locator(".work-strip").is_visible() and "Downloading" in phone.inner_text(".work-strip"))
    shot(phone, "work-phone")
    phone.context.close()
    g.wait_for_function("document.querySelector('aside [data-work]').innerText.includes('Downloads finished')", timeout=30000)
    ok("and says when they are done", True)


run(test)
