"""The reader's settings: a sheet at the bottom on phones and a panel under the gear elsewhere, one part
at a time in tabs, with the page in sight so a change shows at once."""
from common import *

TABS = ["pages", "light", "images", "scroll", "screen", "more"]
BOX = "(() => { const r = document.getElementById('settings').getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom] })()"


def panels(p):
    return p.evaluate("[...document.querySelectorAll('#settings [role=tabpanel]')].filter(e => e.offsetParent).map(e => e.id.replace('reader-panel-', ''))")


def test(browser):
    for lang in ("en", "de", "ru"):
        phone = browser.browser.new_context(viewport={"width": 375, "height": 740}, has_touch=True, bypass_csp=True, device_scale_factor=2, **({"is_mobile": True} if BROWSER == "chromium" else {}))
        phone.add_cookies([{"name": f"mangarove_{k}", "value": v, "url": APP} for k, v in {"hints": "seen", "lang": lang, "tap": "scroll", "theme": "dark"}.items()])
        p = phone.new_page()
        p.goto(APP + f"/r/{BIG * 10000 + 1}")
        reader_ready(p)
        p.click("[data-open='settings']")
        p.wait_for_timeout(300)
        for tab in TABS:
            p.click(f"#reader-tab-{tab}")
            ok(f"{lang}: the {tab} tab shows its part alone", panels(p) == [tab], panels(p))
            left, top, right, bottom = p.evaluate(BOX)
            ok("at the lower edge, with a good part of the page in sight", left == 0 and right == 375 and abs(bottom - 740) < 1 and top > 740 * .3, top)
            wide = p.evaluate("[...document.querySelectorAll('.sheet-body, .sheet .choices, .sheet .choices span, .sheet-head, #reader-tabs, #reader-tabs span')].filter(e => e.offsetParent && e.scrollWidth > e.clientWidth + 1).map(e => e.className + e.textContent)")
            ok("nothing is cut off", not wide, wide)
            shot(p, f"sheet-{lang}-{tab}")
        ok("no setting about keys on a touch screen", not p.is_visible("#settings [data-open=keys]"))
        p.click("#reader-tab-pages")
        p.check("#settings-form input[name='gap'][value='large']", force=True)
        ok("a change shows on the page behind", p.evaluate("document.documentElement.dataset.gap") == "large" and p.evaluate("document.getElementById('settings').open"))
        p.touchscreen.tap(180, 100)
        p.wait_for_timeout(200)
        ok("a tap on the page puts them away", not p.evaluate("document.getElementById('settings').open"))
        phone.close()

    g = browser.page(1280, 800)
    g.goto(APP + f"/r/{BIG * 10000 + 1}")
    reader_ready(g)
    g.click("[data-open='settings']")
    g.wait_for_timeout(300)
    shot(g, "sheet-desktop")
    left, top, right, bottom = g.evaluate(BOX)
    ok("on a large screen, a panel at the right, under the bar", left > 800 and top >= 55 and bottom < 800, [left, top, right, bottom])
    g.focus("#reader-tab-pages")
    g.keyboard.press("ArrowRight")
    ok("the arrow keys go through the tabs", panels(g) == ["light"] and g.evaluate("document.activeElement.id") == "reader-tab-light")
    g.keyboard.press("ArrowLeft")
    g.keyboard.press("ArrowLeft")
    ok("and round", panels(g) == ["more"])


if __name__ == "__main__":
    run(test)
