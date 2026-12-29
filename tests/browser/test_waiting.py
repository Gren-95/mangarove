"""What takes a while shows that it goes on: the button pressed, a page that is slow to open, the
reader's pages, and parts that fill in later. What is quick shows nothing, so nothing flickers."""
from common import *

# Notes what was seen, also on a page that is left right after.
WATCH = """() => new MutationObserver((all) => { for (const { target } of all) {
  if (target.id === 'opening' && !target.hidden) sessionStorage.setItem('saw-bar', '1');
  if (target.matches('button[aria-busy=true]')) sessionStorage.setItem('saw-busy', getComputedStyle(target.querySelector('svg') ?? target, target.querySelector('svg') ? null : '::before').animationName);
} }).observe(document.documentElement, { attributes: true, subtree: true, attributeFilter: ['hidden', 'aria-busy'] })"""


def saw(g, what):
    return g.evaluate(f"sessionStorage.getItem('saw-{what}')")


def test(browser):
    g = browser.page()
    g.goto(APP + f"/m/{MIXED}")
    g.evaluate(WATCH)
    button = g.locator(".chapter button[data-act]:visible, .chapter button:visible").first
    button.click()
    g.wait_for_timeout(500)
    ok("a quick change shows no spinner", saw(g, "busy") is None, saw(g, "busy"))

    mock("/__control", {"slow_writes": 1})
    g.goto(APP + f"/m/{MIXED}")
    g.evaluate(WATCH)
    g.evaluate("""() => { const b = document.createElement('button'); b.id = 'try'; b.textContent = 'Try'; b.className = 'fixed top-0 left-0 z-50';
      b.onclick = () => post(at('/api/chapters'), { ids: [%d], action: 'bookmark' }); document.body.append(b); }""" % (MIXED * 10000 + 3))
    g.click("#try")
    ok("a slow one shows it on the button pressed", until(g, lambda: g.locator("#try[aria-busy=true]").count() == 1, 2))
    ok("as a ring that turns", saw(g, "busy") == "spin", saw(g, "busy"))
    ok("until the answer is there", until(g, lambda: g.locator("#try[aria-busy]").count() == 0, 5))
    mock("/__control", {"slow_writes": 0})

    # Opening a page: quick without the bar, slow with it.
    g.evaluate("sessionStorage.removeItem('saw-bar')")
    g.evaluate(WATCH)
    g.click("aside a[href$='/settings']")
    g.wait_for_url("**/settings")
    ok("a page that opens at once shows no bar", saw(g, "bar") is None)
    g.evaluate(WATCH)
    g.evaluate("location.hash = ''; document.querySelector('aside a[href*=\"#about\"]').click()")
    g.wait_for_timeout(400)
    ok("nor does a link within the page", not g.locator("#opening").is_visible())
    slow = MIXED + 1
    g.goto(APP + f"/m/{slow}")
    g.evaluate(WATCH)
    mock("/__control", {"pages_delay": 1.5})
    link = g.locator(f"a[href*='/r/{slow}']:visible").first
    link.click(no_wait_after=True)
    g.wait_for_url("**/r/**", timeout=15000)
    mock("/__control", {"pages_delay": 0})
    ok("a slow one shows a bar at the top meanwhile", saw(g, "bar") == "1")
    reader_ready(g)
    ok("which is gone on the page that came", not g.locator("#opening").is_visible())

    # The reader: pages not here yet have a spinner, those that are have none.
    look = "(p) => getComputedStyle(p).backgroundImage.startsWith('url')"
    g.wait_for_function("document.querySelector('.page')?.naturalWidth > 0")
    ok("a page that is in has no spinner behind it", not g.locator(".page").first.evaluate(look))
    ok("one still to come has", g.locator(".page").first.evaluate("(p) => { p.dataset.src = 'x'; const is = getComputedStyle(p).backgroundImage.startsWith('url'); delete p.dataset.src; return is; }"))
    ok("nothing says the next chapter is coming once it is there", until(g, lambda: not g.locator("#coming").is_visible()))


run(test)
