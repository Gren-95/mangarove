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
    wheel(g, -60, 4)
    ok("scrolling up shows them", not g.evaluate(HIDDEN))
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


run(test)
