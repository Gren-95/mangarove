"""Pages that have not loaded keep about the room they will need, so scrolling fast through them
stays in the chapter: tall pages of a long strip, and short slices, which shrink when they load."""
from common import *

START = MIXED * 10000 + 31  # the first unread chapter, 5 pages like the next ones
WHERE = "+location.pathname.split('/').pop()"
SEEN = """(() => { const p = document.elementFromPoint(innerWidth / 2, innerHeight / 2)?.closest('.page');
  return p && [+p.closest('.part').dataset.id, [...p.parentElement.querySelectorAll('.page')].indexOf(p)]; })()"""


def strip(browser, height, free):
    """A reader whose pages are 720 by `height`. Only the first `free` come; the others wait for release()."""
    picture = f'<svg xmlns="http://www.w3.org/2000/svg" width="720" height="{height}"><rect width="720" height="{height}" fill="#456"/></svg>'
    p, held, state = browser.page(390, 844), [], {"free": free}

    def answer(route):
        if state["free"] > 0:
            state["free"] -= 1
            route.fulfill(content_type="image/svg+xml", body=picture)
        else:
            held.append(route)

    def release():
        state["free"] = 10 ** 6
        while held:
            held.pop().fulfill(content_type="image/svg+xml", body=picture)

    p.route("**/img/**", answer)
    # As on a first visit: the server does not know the sizes of the pages yet.
    def unsized(route):
        reply = route.fetch()
        body = re.sub(r'<img class="page( wide)?"([^>]*?) width="\d+" height="\d+"', r'<img class="page unsized"\2', reply.text())
        route.fulfill(response=reply, body=re.sub(r' data-shape="[^"]*"', "", body))
    p.route(re.compile(r"/(r|part)/\d+$"), unsized)
    p.goto(APP + f"/r/{START}", wait_until="domcontentloaded")
    until(p, lambda: p.locator(".page.unsized").count() > 0 and p.locator(".page:not(.unsized)").count() >= free)
    p.wait_for_timeout(200)
    return p, release


def test(browser):
    # Tall pages: two came, the rest of the chapter did not
    p, release = strip(browser, 5000, 2)
    share = p.evaluate("(() => { const all = [...document.querySelector('.part').querySelectorAll('.page')].map(x => x.getBoundingClientRect().height); return all[4] / all[0]; })()")
    ok("a page that has not come is as tall as those that did", 0.8 < share < 1.25, round(share, 2))
    p.mouse.move(195, 400)
    for _ in range(14):  # about 10,000 of the 13,500 pixels of the chapter
        p.mouse.wheel(0, 700)
        p.wait_for_timeout(40)
    ok("scrolling fast past pages that did not load stays in the chapter", p.evaluate(WHERE) == START, (p.evaluate(WHERE), p.evaluate(SEEN)))
    before = p.evaluate(SEEN)
    release()
    until(p, lambda: p.locator(".part:first-child .page.unsized").count() == 0)
    p.wait_for_timeout(300)
    ok("and the page in sight stays once they come", p.evaluate(SEEN) == before, (before, p.evaluate(SEEN)))
    p.context.close()

    # Short slices: far less than a screen each
    p, release = strip(browser, 300, 0)
    p.mouse.move(195, 400)
    p.mouse.wheel(0, 2300)
    p.wait_for_timeout(300)
    before = p.evaluate(SEEN)
    release()
    until(p, lambda: p.locator(".part:first-child .page.unsized").count() == 0)
    p.wait_for_timeout(300)
    after = p.evaluate(SEEN)
    ok("pages that turn out short do not pull the next ones under the eye", before and after == before, (before, after))


run(test)
