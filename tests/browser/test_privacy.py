"""Private categories: their titles stay out of every page, list and feed until shown, the
server leaves them out; showing them, with and without a PIN; and blurred covers."""
import html as markup
import re
from common import *

CATEGORY = 2  # every fourth title from 2 is in it, MIXED among them
PRIVATE = list(range(2, LIBRARY_SIZE + 1, 4))
SEND = "([url, body]) => fetch((document.documentElement.dataset.base || '') + url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
PAGES = ["/", f"/?cat={CATEGORY}", "/?cat=1", "/updates", "/updates?unread=1", "/updates/status", "/history", "/not-connected", "/bookmarks",
         "/downloads", "/downloads/list", "/calendar", "/move?titles=1,2,6", "/moves", "/moves/list", "/settings", "/offline"]


def leaks(html, names):
    """Private titles a page still shows: links, covers, ids or names."""
    found = [m for m in PRIVATE if re.search(rf'(/m/{m}|/cover/{m}|data-(id|manga)="{m}")["/?]', html)]
    # Whole names only: titles outside the library can have the same name with more after it.
    return found + [name for name in names if f">{markup.escape(name, quote=False)}<" in html]


def title_names(g):
    return g.evaluate("[...document.querySelectorAll('.card')].map(c => [+c.dataset.id, c.querySelector('.title, h3, p')?.textContent.trim() || ''])")


def status(g, path):
    return g.evaluate("(path) => fetch(path, {redirect: 'manual', cache: 'no-store'}).then(r => r.status)", at(path))


def test(browser):
    g = browser.page()
    g.goto(APP + "/")
    cards = dict(title_names(g))
    ok("the library starts with every title", len(cards) == LIBRARY_SIZE, len(cards))
    # Only names that cannot be part of a title that stays in sight.
    names = [cards[m] for m in PRIVATE if cards.get(m) and not any(cards[m] in cards[o] for o in cards if o not in PRIVATE)]
    ok("there are private names to look for", len(names) >= 5, names)

    # Feeds need an address
    g.evaluate(SEND, ["/api/feeds", {"op": "new"}])
    g.goto(APP + "/settings")
    unfold(g)
    feed = g.evaluate("[...document.querySelectorAll('#feeds input[readonly]')].map(i => i.value).find(v => v.endsWith('updates.xml'))")
    base = feed.rsplit("/", 1)[0].replace(feed.split("/feed/")[0], APP)

    ok("a category becomes private", g.evaluate(SEND, ["/api/category", {"op": "private", "id": CATEGORY, "on": True}]) == 204)
    ok("Suwayomi keeps it", any(c["variables"].get("k") == "mangarove_private" for c in changes("setCategoryMeta")))

    # Every page, list and feed leaves them out
    for path in PAGES:
        g.goto(APP + path)
        found = leaks(g.content(), names)
        ok(f"{path} leaves private titles out", not found, found[:5])
    g.goto(APP + "/?q=")
    ok("the library counts without them", len(title_names(g)) == LIBRARY_SIZE - len(PRIVATE) and f"cat={CATEGORY}\"" not in g.inner_html("#shelves"))
    for path in ["/updates.xml", "/status.json"]:
        text = g.evaluate("(url) => fetch(url).then(r => r.text())", base + path)
        found = leaks(text.replace("&quot;", '"'), names)
        ok(f"the feed {path} leaves them out", not found, found[:5])
    ok("the status counts without them", g.evaluate("(url) => fetch(url).then(r => r.json())", base + "/status.json")["titles"] == LIBRARY_SIZE - len(PRIVATE))
    ok("and gives no cover of them", status(g, f"{base}/cover/{MIXED}") in (403, 404))

    # Their own pages and pictures say nothing
    chapter = MIXED * 10000 + 1
    for path in [f"/m/{MIXED}", f"/m/{MIXED}/continue", f"/m/{MIXED}/move", f"/r/{chapter}", f"/part/{chapter}", f"/r/{chapter}/source",
                 f"/cover/{MIXED}", f"/cover/{MIXED}/full", f"/img/{MIXED}/1/0?c={chapter}"]:
        ok(f"{path} is not found", status(g, path) == 404)
    g.goto(APP + f"/m/{MIXED}")
    ok("the page of a private title says only that it is out of sight", "Out of sight" in g.inner_text("main") and not leaks(g.content(), names))

    # Browse does not mark them as in the library
    g.goto(APP + "/browse")
    source = g.evaluate("document.querySelector('a[href*=\"/browse/\"]:not([href*=\"extensions\"])').getAttribute('href')")
    g.goto(APP_ROOT + source)
    marked = g.evaluate(f"{PRIVATE}.filter(m => document.querySelector(`a[href$=\"/m/${{m}}\"] .opacity-50`))")
    ok("Browse does not mark them as in the library", marked == [], marked)

    # Nothing can be undone while they are out of sight
    ok("a category stays private while they are out of sight", g.evaluate(SEND, ["/api/category", {"op": "private", "id": CATEGORY, "on": False}]) == 403)
    ok("and no PIN can be set", g.evaluate(SEND, ["/api/privacy", {"op": "pin", "pin": "1"}]) == 403)
    ok("nor can it be deleted, renamed or emptied, which would show its titles",
       [g.evaluate(SEND, ["/api/category", body]) for body in ({"op": "delete", "id": CATEGORY}, {"op": "rename", "id": CATEGORY, "name": "x"},
        {"op": "assign", "manga": PRIVATE[0], "id": CATEGORY, "on": False})] == [403, 403, 403])
    g.goto(APP + "/settings")
    unfold(g)
    shelf = g.evaluate(f"[...document.querySelectorAll('#categories li[data-id]')].map(li => +li.dataset.id)")
    boxes = g.evaluate(f"[...document.querySelectorAll('#automation input[name=categories]')].map(i => [i.type, +i.value])")
    ok("Settings leaves the private category out", CATEGORY not in shelf and [t for t, v in boxes if v == CATEGORY] in ([], ["hidden"]), (shelf, boxes))
    g.goto(APP + f"/m/{MIXED + 1}/move/{PRIVATE[0]}")
    ok("moving another title does not show a private one", "Out of sight" in g.inner_text("main") and not leaks(g.content(), names))

    g.goto(APP + f"/m/{MIXED + 1}")
    offered = g.evaluate("[...document.querySelectorAll('#title-categories input')].map(i => +i.value)")
    ok("nor does another title name the private category among its own", offered and CATEGORY not in offered, offered)

    # Showing them, without a PIN
    g.goto(APP + "/?q=")
    g.click("aside [data-open='show-private']")
    ok("no PIN is asked for when none is set", g.locator("#show-private input[name='pin']").count() == 0)
    with g.expect_navigation():
        g.click("#show-private-form button:not([type])")
    ok("Show private brings them back", len(title_names(g)) == LIBRARY_SIZE and g.locator("aside [data-privacy='hide']").count() == 1)
    ok("their pages open again", status(g, f"/m/{MIXED}") == 200 and status(g, f"/cover/{MIXED}") == 200)
    shown = [c for c in g.context.cookies() if c["name"] == "mangarove_shown"]
    ok("for this visit: the cookie ends with the browser, and scripts cannot read it", shown and shown[0]["expires"] == -1 and shown[0]["httpOnly"], shown)
    with g.expect_navigation():
        g.click("aside [data-privacy='hide']")
    ok("Hide private puts them out of sight again", len(title_names(g)) == LIBRARY_SIZE - len(PRIVATE))
    g.context.add_cookies([{"name": "mangarove_shown", "value": "9999999999.00", "domain": "127.0.0.1", "path": BASE or "/"}])
    g.reload()
    ok("a made-up cookie shows nothing", len(title_names(g)) == LIBRARY_SIZE - len(PRIVATE))

    # With a PIN
    g.evaluate(SEND, ["/api/privacy", {"op": "show", "minutes": 0}])
    g.goto(APP + "/settings#privacy")
    g.locator("#privacy").scroll_into_view_if_needed()
    shot(g, "privacy-settings")
    g.fill("#pin-form input[name='pin']", "2468")
    with g.expect_navigation():
        g.click("#pin-form button:not([type])")
    saved = [c for c in changes("setGlobalMeta") if c["variables"].get("k") == "mangarove_pin" or "mangarove_pin" in str(c["variables"])]
    ok("the PIN is kept in Suwayomi, hashed", saved and "2468" not in str(saved[-1]["variables"]), saved[-1:])
    g.evaluate(SEND, ["/api/privacy", {"op": "hide"}])
    g.goto(APP + "/?q=")
    g.click("aside [data-open='show-private']")
    shot(g, "privacy-dialog")
    g.fill("#show-private input[name='pin']", "1111")
    g.click("#show-private-form button:not([type])")
    g.wait_for_selector("#show-private-error:not([hidden])")
    ok("a wrong PIN is refused", "not right" in g.inner_text("#show-private-error") and len(title_names(g)) == LIBRARY_SIZE - len(PRIVATE))
    g.fill("#show-private input[name='pin']", "2468")
    g.check("#show-private input[name='minutes'][value='15']", force=True)
    with g.expect_navigation():
        g.click("#show-private-form button:not([type])")
    shown = [c for c in g.context.cookies() if c["name"] == "mangarove_shown"]
    ok("the right PIN shows them, for 15 minutes", len(title_names(g)) == LIBRARY_SIZE and shown and 800 < shown[0]["expires"] - time.time() < 1000, shown)

    # Blurred covers: off, always, or by a switch in the menu
    cover_filter = "getComputedStyle(document.querySelector('.card img')).filter"
    ok("covers are not blurred at first, and the menu has no switch for it", g.evaluate(cover_filter) == "none" and g.locator("aside [data-blur-switch]").is_hidden())
    g.goto(APP + "/settings")
    unfold(g)
    g.locator("label:has(input[name=blur][value=on])").click()
    g.goto(APP + "/")
    ok("On blurs every cover, still without a switch", "blur" in g.evaluate(cover_filter) and g.locator("aside [data-blur-switch]").is_hidden())
    g.goto(APP + "/settings")
    unfold(g)
    g.locator("label:has(input[name=blur][value=manual])").click()
    ok("Switch in the menu puts the switch in the menu at once", g.locator("aside [data-blur-switch]").is_visible())
    g.goto(APP + "/")
    ok("and leaves covers clear until it is used", g.evaluate(cover_filter) == "none")
    g.click("aside [data-blur-switch]")
    blur = g.evaluate(cover_filter)
    ok("the switch blurs them at once, and is kept", "blur" in blur and cookie(g, "blurnow") == "on" and cookie(g, "blur") == "manual", blur)
    g.reload()
    ok("also on the next page", "blur" in g.evaluate(cover_filter) and g.get_attribute("aside [data-blur-switch]", "aria-pressed") == "true")
    g.click("aside [data-blur-switch]")
    ok("and turns it off", g.evaluate(cover_filter) == "none")
    g.goto(APP + "/settings")
    unfold(g)
    g.locator("label:has(input[name=blur][value=off])").click()
    g.goto(APP + "/")
    ok("Off takes the switch away again", g.locator("aside [data-blur-switch]").is_hidden() and g.evaluate(cover_filter) == "none")

    # Back as it was, then too many wrong PINs
    ok("no PIN again", g.evaluate(SEND, ["/api/privacy", {"op": "pin", "pin": ""}]) == 204)
    g.evaluate(SEND, ["/api/privacy", {"op": "pin", "pin": "1357"}])
    g.evaluate(SEND, ["/api/privacy", {"op": "hide"}])
    tries = [g.evaluate(SEND, ["/api/privacy", {"op": "show", "pin": "0000", "minutes": 0}]) for _ in range(6)]
    # One wrong PIN was tried above already.
    ok("after five wrong PINs it waits, even for the right one", tries[:4] == [403] * 4 and tries[4:] == [429, 429]
       and g.evaluate(SEND, ["/api/privacy", {"op": "show", "pin": "1357", "minutes": 0}]) == 429, tries)
    mock("/__reset", {})


run(test)
