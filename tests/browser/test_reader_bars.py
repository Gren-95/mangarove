"""The reader's bars follow the reader's own scrolling, not pages above that load late or chapters
that leave the page; and pulling at the top of the page does not load it again."""
from common import *

HIDDEN = "document.documentElement.classList.contains('immersed')"
# The page in the middle of the screen, and a page above it that turns out taller once it has loaded
MIDDLE = "[...document.querySelectorAll('.page')].find(p => { const r = p.getBoundingClientRect(); return r.top <= innerHeight / 2 && r.bottom > innerHeight / 2; })"
GROW = f"(() => {{ window.held = {MIDDLE}; window.before = held.getBoundingClientRect().top; window.beforeY = scrollY; document.querySelector('.page').style.height = (document.querySelector('.page').offsetHeight + 3000) + 'px'; }})()"


def wheel(g, step, times):
    for _ in range(times):
        g.mouse.wheel(0, step)
        g.wait_for_timeout(40)
    g.wait_for_timeout(150)


def grow(g):
    """Makes a page above the view taller; the browser keeps the view in place by scrolling."""
    g.evaluate(GROW)
    g.wait_for_timeout(200)
    return g.evaluate("[Math.abs(held.getBoundingClientRect().top - before) < 2, scrollY - beforeY > 2900]") == [True, True]


def test(browser):
    g = browser.page(390, 844)
    g.goto(APP + f"/r/{BIG * 10000 + 1}")
    reader_ready(g)
    g.mouse.move(195, 400)
    ok("pulling at the top does not load the page again", g.evaluate("getComputedStyle(document.documentElement).overscrollBehaviorY") == "none")

    wheel(g, 400, 5)
    ok("scrolling down hides the bars", g.evaluate(HIDDEN))
    # Kept but invisible, they returned on iPhones without their text (not seen in the browsers here).
    ok("and takes them out of the page, so they are drawn anew", g.evaluate("[...document.querySelectorAll('.bar')].map(b => getComputedStyle(b).display)") == ["none", "none"])
    wheel(g, -60, 4)
    ok("scrolling up shows them", not g.evaluate(HIDDEN))
    ok("with the title and the chapter", all(g.locator(f"#top {part}").is_visible() and g.locator(f"#top {part}").inner_text().strip() for part in ("h1", "#where")))
    ok("a page above loads taller, the view stays", grow(g))
    ok("and the bars stay shown", not g.evaluate(HIDDEN))
    wheel(g, -5, 6)
    ok("slowly up, they are still shown", not g.evaluate(HIDDEN))
    wheel(g, 5, 6)
    ok("slowly down hides them", g.evaluate(HIDDEN))
    wheel(g, -5, 6)
    ok("slowly up shows them again", not g.evaluate(HIDDEN))

    # Far down without a rest, then a rest: the chapters behind leave the page
    for _ in range(12):
        g.mouse.wheel(0, 2500)
        g.wait_for_timeout(60)
    held = g.evaluate("document.querySelectorAll('.part').length")
    g.wait_for_function(f"document.querySelectorAll('.part').length < {held}", timeout=5000)
    g.wait_for_timeout(200)
    ok("chapters leaving the page do not bring the bars back", g.evaluate(HIDDEN))
    wheel(g, -20, 2)
    ok("scrolling up after a long way down shows the bars", not g.evaluate(HIDDEN))
    ok("with the chapter's name", g.evaluate("document.getElementById('where').textContent") != "")

    # On a touch screen: the name is part of the bar, not a layer of its own, and stays clear of the buttons.
    phone = browser.browser.new_context(viewport={"width": 390, "height": 844}, has_touch=True, bypass_csp=True, **({"is_mobile": True} if BROWSER == "chromium" else {}))
    phone.add_cookies([{"name": "mangarove_hints", "value": "seen", "url": APP}])
    p = phone.new_page()
    p.goto(APP + f"/r/{BIG * 10000 + 1}")
    reader_ready(p)
    if p.evaluate("matchMedia('(pointer: coarse)').matches"):
        ok("on a phone the title and chapter are drawn with the bar", p.evaluate("[...document.querySelectorAll('#top h1, #where')].map(e => getComputedStyle(e).overflow)") == ["visible", "visible"])
        shot(p, "reader-bar-phone")
        p.evaluate("document.querySelector('#top h1').textContent = 'A very long name that goes on and on past every button there is '.repeat(3)")
        shot(p, "reader-bar-phone-long")
        over = p.evaluate("[...document.querySelectorAll('#top > button')].every(b => { const r = b.getBoundingClientRect(); return b.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)) })")
        ok("a long name stays under the buttons, and the page does not get wider", over and p.evaluate("document.documentElement.scrollWidth <= innerWidth"))
    phone.close()


run(test)
