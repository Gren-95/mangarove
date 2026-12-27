"""Selecting in the reader can be switched off: by default it is off on touch screens, where a long
press would mark the page and the bars, and allowed with a mouse. Fields still take typing."""
from common import *

CHAPTER = MIXED * 10000 + 3
SELECT = "getComputedStyle(document.body).webkitUserSelect || getComputedStyle(document.body).userSelect"


def test(browser):
    g = browser.page(1280, 900)
    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)
    ok("with a mouse, selecting is allowed by default", g.evaluate(SELECT) != "none", g.evaluate(SELECT))

    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings-form details').forEach(d => d.open = true)")
    ok("the setting is in the reader, under Screen and keys",
       g.locator("#settings [data-group=screen] [data-setting=select]").count() == 1)
    ok("and the folded group says what is chosen",
       "Text selection off on touch screens" in g.inner_text("#settings [data-group=screen] .group-summary"))
    tops = g.evaluate("[...document.querySelectorAll('#settings [data-setting=select] .choices span')].map(s => Math.round(s.getBoundingClientRect().top))")
    ok("its three choices fit on one row", len(tops) == 3 and len(set(tops)) == 1, tops)
    g.check("#settings-form input[name='select'][value='off']", force=True)
    g.wait_for_function("document.documentElement.dataset.select === 'off'")
    ok("switched off, nothing in the reader can be selected", g.evaluate(SELECT) == "none", g.evaluate(SELECT))
    field = g.evaluate("(() => { const f = document.querySelector('#settings-form input'); const s = getComputedStyle(f); return s.webkitUserSelect || s.userSelect })()")
    ok("but fields still take typing", field != "none", field)
    ok("and it is kept on this device", cookie(g, "select") == "off")
    g.click("#settings [data-close]")

    elsewhere = browser.page(1280, 900)
    elsewhere.goto(APP + "/")
    ok("pages outside the reader are not changed", elsewhere.evaluate(SELECT) != "none")

    phone = browser.browser.new_context(viewport={"width": 390, "height": 844}, has_touch=True, **({"is_mobile": True} if BROWSER == "chromium" else {}))
    p = phone.new_page()
    phone.add_cookies([{"name": "mangarove_open_ok", "value": "1", "url": APP}])
    p.goto(APP + f"/r/{CHAPTER}")
    reader_ready(p)
    if p.evaluate("matchMedia('(pointer: coarse)').matches"):
        ok("on a touch screen, selecting is off by default", p.evaluate(SELECT) == "none", p.evaluate(SELECT))
        held = "(() => { const p = document.querySelector('#strip img'), r = p.getBoundingClientRect(); return document.elementFromPoint(r.x + 50, Math.max(r.y, 0) + 200) === p })()"
        ok("nor does holding a page reach the picture, to save it", not p.evaluate(held))
        p.touchscreen.tap(195, 420)
        ok("a tap still shows and hides the bars", p.evaluate("document.documentElement.classList.contains('immersed')"))
        phone.add_cookies([{"name": "mangarove_select", "value": "on", "url": APP}])
        p.reload()
        reader_ready(p)
        ok("unless it is allowed in the settings", p.evaluate(SELECT) != "none", p.evaluate(SELECT))
        ok("and then the picture can be held again", p.evaluate(held))
    phone.close()


if __name__ == "__main__":
    run(test)
