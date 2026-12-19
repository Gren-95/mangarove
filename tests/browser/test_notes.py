"""A note of one's own, links to the source's site, sharing and the larger cover."""
from common import *

ODD = 'Stopped at the tournament & <b>not</b> bold "yet" — l\'été 🐟\nSecond line'


def test(browser):
    g = browser.page()
    g.add_init_script("navigator.share = (data) => { window.shared = data; return Promise.resolve(); };")
    g.goto(APP + f"/m/{MIXED}")
    g.click("#tab-other")  # the note is under Other
    ok("no note at first", g.locator("#note-text").is_hidden() and g.locator("#note-button").inner_text() == "Add a note")
    g.click("[data-open=note-edit]")
    g.fill("#note-field", ODD)
    g.click("#note-form button:not([type])")
    g.wait_for_function("!document.getElementById('note-edit').open")
    ok("the note shows at once", g.locator("#note-text").inner_text().strip() == ODD.strip(), g.locator("#note-text").inner_text())
    saved = changes("setMangaMeta")
    ok("Suwayomi keeps it", saved and saved[-1]["variables"]["k"] == "mangarove_note" and saved[-1]["variables"]["v"] == ODD, saved[-1:])
    g.reload()
    ok("after loading again it is the same text, not markup",
       g.locator("#note-text").inner_text().strip() == ODD.strip() and g.locator("#note-text b").count() == 0
       and g.locator("#note-button").inner_text() == "Edit")
    shot(g, "title-note")

    g.goto(APP + "/?q=tournament")
    shown = g.evaluate("[...document.querySelectorAll('.card:not([hidden])')].map(c => +c.dataset.id)")
    ok("the library search finds the title by its note", shown == [MIXED], shown)
    g.goto(APP + "/")
    g.fill("#filter", "the tourn")
    shown = g.evaluate("[...document.querySelectorAll('.card:not([hidden])')].map(c => +c.dataset.id)")
    ok("also while typing", shown == [MIXED], shown)

    too_long = g.evaluate("""fetch('/api/note', {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'},
        body: JSON.stringify({id: 2, note: 'x'.repeat(2001)})}).then(r => r.status)""")
    ok("a note that is too long is refused", too_long == 400, too_long)

    g.goto(APP + f"/m/{MIXED}")
    g.click("[data-open=note-edit]")
    g.fill("#note-field", "  ")
    g.click("#note-form button:not([type])")
    g.wait_for_function("!document.getElementById('note-edit').open")
    ok("an empty note removes it", g.locator("#note-text").is_hidden() and changes("deleteMangaMeta")[-1]["variables"]["k"] == "mangarove_note")

    # Links to the source's site: only web addresses, in a new tab, without saying where they came from.
    source = g.locator("#other-actions a[target=_blank]")
    ok("the title links to its page at the source", source.get_attribute("href").startswith("https://")
       and source.get_attribute("target") == "_blank" and {"noopener", "noreferrer"} <= set(source.get_attribute("rel").split()))
    g.locator(".chapter [data-menu]").first.click()
    link = g.locator("#chapter-source")
    first = g.locator(".chapter").first.get_attribute("data-id")
    ok("the chapter menu links to the chapter at the source", own(link.get_attribute("href")) == f"/r/{first}/source"
       and link.get_attribute("target") == "_blank" and "noreferrer" in link.get_attribute("rel"))
    g.keyboard.press("Escape")
    reply = g.request.get(APP + f"/r/{first}/source", max_redirects=0)
    ok("which leads to the chapter's own page", reply.status in (302, 303, 307) and reply.headers["location"] == f"https://example.com/chapter/{first}",
       (reply.status, reply.headers.get("location")))
    reply = g.request.get(APP + f"/r/{BIG * 10000 + 1}/source", max_redirects=0)
    ok("a chapter without a page leads to the title's", reply.headers.get("location") == f"https://example.com/title/{BIG}", reply.headers.get("location"))
    g.goto(APP + f"/m/{NO_TAGS}")
    ok("a title whose source gives no web address has no link", g.locator("#other-actions a[target=_blank]").count() == 0)
    reply = g.request.get(APP + f"/r/{NO_TAGS * 10000 + 1}/source", max_redirects=0)
    ok("nor its chapters: a page says so instead", reply.status == 200 and "No web page" in reply.text())

    g.goto(APP + f"/r/{LONG_STRIP * 10000 + 1}")
    reader_ready(g)
    ok("the reader links to the chapter at the source", own(g.locator("#at-source").get_attribute("href")) == f"/r/{LONG_STRIP * 10000 + 1}/source")

    g.goto(APP + f"/m/{MIXED}")
    g.click("[data-share]")
    shared = g.evaluate("window.shared")
    ok("Share hands the title and its address to the device", shared and shared["url"] == f"{APP}/m/{MIXED}" and shared["title"], shared)
    ok("the larger cover is only fetched when opened", not g.locator("#cover-full").get_attribute("src"))
    g.click("[data-open=cover-view]")
    g.wait_for_function("document.getElementById('cover-full').complete && document.getElementById('cover-full').naturalWidth > 0")
    ok("it opens with a button to save it", opened(g) == "cover-view"
       and own(g.locator("#cover-view a[download]").get_attribute("href")) == f"/cover/{MIXED}/full")
    shot(g, "cover-view")


run(test)
