"""A first start: Suwayomi out of reach names its address and the usual reasons; an empty library
leads to Browse; no sources says how to add them; the reader explains itself once."""
import time

from common import *


def test(browser):
    g = browser.page(hints=True)
    mock("/__control", {"down": True})
    # The library is served from memory meanwhile; a title's page asks Suwayomi.
    g.goto(APP + f"/m/{MIXED}")
    text = g.inner_text("main")
    ok("Suwayomi out of reach: says so, with the address it asked and why that happens",
       "cannot reach Suwayomi" in g.inner_text("h1") and MOCK.split("//")[1] in text and "SUWAYOMI_URL" in text, text[:200])
    mock("/__control", {"down": False, "empty_library": True})
    # Saving a note (here an empty one) makes Mangarove fetch the library again.
    g.evaluate("(id) => fetch('/api/note', {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify({id, note: ''})})", MIXED)
    g.goto(APP + "/?q=")
    ok("an empty library leads to Browse", g.locator("#welcome a[href$='/browse']").is_visible() and "backup" in g.inner_text("#welcome"))
    mock("/__control", {"empty_library": False, "no_sources": True})
    g.goto(APP + "/browse")
    ok("no sources says how to add them", "No sources yet" in g.inner_text("#no-sources") and "extension" in g.inner_text("#no-sources"))
    mock("/__control", {"no_sources": False})

    g.goto(APP + f"/r/{MIXED * 10000 + 3}")
    reader_ready(g)
    ok("the reader explains itself the first time", g.locator("#reader-hints").is_visible() and "page count" in g.inner_text("#reader-hints"))
    g.click("#hints-done")
    g.reload()
    reader_ready(g)
    ok("and only once", g.locator("#reader-hints").count() == 0)
    ok("put away, it is kept in a cookie", cookie(g, "hints") == "seen")
    g.evaluate("localStorage.removeItem('reader-hints')")
    g.reload()
    reader_ready(g)
    ok("so the page leaves it out, also without what the browser kept itself", g.locator("#reader-hints").count() == 0)
    kept = {c["name"]: c for c in g.context.cookies()}
    ok("the server sends the cookies scripts wrote again, so Safari keeps them longer than a week",
       "mangarove_renewed" in kept and kept["mangarove_hints"]["expires"] > time.time() + 300 * 86400, list(kept))
    ok("no warning about a login when Mangarove only listens on this machine", g.locator("#open-warning").count() == 0)


run(test)
