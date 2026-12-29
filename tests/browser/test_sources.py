"""Browse, source updates, Updates, Downloads and Automation."""
import re
from common import *


def extension(pkg, name, update=False, obsolete=False):
    return {"pkgName": pkg, "name": name, "versionName": "1.4.2", "hasUpdate": update, "isObsolete": obsolete}


def checks(g):
    g.click("#sources [data-open=source-checks]")


def test(browser):
    g = browser.page()

    # Browse and search
    g.goto(APP + "/browse")
    ok("sources are listed", g.locator("a[href$='/browse/1001']").count() == 1 and g.locator("a[href$='/browse/1002']").count() == 1)
    ok("sources are up to date", "up to date" in g.inner_text("#extensions"))
    g.click("a[href$='/browse/1001']")
    ok("a source lists its titles", g.locator(".grid-covers .card").count() > 5)
    g.goto(APP + "/browse?q=garden")
    g.wait_for_function("document.getElementById('search-state').textContent.startsWith('Found') || document.getElementById('search-state').textContent.includes('match')")
    ok("one search goes through every source", "Found in" in g.inner_text("#search-state"), g.inner_text("#search-state"))

    # On phones the sources start folded, and stay as they were left
    p = browser.page(390, 844)
    p.goto(APP + "/browse")
    fold, source = p.locator("[data-keep=sources]"), p.locator("a[href$='/browse/1001']")
    ok("on a phone the sources are folded, and the search is not", fold.is_visible() and not source.is_visible() and not p.locator("#extensions").is_visible() and p.locator("main input[type=search]").is_visible())
    ok("the line counts them", re.search(r"Sources\s+\d+", fold.inner_text()) is not None, fold.inner_text())
    shot(p, "browse-phone-folded")
    fold.click()
    ok("a tap opens them", source.is_visible() and fold.get_attribute("aria-expanded") == "true")
    shot(p, "browse-phone-open")
    p.reload()
    ok("they stay open", source.is_visible())
    fold.click()
    p.reload()
    ok("and folded again", not source.is_visible())
    ok("on a wide screen they always show, without the line", source.count() == 1 and g.goto(APP + "/browse") and g.locator("a[href$='/browse/1001']").is_visible() and not g.locator("[data-keep=sources]").is_visible())

    # The bottom bar: one line for each place, within the bar, also with On this device in it
    for width in (320, 390):
        p = browser.page(width, 700)
        p.context.add_cookies([{"name": "mangarove_sidebar", "value": "browse.updates.device", "url": APP}])
        p.goto(APP + "/settings")
        tabs = p.evaluate("""() => { const bar = document.querySelector('nav.fixed.bottom-0'), box = bar.getBoundingClientRect();
            return [...bar.children].map((tab) => { const label = tab.querySelector('span:last-of-type').getBoundingClientRect(), all = [...tab.children].map((c) => c.getBoundingClientRect());
              return { text: tab.innerText.trim(), lines: Math.round(label.height / 16), inside: all.every((r) => r.top >= box.top && r.bottom <= box.bottom + 1) }; }); }""")
        ok(f"at {width} px every place fits the bottom bar on one line", any(t["text"] == "Device" for t in tabs) and all(t["inside"] and t["lines"] <= 1 or t["text"] == "More" for t in tabs), tabs)
        shot(p, f"bottom-bar-{width}")

    # Source updates
    mock("/__extensions", [extension("org.example.harbor", "Harbor Comics", update=True), extension("org.example.lantern", "Lantern Scans", update=True)])
    g.goto(APP + "/browse")
    ok("updates waiting show beside the sources", g.locator("#sources [data-open]:has-text('2 source updates')").is_visible())
    g.click("#sources [data-open]:has-text('2 source updates')")
    ok("updates are counted", "2 source updates" in g.inner_text("#extensions"))
    shot(g, "browse-updates")
    g.click("text=Update all")
    g.wait_for_function("document.querySelector('#extensions').innerText.includes('up to date')", timeout=20000)
    updated = [e["variables"]["ids"] for e in changes("updateExtensions")]
    ok("Update all updates each, one at a time", sorted(updated) == [["org.example.harbor"], ["org.example.lantern"]], updated)
    mock("/__extensions", [extension("org.example.harbor", "Harbor Comics", update=True)])
    mock("/__control", {"update_fails": ["org.example.harbor"]})
    g.goto(APP + "/browse")
    checks(g)
    g.click("text=Update all")
    g.wait_for_function("document.querySelector('#extensions').innerText.includes('Failed')", timeout=20000)
    ok("a failed update says so, with Try again", g.locator("#extensions button:has-text('Try again')").count() == 1)
    mock("/__control", {"update_fails": []})
    g.click("#extensions button:has-text('Try again')")
    g.wait_for_function("document.querySelector('#extensions').innerText.includes('up to date')", timeout=20000)
    ok("Try again works once the update does", True)
    mock("/__extensions", [extension("org.example.lantern", "Lantern Scans", obsolete=True)])
    g.goto(APP + "/browse")
    checks(g)
    g.click("#extensions >> text=no longer gets updates")
    ok("an extension without updates lists its titles, each with Move", g.locator("#extensions details a:has-text('Move')").count() >= 5)
    g.click("#extensions [data-extensions=look]")
    g.wait_for_function("document.querySelector('#extensions').innerText.includes('Looked')")
    ok("Look now asks the stores and says when", changes("fetchExtensions"))

    # Updates, and checking for new chapters
    g.goto(APP + "/updates")
    ok("new chapters are listed by day", g.locator("main section").count() >= 1)
    g.click("button[data-check=run]")
    g.wait_for_function("document.querySelector('main').innerText.includes('Chapter 1')", timeout=15000)
    g.wait_for_load_state()
    ok("Check now runs a check and shows what it found", changes("updateLibrary"))

    # Downloads: freeing space
    g.goto(APP + "/downloads")
    ok("downloaded chapters are listed by title", g.locator("#stored li").count() == 1)
    g.click("#stored li [data-open=stored-menu]")
    ok("its menu is for that title", g.inner_text("#stored-menu-title") == g.locator("#stored li a").nth(1).inner_text())
    with g.expect_navigation():  # it loads the page again when done
        g.click("#stored-menu [data-prune=read]")
        agree(g)
    deleted = [i for e in changes("deleteDownloadedChapters") for i in e["variables"]["ids"]]
    ok("Delete read deletes only read chapters", sorted(deleted) == [MIXED * 10000 + n for n in (7, 14, 21, 28)], deleted)

    # Automation: messages need a bot, here the stand-in's, connected by typing the chat in
    hook = "([url, body]) => fetch(url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
    g.evaluate(hook, ["/api/telegram", {"op": "token", "token": "123:hooked"}])
    g.evaluate(hook, ["/api/telegram", {"op": "chat", "chat": "7"}])
    g.goto(APP + "/automation")
    g.locator("#automation label:has(input[name=quiet][value='1'])").click()
    g.fill("input[name=quiet_from]", "23:30")
    g.wait_for_function("document.getElementById('automation-state').textContent === 'Saved'")
    g.reload()
    ok("do not disturb hours are kept", g.input_value("input[name=quiet_from]") == "23:30")


run(test)
