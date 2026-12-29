"""Browse > Latest titles: a row for each source that lists its latest, asked only when it is scrolled
to; a source in trouble says so in its own row, and one known not to answer is left out."""
from common import *

HARBOR, LANTERN = "1001", "1002"  # LANTERN has no list of its latest titles


def asked():
    return {e["variables"]["i"]["source"] for e in changes("fetchSourceManga") if e["variables"]["i"].get("type") == "LATEST"}


def test(browser):
    # Four more sources, so there are rows out of sight
    mock("/api/graphql", {"query": "mutation($i:UpdateExtensionInput!){updateExtension(input:$i){extension{pkgName isInstalled}}}",
                          "variables": {"i": {"id": "org.example.atlas", "patch": {"install": True}}}})
    g = browser.page(390, 560)
    wanted = []
    g.on("request", lambda q: wanted.append(q.url) if q.url.endswith("/latest") and "/browse/1" in q.url else None)
    g.goto(APP + "/browse")
    ok("nothing is asked before the page is opened", not asked(), asked())
    shot(g, "browse-latest-button")
    g.click("a[href$='/browse/latest']")
    g.wait_for_selector("section .card")
    links = g.evaluate("[...document.querySelectorAll('main h2 a')].map(a => a.getAttribute('href'))")
    ok("a row for each source with a latest list, and only those", f"/browse/{HARBOR}?listed=latest" in [own(l) for l in links] and not any(f"/{LANTERN}?" in l for l in links), links)
    first = g.evaluate("document.querySelector('main section .card a').getAttribute('href')")
    ok("titles in the library are marked, others can be hidden", g.locator("section .card[data-owned]").count() + g.locator("section [data-hide]").count() >= g.locator("section .card").count())
    g.wait_for_timeout(500)
    shot(g, "browse-latest")
    rows = g.locator("main section").count()
    ok("rows out of sight are not asked for yet", rows == 5 and 0 < len(wanted) < 5, (rows, len(wanted), g.evaluate("[...document.querySelectorAll('main section')].map(s => [s.dataset.latest, Math.round(s.getBoundingClientRect().top)])")))
    last = g.locator("main section").last
    last.scroll_into_view_if_needed()
    until(g, lambda: "nothing to show" in last.inner_text())
    ok("and are once scrolled to; an empty list says so", "nothing to show" in last.inner_text(), last.inner_text())

    g.evaluate("scrollTo(0, 0)")
    g.click(f"main h2 a[href$='/browse/{HARBOR}?listed=latest']")
    g.wait_for_selector("#results .card")
    ok("the heading opens the source's whole list, starting the same", g.evaluate("document.querySelector('#results .card a').getAttribute('href')") == first)
    g.click("a[data-back]")
    g.wait_for_url("**/browse/latest")
    until(g, lambda: g.locator("section .card").count() > 0)
    ok("Back returns here", g.locator("section .card").count() > 0)
    g.wait_for_timeout(500)
    before = len(changes("fetchSourceManga"))
    g.reload()
    ok("asked just now, a row is there at once", g.locator("section:not([data-latest]) .card").count() > 0 and len(changes("fetchSourceManga")) == before)
    ok("the page does not scroll sideways", g.evaluate("document.documentElement.scrollWidth <= innerWidth"))

    g.set_viewport_size({"width": 1280, "height": 900})
    shot(g, "browse-latest-wide")


def trouble(browser):
    g = browser.page()
    mock("/__control", {"source_faults": {HARBOR: "fail"}})
    reply = g.request.get(APP + f"/browse/{HARBOR}/latest?")
    ok("a kept answer outlasts trouble at the source", reply.ok and "card" in reply.text())
    g.goto(APP + "/browse")
    for _ in range(2):  # two failures in a row: not answering
        g.evaluate(f"fetch('{at('/api/sources/check')}', {{method: 'POST', headers: {{'content-type': 'application/json', 'x-mangarove': '1'}}, body: '{{\"source\":\"{HARBOR}\"}}'}})")
        g.wait_for_timeout(1500)
    g.goto(APP + "/browse/latest")
    ok("a source that does not answer is left out", g.locator(f"main h2 a[href*='/browse/{HARBOR}?']").count() == 0)


run(lambda browser: (test(browser), trouble(browser)))
