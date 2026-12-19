"""Browse, source updates, Updates, Downloads and Automation."""
from common import *


def extension(pkg, name, update=False, obsolete=False):
    return {"pkgName": pkg, "name": name, "versionName": "1.4.2", "hasUpdate": update, "isObsolete": obsolete}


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

    # Source updates
    mock("/__extensions", [extension("org.example.harbor", "Harbor Comics", update=True), extension("org.example.lantern", "Lantern Scans", update=True)])
    g.goto(APP + "/browse")
    ok("updates are counted", "2 source updates" in g.inner_text("#extensions"))
    shot(g, "browse-updates")
    g.click("text=Update all")
    g.wait_for_function("document.querySelector('#extensions').innerText.includes('up to date')", timeout=20000)
    updated = [e["variables"]["ids"] for e in changes("updateExtensions")]
    ok("Update all updates each, one at a time", sorted(updated) == [["org.example.harbor"], ["org.example.lantern"]], updated)
    mock("/__extensions", [extension("org.example.harbor", "Harbor Comics", update=True)])
    mock("/__control", {"update_fails": ["org.example.harbor"]})
    g.goto(APP + "/browse")
    g.click("text=Update all")
    g.wait_for_function("document.querySelector('#extensions').innerText.includes('Failed')", timeout=20000)
    ok("a failed update says so, with Try again", g.locator("#extensions button:has-text('Try again')").count() == 1)
    mock("/__control", {"update_fails": []})
    g.click("#extensions button:has-text('Try again')")
    g.wait_for_function("document.querySelector('#extensions').innerText.includes('up to date')", timeout=20000)
    ok("Try again works once the update does", True)
    mock("/__extensions", [extension("org.example.lantern", "Lantern Scans", obsolete=True)])
    g.goto(APP + "/browse")
    g.click("text=no longer gets updates")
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
    with g.expect_navigation():  # it loads the page again when done
        g.click("#stored [data-prune=read] >> nth=0")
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
