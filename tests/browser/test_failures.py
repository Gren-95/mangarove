"""Chapters that do not open say why and offer what helps."""
from common import *

FIRST, NEXT = SPARE * 10000 + 1, SPARE * 10000 + 2
PKG = "org.example.lantern"  # the source of the spare title (titles divisible by 3)


def test(browser):
    g = browser.page()
    # All faults first: opening a chapter preloads the next ones, and their page counts are kept.
    faults = {str(NEXT): "HTTP error 404", str(NEXT + 1): "HTTP error 503", str(NEXT + 3): "HTTP error 503"}
    mock("/__control", {"fail_pages": faults})
    g.goto(APP + f"/r/{NEXT}", wait_until="domcontentloaded")
    ok("gone at the source: says so, without code", "gone at the source" in g.inner_text("h1") and "HTTP error 404" not in g.inner_text("main"))
    g.click("main details summary")
    ok("the error itself is under Technical details", "HTTP error 404" in g.inner_text("main details"))
    ok("offers the next chapter and moving", g.locator("main a:has-text('Next chapter')").count() == 1 and g.locator("main a:has-text('Move')").count() == 1)
    shot(g, "failure")
    # The page is at that address already, so wait for the navigation itself, not the address.
    with g.expect_navigation(url=f"**/r/{NEXT}"):
        g.click("text=Refresh the chapter list")  # the chapter with the same number, found again after refreshing
    ok("refreshing asks the source and opens the chapter with that number again", changes("fetchMangaAndChapters"))

    g.goto(APP + f"/r/{FIRST}", wait_until="domcontentloaded")
    reader_ready(g)
    g.wait_for_function("(() => { scrollTo(0, document.documentElement.scrollHeight); return !document.getElementById('stuck').hidden })()", timeout=20000)
    ok("in the reader, the next chapter says why", "gone at the source" in g.inner_text("#stuck"))
    ok("with a way past it", g.locator("#stuck a:has-text('Skip to the chapter after it')").count() == 1)

    g.goto(APP + f"/r/{NEXT + 1}", wait_until="domcontentloaded")
    ok("a failing source says what is wrong, with Try again", "source has a problem" in g.inner_text("h1") and "site itself has a fault" in g.inner_text("main") and "503" not in g.inner_text("main") and g.locator("button:has-text('Try again')").count() == 1)

    mock("/__control", {"down": True})
    g.goto(APP + f"/r/{NEXT + 2}", wait_until="domcontentloaded")
    ok("Suwayomi down says so", "Suwayomi did not answer" in g.inner_text("h1"))
    mock("/__control", {"down": False})
    g.click("button:has-text('Try again')")
    reader_ready(g)
    ok("Try again opens it once Suwayomi is back", g.locator("#strip .part").count() >= 1)

    # The source renumbered a chapter and the list was refreshed: an old link finds it by number
    old = SPARE * 10000 + 7
    mock("/__control", {"renumber": [old]})
    g.goto(APP + f"/r/{old}", wait_until="domcontentloaded")
    reader_ready(g)
    ok("an old link to a renumbered chapter opens the chapter with its number", g.url.endswith(f"/r/{old + 5000}"), g.url)

    # ... and when Suwayomi forgot the old chapter entirely: Mangarove remembers its number
    g.goto(APP + "/updates")
    seen = int(g.locator("main a.chapter-link").first.get_attribute("href").split("/")[-1])
    mock("/__control", {"replace": [seen]})
    g.goto(APP + f"/r/{seen}", wait_until="domcontentloaded")
    reader_ready(g)
    ok("also when Suwayomi forgot the old chapter", g.url.endswith(f"/r/{seen + 5000}"), g.url)

    g.goto(APP + "/r/999999")
    ok("a chapter Suwayomi does not know says so", "no longer exists" in g.inner_text("h1"), g.inner_text("h1"))

    # When the source has an update, the page offers it and tries again afterwards
    mock("/__extensions", [{"pkgName": PKG, "name": "Lantern Scans", "versionName": "1.4.2", "hasUpdate": True, "isObsolete": False}])
    g.goto(APP + f"/r/{NEXT + 3}", wait_until="domcontentloaded")
    ok("a failing chapter says an update for its source is available", "update for this source is available" in g.inner_text("main"))
    g.click("main button:has-text('Update')")
    mock("/__control", {"fail_pages": {}})  # the update fixed it
    reader_ready(g)
    ok("after the update it tries again by itself", [e["variables"]["ids"] for e in changes("updateExtensions")] == [[PKG]])

    # Browsing a source that sends something else than its extension expects
    mock("/__control", {"source_faults": {"1001": "code"}})
    g.goto(APP + "/browse/1001?q=nothing-known-yet")
    g.wait_for_selector("#results button[data-reload], main button[data-reload]")
    text = g.inner_text("main")
    ok("a source's error in code is told in words", "The site changed, and the extension cannot read it" in text and "Exception" not in text and "ArrayDeque" not in text, text[-300:])
    shot(g, "failure-browse")
    mock("/__control", {"source_faults": {}})


run(test)
