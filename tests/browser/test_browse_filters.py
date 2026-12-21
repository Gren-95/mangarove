"""Browsing: titles one has from another source marked and left out on request, and titles hidden
by hand, which still show when looking for a new source of a title."""
from common import *

VISIBLE = "[...document.querySelectorAll('#results .card')].filter(c => c.offsetParent)"


def test(browser):
    g = browser.page()
    g.goto(APP + "/browse/1002")
    g.wait_for_selector("#results .card")
    elsewhere = g.locator("#results .card[data-elsewhere]")
    ok("titles one has from another source are marked", elsewhere.count() > 0 and "another source" in elsewhere.first.inner_text())
    look = "([b]) => [getComputedStyle(b).backgroundColor, [...b.querySelectorAll('span')].filter(s => s.offsetParent).length]"
    before = g.eval_on_selector("[data-switch=hide-dupes]", "(b) => getComputedStyle(b).backgroundColor")
    g.click("[data-switch=hide-dupes]")
    after = g.eval_on_selector("[data-switch=hide-dupes]", "(b) => getComputedStyle(b).backgroundColor")
    tick = g.locator("[data-switch=hide-dupes] .toggle-on").is_visible() and not g.locator("[data-switch=hide-dupes] .toggle-off").is_visible()
    ok("a switch that is on looks it: its colour, and a tick", before != after and tick, (before, after, tick))
    shot(g, "browse-filters-on")
    ok("Hide duplicates leaves them out", g.evaluate(f"{VISIBLE}.every(c => !c.hasAttribute('data-elsewhere'))"))
    g.reload()
    g.wait_for_selector("#results .card")
    ok("and is kept", g.get_attribute("[data-switch=hide-dupes]", "aria-pressed") == "true"
       and g.evaluate(f"{VISIBLE}.every(c => !c.hasAttribute('data-elsewhere'))"))
    g.click("[data-switch=hide-dupes]")

    # Hiding one by hand
    card = g.locator("#results .card:not([data-owned]):not([data-elsewhere])").first
    hidden_id = int(card.locator("[data-hide]").get_attribute("data-hide"))
    card.hover()
    card.locator("[data-hide]").click()
    g.wait_for_function("document.getElementById('toast').textContent.includes('Hidden from browsing')")
    ok("a title can be hidden, with Undo", not g.locator(f"#results .card:has([data-hide='{hidden_id}'])").is_visible())
    g.goto(APP + "/settings#hidden")
    g.evaluate("document.getElementById('hidden').open = true")
    name = g.get_attribute(f"#hidden a[href$='/m/{hidden_id}']", "href") and g.inner_text(f"#hidden a[href$='/m/{hidden_id}']")
    ok("Settings lists it by name", bool(name) and "1" in g.inner_text("[data-hidden-count]") or "One" in g.inner_text("[data-hidden-count]"), name)
    g.go_back()
    g.wait_for_selector("#results .card")
    ok("it stays hidden", not g.locator(f"#results .card:has([data-hide='{hidden_id}'])").is_visible())
    g.click("[data-switch=show-hidden]")
    shown = g.locator(f"#results .card:has([data-hide='{hidden_id}'])")
    ok("Show hidden brings it back, marked", shown.is_visible() and shown.locator("[data-hide]").get_attribute("aria-pressed") == "true")
    shown.locator("[data-hide]").click()
    g.wait_for_function(f"!document.querySelector(\"#results .card:has([data-hide='{hidden_id}'])\").hasAttribute('data-hidden')")
    g.click("[data-switch=show-hidden]")
    ok("and can unhide it", g.locator(f"#results .card:has([data-hide='{hidden_id}'])").is_visible())

    # Shown again from Settings
    card = g.locator("#results .card:not([data-owned]):not([data-elsewhere]):not([data-hidden])").first
    other_id = int(card.locator("[data-hide]").get_attribute("data-hide"))
    card.hover()
    card.locator("[data-hide]").click()
    g.wait_for_function("document.getElementById('toast').textContent.includes('Hidden from browsing')")
    g.goto(APP + "/settings")
    g.evaluate("document.getElementById('hidden').open = true")
    g.click(f"[data-unhide='{other_id}']")
    g.wait_for_function(f"!document.querySelector(\"[data-unhide='{other_id}']\")")
    ok("Show again in Settings takes it off the list", "No titles hidden" in g.inner_text("#hidden"))
    g.goto(APP + "/browse/1002")
    g.wait_for_selector("#results .card")
    ok("and it is back in browsing", g.locator(f"#results .card:has([data-hide='{other_id}'])").is_visible())

    # Searching all sources: the same switches
    g.goto(APP + "/m/10")
    name10 = g.inner_text("main h1").strip()
    g.goto(APP + "/browse?q=" + name10.replace(" ", "%20"))
    g.wait_for_selector("#search-results .card", timeout=20000)
    until(g, lambda: g.locator("#search-results .card[data-elsewhere]").count() > 0, 10)
    ok("searching all sources marks duplicates too", g.locator("#search-results .card[data-elsewhere]").count() > 0)
    g.click("[data-switch=hide-dupes]")
    ok("and leaves them out", g.evaluate("[...document.querySelectorAll('#search-results .card[data-elsewhere]')].every(c => !c.offsetParent)"))
    g.click("[data-switch=hide-dupes]")

    # In library with Show hidden: hidden titles not in the library stay out
    g.goto(APP + "/browse/1002")
    g.wait_for_selector("#results .card")
    card = g.locator("#results .card:not([data-owned]):not([data-elsewhere]):not([data-hidden])").first
    third = int(card.locator("[data-hide]").get_attribute("data-hide"))
    card.hover()
    card.locator("[data-hide]").click()
    g.wait_for_function("document.getElementById('toast').textContent.includes('Hidden from browsing')")
    g.click("[data-switch=show-hidden]")
    while g.get_attribute("[data-switch=owned]", "data-value") != "yes":
        g.click("[data-switch=owned]")
    ok("In library with Show hidden still leaves out what is not in the library",
       not g.locator(f"#results .card:has([data-hide='{third}'])").is_visible())
    while g.get_attribute("[data-switch=owned]", "data-value") != "all":
        g.click("[data-switch=owned]")
    g.locator(f"#results .card:has([data-hide='{third}']) [data-hide]").click()
    g.click("[data-switch=show-hidden]")

    # A filter that hides everything never pages through a whole source
    mock("/__control", {"endless": "1001"})
    g.evaluate("localStorage.setItem('browse-owned', 'yes')")
    g.goto(APP + "/browse/1001?q=nothing%20owned%20here&loose=1")
    g.wait_for_selector("#results .card", state="attached", timeout=20000)
    g.wait_for_timeout(6000)
    count = g.locator("#results .card").count()
    g.evaluate("scrollTo(0, document.body.scrollHeight)")
    g.wait_for_timeout(2500)
    ok("with nothing to show, pages stop after a few, More titles waits",
       20 <= count <= 9 * 20 and g.locator("#results .card").count() == count and g.locator("#results [data-more]").count() == 1, count)
    g.click("#results [data-more]")
    until(g, lambda: g.locator("#results .card").count() > count, 8)
    ok("and pressing it goes on", g.locator("#results .card").count() > count)
    g.evaluate("localStorage.setItem('browse-owned', 'all')")
    mock("/__control", {"endless": None})

    # Hidden while browsing, still there when moving a title to another source
    title, copy = 10, 60  # a title of the library and its copy in another source
    g.evaluate("([path, id]) => fetch(path, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify({id, hidden: true})})",
               [at("/api/browse/hide"), copy])
    g.goto(APP + f"/m/{title}/move")
    g.wait_for_selector(f"a[href$='/move/{copy}']", timeout=20000)
    ok("a hidden title is still offered when moving", g.locator(f"a[href$='/move/{copy}']").first.is_visible())
    g.evaluate("([path, id]) => fetch(path, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify({id, hidden: false})})",
               [at("/api/browse/hide"), copy])


run(test)
