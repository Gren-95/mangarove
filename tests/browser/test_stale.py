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


    # The library page too says how many changes it was made after, so going back to it unchanged
    # keeps it as it was (a page in the browser's memory), instead of loading it every time.
    g.goto(APP + "/")
    made = g.evaluate("document.documentElement.dataset.changes")
    now = g.evaluate("([p]) => fetch(p).then(r => r.text())", [at("/api/changes")])
    ok("the library says the server's count of changes", made == now.strip(), (made, now))

    # Back to the app after a while elsewhere (a phone switching apps), with a change meanwhile.
    g.goto(APP + "/m/10")
    chapter = int(g.get_attribute("#chapters .chapter:not([data-read])", "data-id"))
    g.evaluate("""() => { Object.defineProperty(document, 'hidden', {value: true, configurable: true});
                         document.dispatchEvent(new Event('visibilitychange')); window.stillHere = true; }""")
    other.evaluate(POST, [at("/api/chapters"), {"ids": [chapter], "action": "read"}])
    g.wait_for_timeout(5300)
    g.evaluate("""() => { Object.defineProperty(document, 'hidden', {value: false, configurable: true});
                         document.dispatchEvent(new Event('visibilitychange')); }""")
    until(g, lambda: g.locator(f"#chapters .chapter[data-id='{chapter}'][data-read]").count() == 1, 8)
    ok("coming back to the app, a change made meanwhile shows", g.locator(f"#chapters .chapter[data-id='{chapter}'][data-read]").count() == 1)
    other.evaluate(POST, [at("/api/chapters"), {"ids": [chapter], "action": "unread"}])

    # Back to top, and the setting that turns it off
    phone = browser.page(width=390, height=760)
    phone.goto(APP + "/")
    ok("no Back to top at the top", phone.locator("#to-top").is_hidden())
    phone.evaluate("scrollTo(0, innerHeight * 3)")
    until(phone, lambda: phone.locator("#to-top").is_visible(), 3)
    ok("far down a long page, Back to top shows", phone.locator("#to-top").is_visible())
    boxes = phone.evaluate("[document.querySelector('#to-top'), document.querySelector('nav.fixed.bottom-0')].map((e) => e.getBoundingClientRect().toJSON())")
    ok("and stays above the bottom bar", boxes[0]["bottom"] <= boxes[1]["top"], boxes)
    shot(phone, "to-top-phone")
    phone.click("#to-top")
    until(phone, lambda: phone.evaluate("scrollY") == 0, 4)
    ok("and goes back up", phone.evaluate("scrollY") == 0)
    phone.goto(APP + "/settings")
    phone.evaluate("document.getElementById('device').open = true")
    phone.click("fieldset[data-setting=totop] label:has(input[value=off])")
    phone.wait_for_timeout(500)
    phone.goto(APP + "/")
    phone.evaluate("scrollTo(0, innerHeight * 3)")
    phone.wait_for_timeout(500)
    ok("turned off in Settings, it never shows", phone.locator("#to-top").is_hidden())
    phone.goto(APP + "/settings")
    phone.evaluate("document.getElementById('device').open = true")
    phone.click("fieldset[data-setting=totop] label:has(input[value=on])")
    phone.wait_for_timeout(500)


run(test)
