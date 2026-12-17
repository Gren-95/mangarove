"""Recent searches on the device, and searches of a source saved with their filters."""
from common import *

SOURCE = "1001"
EXTENSION = {"pkgName": "org.example.harbor", "name": "Harbor Comics", "versionName": "1.4.2", "hasUpdate": True, "isObsolete": False}


def recent(g):
    return g.evaluate("[...document.querySelectorAll('.recent:not([hidden]) [data-recent-use]')].map(b => b.textContent)")


def test(browser):
    g = browser.page()
    g.goto(APP + "/")
    for text in ("ember", "harbor"):
        g.fill("#filter", text)
        g.locator("#filter").blur()
    g.goto(APP + "/")
    g.focus("#filter")
    ok("the library shows recent searches under its field, newest first", recent(g) == ["harbor", "ember"], recent(g))
    shot(g, "recent-searches")
    g.click(".recent [data-recent-use='ember']")
    shown = g.evaluate("[...document.querySelectorAll('.card:not([hidden])')].length")
    ok("one tap searches again", g.input_value("#filter") == "ember" and 0 < shown < LIBRARY_SIZE, shown)
    g.fill("#filter", "")
    g.click(".recent [data-recent-drop='ember']")
    ok("each can be removed", recent(g) == ["harbor"], recent(g))
    g.click(".recent [data-recent-clear]")
    g.goto(APP + "/")
    g.focus("#filter")
    ok("Clear removes them all", recent(g) == [] and g.evaluate("localStorage.getItem('recent-library')") == "[]")

    g.goto(APP + "/browse")
    g.fill("input[name=q]", "lantern")
    with g.expect_navigation():
        g.press("input[name=q]", "Enter")
    g.goto(APP + f"/browse/{SOURCE}")
    g.focus("input[name=q]")
    ok("Browse keeps its own, for every source", recent(g) == ["lantern"], recent(g))
    with g.expect_navigation():
        g.click(".recent [data-recent-use='lantern']")
    ok("and searches with one tap", "q=lantern" in g.url, g.url)

    # Saved: a search with its filters, for every device.
    g.goto(APP + f"/browse/{SOURCE}?q=ember&s1=2&t4.2=1")
    # The test browsers answer prompts differently; a person types a name or keeps the suggestion.
    g.evaluate("window.prompt = (text, suggested) => { window.suggested = suggested; return 'Ember comedy'; }")
    with g.expect_navigation():
        g.click("[data-search-save]")
    saved = changes("setGlobalMeta")
    ok("saving keeps the filters by name in Suwayomi", saved and '"path":["Genres","Comedy"]' in saved[-1]["variables"]["v"]
       and '"path":["Status"]' in saved[-1]["variables"]["v"], saved[-1:])
    ok("the source shows it under its name", g.locator("#saved-searches a").inner_text().strip() == "Ember comedy", g.locator("#saved-searches a").inner_text())
    g.goto(APP + "/browse")
    with g.expect_navigation():
        g.click("#saved-searches a")
    query = g.url.split("?", 1)[1]
    ok("Browse opens it with one tap, filters and all", sorted(query.split("&")) == ["q=ember", "s1=2", "t4.2=1"], query)

    # The source is updated and its filters move: Status is gone, a genre came first.
    mock("/__control", {"new_filters": True})
    mock("/__extensions", [EXTENSION])
    g.goto(APP + "/browse")
    g.click("text=Update all")
    g.wait_for_function("document.querySelector('#extensions').innerText.includes('up to date')", timeout=20000)
    g.goto(APP + "/browse")
    with g.expect_navigation():
        g.click("#saved-searches a")
    query = g.url.split("?", 1)[1]
    ok("after an update the filters are found by name", "t3.3=1" in query and "s1=" not in query, query)
    ok("and the one that is gone is named", "Status" in g.inner_text("main [role=status]"))
    shot(g, "saved-search")

    g.goto(APP + "/browse")
    g.click("[data-search-remove]")
    g.wait_for_function("!document.getElementById('saved-searches')")
    g.goto(APP + "/browse")
    ok("a saved search can be removed", g.locator("#saved-searches").count() == 0)


run(test)
