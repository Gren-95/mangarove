"""Going back to a page shows what changed meanwhile, also when the change was made elsewhere:
another device, work in the background, the Telegram bot. Not only by this browser."""
from common import *

POST = """([path, body]) => fetch(path, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'},
                                    body: JSON.stringify(body)}).then(r => r.status)"""


def test(browser):
    g = browser.page()
    other = browser.page()  # another device: its own storage, so this browser is never told
    g.goto(APP + "/m/10")
    chapter = int(g.get_attribute("#chapters .chapter:not([data-read])", "data-id"))
    made = g.evaluate("document.documentElement.dataset.changes")
    ok("a page says how many changes it was made after", made is not None and made.isdigit(), made)
    g.goto(APP + "/history")
    other.goto(APP + "/settings")
    ok("another device marks a chapter read", other.evaluate(POST, [at("/api/chapters"), {"ids": [chapter], "action": "read"}]) < 300)
    g.go_back()
    g.wait_for_url("**/m/10")
    until(g, lambda: g.locator(f"#chapters .chapter[data-id='{chapter}'][data-read]").count() == 1, 8)
    ok("back on the title, the chapter shows read", g.locator(f"#chapters .chapter[data-id='{chapter}'][data-read]").count() == 1)
    ok("because the copy kept on going back saw it was out of date", (g.evaluate("sessionStorage.getItem('stale-reload')") or "").endswith("/m/10"))
    other.evaluate(POST, [at("/api/chapters"), {"ids": [chapter], "action": "unread"}])

    # Nothing changed: going back does not load the page again.
    g.reload()
    g.goto(APP + "/history")
    g.go_back()
    g.wait_for_url("**/m/10")
    g.evaluate("window.stillHere = true")
    g.wait_for_timeout(1200)
    ok("unchanged, it is not loaded again", g.evaluate("window.stillHere === true"))


run(test)
