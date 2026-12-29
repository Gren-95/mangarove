"""Pages passed before they had loaded: they load later, much taller than their placeholder, and the
reader stays where it was, also in Safari, which does not hold the view by itself. And a chapter
finished here is marked as read in both chapter lists."""
import re
from common import *

START = MIXED * 10000 + 31  # the first unread chapter
TALL = '<svg xmlns="http://www.w3.org/2000/svg" width="720" height="5000"><rect width="720" height="5000" fill="#456"/></svg>'
PLACE = """(() => { const mid = innerHeight / 2;
  const p = [...document.querySelectorAll('.page')].find(p => { const r = p.getBoundingClientRect(); return r.top <= mid && r.bottom > mid; });
  return p && [+p.closest('.part').dataset.id, [...p.parentElement.querySelectorAll('.page')].indexOf(p), Math.round(p.getBoundingClientRect().top)] })()"""
CHAPTER = "+location.pathname.split('/').pop()"


def test(browser):
    phone = browser.browser.new_context(viewport={"width": 390, "height": 800}, has_touch=True, bypass_csp=True, service_workers="block")
    phone.add_cookies([{"name": "mangarove_hints", "value": "seen", "url": APP}])
    p = phone.new_page()
    p.on("pageerror", lambda e: browser.errors.append(str(e)[:200]))
    waiting, state = [], {"held": True}

    def image(route):
        if state["held"]:
            waiting.append(route)
        else:
            route.fulfill(content_type="image/svg+xml", body=TALL)

    def unsized(route):
        """The chapter as the server sends it when it does not know the size of any page."""
        reply = route.fetch()
        html = re.sub(r'<img class="page[^"]*"', '<img class="page unsized"', reply.text())
        html = re.sub(r'(<img class="page unsized"[^>]*?) width="\d+" height="\d+"', r"\1", html)
        route.fulfill(response=reply, body=html)

    p.route("**/img/**", image)
    p.route("**/part/**", unsized)
    p.route(re.compile(r"/r/\d+$"), unsized)
    p.goto(APP + f"/r/{START}", wait_until="domcontentloaded", timeout=8000)
    until(p, lambda: "/" in (p.text_content("#count") or ""))
    p.evaluate("dispatchEvent(new Event('touchmove'))")  # a real gesture: only then is reading counted

    # On through a few chapters while nothing loads
    target = START + 3
    def on():
        p.evaluate("scrollBy(0, 500)")
        p.wait_for_timeout(60)
        return p.evaluate(CHAPTER) >= target
    until(p, on, 15)
    p.evaluate("scrollBy(0, 1000)")
    p.wait_for_timeout(600)
    before = p.evaluate(PLACE)
    ok("scrolled on past pages that had not loaded", before[0] >= target and p.evaluate("document.querySelector('.page').classList.contains('unsized')"), before)

    # Now they come
    state["held"] = False
    for route in waiting:
        route.fulfill(content_type="image/svg+xml", body=TALL)
    until(p, lambda: p.evaluate("!document.querySelector('.page.unsized')"), 15)
    p.wait_for_timeout(500)
    after = p.evaluate(PLACE)
    ok("the pages above loaded taller, and the reader is still at the same page", after[:2] == before[:2] and abs(after[2] - before[2]) < 3, (before, after))
    ok("the address is still that chapter", p.evaluate(CHAPTER) == before[0], p.evaluate(CHAPTER))

    # Reading on to the end of this chapter
    current = before[0]
    def finish_it():
        p.evaluate("scrollBy(0, 1500)")
        p.wait_for_timeout(60)
        return p.evaluate(CHAPTER) > current
    until(p, finish_it, 15)
    p.evaluate("scrollBy(0, 900)")
    p.wait_for_timeout(500)
    marks = p.evaluate(f"['toc', 'drawer-toc'].map(l => document.querySelector(`#${{l}} [href$='/r/{current}']`).hasAttribute('data-read'))")
    ok("a chapter finished here is marked as read in the side list and the drawer", marks == [True, True], marks)
    p.evaluate("document.documentElement.classList.remove('immersed')")
    p.click("#count")
    p.wait_for_timeout(400)
    shot(p, "drawer-read")
    look = p.evaluate(f"['{current}', '{current + 3}'].map(id => {{ const a = document.querySelector(`#drawer-toc [href$='/r/${{id}}']`); return [getComputedStyle(a).color, getComputedStyle(a, '::after').content !== 'none'] }})")
    ok("where read chapters look different: dimmer, with a tick", look[0][0] != look[1][0] and look[0][1] and not look[1][1], look)


run(test)
