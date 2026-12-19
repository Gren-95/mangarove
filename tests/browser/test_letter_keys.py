"""Keys of one letter or sign can be switched off (WCAG 2.2, 2.1.4): then letters change nothing,
the arrows still work, and the setting is kept on the device."""
from common import *

CHAPTER = MIXED * 10000 + 3


def test(browser):
    g = browser.page(1280, 900)
    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)

    # Switch them off in the reader's settings
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings-form details').forEach(d => d.open = true)")  # the groups start folded
    ok("the setting is in the reader, under Screen and keys",
       "Screen and keys" in g.inner_text("#settings [data-group=screen] summary") and g.locator("#settings [data-setting=letters]").count() == 1)
    g.check("#settings-form input[name='letters'][value='off']", force=True)
    g.wait_for_function("document.documentElement.dataset.letters === 'off'")
    g.click("#settings [data-close]")
    ok("and it is kept on this device", cookie(g, "letters") == "off")

    # Letters change nothing
    start = g.url
    for key in ["g", "c", "?", "s", "b", "f", "+", "n", "p"]:
        g.keyboard.press(key)
    g.wait_for_timeout(300)
    ok("letters and signs open nothing", opened(g) == "", opened(g))
    ok("and do not scroll, zoom or leave the chapter", g.url == start and g.is_hidden("#autoscroll")
       and g.evaluate("getComputedStyle(document.getElementById('strip')).getPropertyValue('--zoom') || '1'").strip() in ("", "1"), g.url)

    # The list of keys says which are off
    g.click("[data-open='settings']")
    g.click("#settings [data-open='keys']")
    ok("the list of keys says letter keys are off", g.locator("#keys .letters-off-note").is_visible())
    struck = g.evaluate("getComputedStyle(document.querySelector('#keys .letter-key')).textDecorationLine")
    ok("and strikes them through", "line-through" in struck, struck)
    arrow = g.evaluate("getComputedStyle(document.querySelector('#keys .key-symbol')).opacity")
    ok("but not the arrows", arrow == "1", arrow)
    g.keyboard.press("Escape")
    g.keyboard.press("Escape")

    # The arrows still work
    g.keyboard.press("ArrowRight")
    g.wait_for_url(lambda url: url != start, timeout=10000)
    ok("the right arrow still goes to the next chapter", g.url != start, g.url)
    reader_ready(g)
    ok("the setting is still off in the next chapter", g.evaluate("document.documentElement.dataset.letters") == "off")

    # The library's / too
    g.goto(APP + "/")
    g.keyboard.press("/")
    focused = g.evaluate("document.activeElement?.id || document.activeElement?.tagName")
    ok("in the library / no longer jumps to the search", g.evaluate("document.activeElement?.type") != "search", focused)
    g.goto(APP + "/settings#reader")
    ok("Settings says letter keys are off", "Letter keys off" in g.inner_text("#reader [data-group=screen] .group-summary"))
    ok("and About strikes them through", "line-through" in g.evaluate("getComputedStyle(document.querySelector('#about .letter-key')).textDecorationLine"))

    # Back on
    g.evaluate("document.querySelectorAll('#reader details').forEach(d => d.open = true)")
    g.check("#settings-form input[name='letters'][value='on']", force=True)
    g.wait_for_function("document.documentElement.dataset.letters === 'on'")
    g.goto(APP + "/")
    g.keyboard.press("/")
    ok("switched back on, / jumps to the search again", g.evaluate("document.activeElement?.type") == "search")
    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)
    g.keyboard.press("?")
    ok("and ? opens the list of keys, without the note", opened(g) == "keys" and not g.locator("#keys .letters-off-note").is_visible())


if __name__ == "__main__":
    run(test)
