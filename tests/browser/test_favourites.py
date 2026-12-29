"""Favourites: off until chosen, a star on the title's page, a row and a filter in the library,
choosing several at once, their own page, and what automation does with them."""
import json
from common import *


def config(g):
    g.goto(APP + "/settings")
    return json.loads(g.locator("#export").get_attribute("data-automation"))


def switch(g, on):
    g.goto(APP + "/settings")
    unfold(g)
    g.click(f"#automation-form label:has(input[name=favourites][value='{'1' if on else ''}'])")
    until(g, lambda: config_now(g)["favourites"] == on)


def config_now(g):
    return json.loads(g.evaluate("fetch(location.href).then(r => r.text()).then(t => new DOMParser().parseFromString(t, 'text/html').getElementById('export').dataset.automation)"))


def ids(g, selector=".card:not([hidden])"):
    return g.evaluate(f"[...document.querySelectorAll('{selector}')].map(c => +c.dataset.id)")


def test(browser):
    g = browser.page()
    g.goto(APP + f"/m/{MIXED}")
    ok("off at first: no star on a title", g.locator("#favourite").count() == 0)
    g.goto(APP + "/")
    ok("nor a filter in the library, nor a place in the menu",
       g.locator("a[href*='fav=1']").count() == 0 and g.locator("aside a[href$='/favourites']").count() == 0)
    reply = g.request.get(APP + "/favourites", max_redirects=0)
    ok("and the page leads to the setting", reply.status in (302, 303, 307) and "/settings" in reply.headers["location"])

    switch(g, True)
    ok("its download and message settings show once favourites are on",
       g.locator("[data-favourites]").first.is_visible() and "Suwayomi" in g.inner_text("#automation-form"))

    g.goto(APP + f"/m/{MIXED}")
    star = g.locator("#favourite")
    ok("a title has a star, not pressed", star.is_visible() and star.get_attribute("aria-pressed") == "false")
    star.click()
    g.wait_for_load_state("load")
    g.wait_for_selector("#favourite[aria-pressed=true]")
    shot(g, "title-favourite")
    saved = changes("setMangaMeta")[-1]["variables"]
    ok("pressing it marks the title in Suwayomi's metadata", saved["k"] == "mangarove_favourite" and saved["v"] == "1" and saved["id"] == MIXED, saved)

    g.goto(APP + "/?sort=title")
    heads = g.locator("[data-head]")
    ok("the library shows favourites first, under their own heading", heads.count() == 2 and ids(g)[0] == MIXED
       and g.locator(f".card[data-id='{MIXED}'] .fav-mark").count() == 1, (heads.count(), ids(g)[:3]))
    shot(g, "library-favourites")
    ok("the title stays in its categories", g.locator(f".card[data-id='{MIXED}']").get_attribute("data-cats") != "")
    g.fill("#filter", "zzz-nothing")
    ok("a search that leaves no favourite hides the heading", g.locator("[data-head=fav]").is_hidden())
    g.fill("#filter", "")
    choose(g, "Favourites", "Only")
    ok("the filter shows only favourites, without headings", ids(g) == [MIXED] and g.locator("[data-head]").count() == 0, ids(g))

    # Several at once, from Select.
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    others = [c for c in ids(g) if c != MIXED][:2]
    for other in others:
        g.click(f".card[data-id='{other}']")
    g.click("[data-select=favourite]")
    g.wait_for_load_state("load")
    until(g, lambda: g.locator(".fav-mark").count() == 3)
    ok("Select marks several at once", g.locator(".fav-mark").count() == 3, g.locator(".fav-mark").count())

    g.goto(APP + "/favourites")
    ok("Favourites has its place in the menu", g.locator("aside a[href$='/favourites'][aria-current=page]").count() == 1)
    in_parts = ids(g, "#favourites section .card")
    ok("the page gathers them by category", set(in_parts) >= {MIXED, *others} and g.locator("#favourites section h2").count() >= 1, in_parts)
    g.click("a[href$='mix=1']")
    together = ids(g, "#favourites .card")
    ok("or all together, each once", sorted(together) == sorted({MIXED, *others}), together)
    unread = g.evaluate("[...document.querySelectorAll('#favourites .card')].map(c => !!c.querySelector('.obi'))")
    ok("those with new chapters first", unread == sorted(unread, reverse=True), unread)
    shot(g, "favourites")

    # What automation does with them.
    g.goto(APP + "/settings")
    unfold(g)
    g.click("#automation-form label:has(input[name=favourite_ahead][value='5'])")
    g.click("#automation-form label:has(input[name=favourites_only][value='1'])")
    until(g, lambda: config_now(g)["favourites_only"])
    now = config_now(g)
    ok("favourites get their own number of chapters ahead, and messages for them only", now["favourite_ahead"] == 5 and now["favourites_only"], now)

    # Back as it was, for the tests after this one.
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    for favourite in [MIXED, *others]:
        g.click(f".card[data-id='{favourite}']")
    g.click("[data-select=unfavourite]")
    g.wait_for_load_state("load")
    until(g, lambda: g.locator(".fav-mark").count() == 0)
    ok("Select takes the marks off again", g.locator(".fav-mark").count() == 0 and g.locator("[data-head]").count() == 0)
    g.goto(APP + "/settings")
    unfold(g)
    g.click("#automation-form label:has(input[name=favourite_ahead][value='0'])")
    g.click("#automation-form label:has(input[name=favourites_only][value=''])")
    until(g, lambda: not config_now(g)["favourites_only"])
    switch(g, False)
    g.goto(APP + f"/m/{MIXED}")
    ok("switched off, the star is gone again", g.locator("#favourite").count() == 0)


run(test)
