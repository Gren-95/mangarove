"""Tap to scroll in the long strip: chosen in the reader's settings; the lower half of the screen goes on,
near the top goes back, in between is for the bars; quick taps add up instead of zooming."""
from common import *

HIDDEN = "document.documentElement.classList.contains('immersed')"


def test(browser):
    phone = browser.browser.new_context(viewport={"width": 390, "height": 800}, has_touch=True, bypass_csp=True, **({"is_mobile": True} if BROWSER == "chromium" else {}))
    phone.add_cookies([{"name": "mangarove_hints", "value": "seen", "url": APP}])
    p = phone.new_page()
    y = lambda: p.evaluate("scrollY")

    def tap(at, wait=900):
        p.touchscreen.tap(195, at)
        p.wait_for_timeout(wait)

    p.goto(APP + f"/r/{BIG * 10000 + 1}")
    reader_ready(p)
    start = y()
    tap(700)
    ok("unless chosen, a tap near the bottom only hides the bars", abs(y() - start) < 2 and p.evaluate(HIDDEN), y() - start)
    tap(400)

    p.click("[data-open='settings']")
    p.click("#reader-tab-scroll")
    p.check("#settings-form input[name='tap'][value='scroll']", force=True)
    ok("the setting says where to tap once chosen", p.is_visible(".tap-note"))
    ok("and it is kept on this device", cookie(p, "tap") == "scroll")
    p.click("#settings [data-close]")
    p.wait_for_timeout(300)

    start = y()
    tap(650)
    ok("a tap near the bottom scrolls most of a screen on", abs(y() - start - 600) < 5, y() - start)
    ok("which hides the bars", p.evaluate(HIDDEN))
    tap(300)
    ok("a tap in between shows them, and stays there", not p.evaluate(HIDDEN) and abs(y() - start - 600) < 5)
    tap(150)
    ok("a tap near the top scrolls back", abs(y() - start) < 5, y() - start)
    ok("without the bars coming back, where they would catch the next tap", p.evaluate(HIDDEN))
    tap(450, 120)
    tap(650)
    ok("two quick taps scroll twice, and do not zoom", abs(y() - start - 1200) < 8 and not p.evaluate("document.getElementById('strip').classList.contains('zoomed')"), y() - start)

    # A chapter leaving or coming above moves the page during the glide
    before = y()
    p.touchscreen.tap(195, 650)
    p.evaluate("scrollBy(0, -100)")
    p.wait_for_timeout(700)
    ok("a correction of the place during the glide does not cut it short", abs(y() - before - 500) < 8, y() - before)

    p.evaluate("document.getElementById('auto').click()")
    p.wait_for_timeout(300)
    before = y()
    tap(650)
    ok("a tap that stops the scrolling by itself does only that", p.evaluate("document.getElementById('autoscroll').hidden") and y() - before < 100, y() - before)

    p.evaluate("document.documentElement.dataset.mode = 'single'")
    ok("paged reading, with taps of its own, does not offer it", p.evaluate("getComputedStyle(document.querySelector('[data-setting=tap]')).display") == "none")
    phone.close()


if __name__ == "__main__":
    run(test)
