"""Rows that hold many buttons still fit on a phone: category names are shown whole in Settings, and
the two buttons that delete downloads stay side by side."""
from common import *


def test(browser):
    phone = browser.browser.new_context(viewport={"width": 390, "height": 844}, has_touch=True, **({"is_mobile": True} if BROWSER == "chromium" else {}))
    g = phone.new_page()
    phone.add_cookies([{"name": "mangarove_open_ok", "value": "1", "url": APP}])

    g.goto(APP + "/settings")
    g.evaluate("document.getElementById('categories').open = true")
    names = g.evaluate("""[...document.querySelectorAll('#categories li[data-id] > span.truncate')]
        .map(s => [s.textContent, s.scrollWidth <= s.clientWidth + 1])""")
    g.locator("#categories").scroll_into_view_if_needed()
    shot(g, "phone-categories")
    ok("category names are shown whole", names and all(whole for _, whole in names), names)
    rows = g.evaluate("""[...document.querySelectorAll('#categories li[data-id]')].map(li => {
        const r = li.getBoundingClientRect();
        return [...li.querySelectorAll('button')].every(b => { const x = b.getBoundingClientRect(); return x.left >= r.left - 1 && x.right <= r.right + 1 })
    })""")
    ok("and every button stays inside its row", rows and all(rows), rows)
    sizes = g.evaluate("[...document.querySelectorAll('#categories li[data-id] button')].map(b => Math.min(b.offsetWidth, b.offsetHeight))")
    ok("big enough for a thumb", min(sizes) >= 44, min(sizes))

    g.goto(APP + "/downloads")
    g.click("[data-open=downloads-more]")
    ok("deleting downloads is behind one button", g.locator("#downloads-more [data-prune]:visible").count() == 2)
    g.click("#downloads-more [data-close]")
    ok("and the page is no wider than the phone", g.evaluate("document.documentElement.scrollWidth <= innerWidth"))

    # A title's page: the bar with Back is clear over the cover's glow and solid over the chapters.
    g.goto(APP + f"/m/{MIXED}")
    colour = "getComputedStyle(document.querySelector('.title-bar')).backgroundColor"
    # The first frames can take WebKit seconds here, so wait for each state.
    clear = until(g, lambda: g.evaluate(colour) == "rgba(0, 0, 0, 0)")
    g.evaluate("scrollTo(0, 1500)")
    solid = until(g, lambda: g.evaluate(f"{colour} === getComputedStyle(document.body).backgroundColor"))
    ok("the bar on a title's page turns solid when the list scrolls under it", clear and solid, (clear, g.evaluate(colour)))
    ok("and nothing is wider than the phone", g.evaluate("document.documentElement.scrollWidth <= innerWidth"))
    phone.close()


if __name__ == "__main__":
    run(test)
