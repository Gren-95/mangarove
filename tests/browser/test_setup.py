"""The setup walkthrough: it cannot be put away, goes a step at a time, sets the device's theme and
language at once and the server's choices at the end, and Settings shows it again."""
import json
from common import *


def config(g):
    return json.loads(g.evaluate("fetch(location.origin + '%s').then(r => r.text()).then(t => new DOMParser().parseFromString(t, 'text/html').getElementById('export').dataset.automation)" % at("/settings")))


def step(g):
    return g.evaluate("[...document.querySelectorAll('#setup [data-step]')].findIndex(s => !s.hidden) + 1")


def test(browser):
    g = browser.page()
    g.goto(APP + "/")
    ok("gone through already: no walkthrough", g.locator("#setup").count() == 0)
    g.goto(APP + "/settings")
    unfold(g)
    g.click("#setup-again")
    g.wait_for_selector("#setup[open]")
    ok("Settings shows it again, as a modal", g.evaluate("document.getElementById('setup').matches(':modal')"))
    g.keyboard.press("Escape")
    g.wait_for_timeout(200)
    g.keyboard.press("Escape")
    ok("Esc does not put it away", g.locator("#setup[open]").count() == 1)
    g.goto(APP + "/")
    g.wait_for_selector("#setup[open]")
    ok("it is over every page until it is gone through", step(g) == 1 and g.locator("#setup-back").is_hidden())
    shot(g, "setup-1")

    g.click("#setup label:has(input[name=theme][value=dark])")
    ok("the theme changes at once", g.evaluate("document.documentElement.dataset.theme") == "dark" and cookie(g, "theme") == "dark")
    g.select_option("#setup-lang", "de")
    g.wait_for_selector("#setup[open]")
    ok("choosing a language shows it in that language, still at the first step",
       g.evaluate("document.documentElement.lang") == "de" and step(g) == 1, g.evaluate("document.documentElement.lang"))
    g.select_option("#setup-lang", "auto")
    g.wait_for_selector("#setup[open]")

    g.click("#setup-next")
    ok("Next goes to favourites, with the note about Suwayomi", step(g) == 2 and "Suwayomi" in g.inner_text("#setup [data-step='2']"))
    ok("the step's heading takes the focus", g.evaluate("document.activeElement.tagName") == "H2")
    g.click("#setup label:has(input[name=favourites][value='1'])")
    shot(g, "setup-2")
    g.click("#setup-next")
    g.click("#setup label:has(input[name=anilist][value='1'])")
    g.click("#setup-back")
    ok("Back goes back, keeping what was chosen", step(g) == 2 and g.is_checked("#setup input[name=favourites][value='1']"))
    g.click("#setup-next")
    g.click("#setup-next")
    ok("the last step finishes instead of going on", step(g) == 4 and g.locator("#setup-finish").is_visible() and g.locator("#setup-next").is_hidden())
    g.click("#setup-finish")
    g.wait_for_load_state("load")
    until(g, lambda: g.locator("#setup").count() == 0)
    saved = config(g)
    ok("finishing keeps the choices, and it is gone", g.locator("#setup").count() == 0
       and saved["favourites"] and saved["anilist"] and not saved["mangaupdates"] and saved["setup"] >= 1, saved)
    ok("favourites chosen there are on at once", g.locator("aside a[href$='/favourites']").count() == 1)

    # Back as it was, for the tests after this one.
    g.evaluate("""fetch('%s', {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'},
        body: JSON.stringify({favourites: false, anilist: false, mangaupdates: false})})""" % at("/api/setup"))
    g.evaluate("document.cookie = 'mangarove_theme=; path=/; max-age=0'")
    saved = config(g)
    ok("and back off", not saved["favourites"] and not saved["anilist"], saved)


run(test)
