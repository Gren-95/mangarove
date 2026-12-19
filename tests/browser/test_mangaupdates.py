"""MangaUpdates on the page of a title, against a stand-in: off by default, nothing sent until
asked, a clear match (novels never offered), several to choose from, none, a wrong match
corrected, a source that is behind, and MangaUpdates down."""
from common import *

SEND = "([url, body]) => fetch((document.documentElement.dataset.base || '') + url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
CONFIG = {"ahead": 0, "clean": False, "notify": False, "categories": [], "quiet": False, "quiet_from": "", "quiet_to": "",
          "source_checks": 1, "private_names": False, "download_new": False, "download_new_most": 10, "limit": 0, "at_limit": "stop"}


def section(g):
    g.wait_for_function("!document.querySelector('#from-mangaupdates').textContent.includes('Loading')")
    return g.inner_text("#from-mangaupdates")


def asked():
    return mock("/__mangaupdates")


def test(browser):
    g = browser.page()
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("off by default: nothing from MangaUpdates on the page", g.locator("#from-mangaupdates").count() == 0)
    ok("it can be switched on", g.evaluate(SEND, ["/api/automation", CONFIG | {"mangaupdates": True}]) == 204)
    g.goto(APP + "/settings#automation")
    ok("Settings has its switch, saying names go to MangaUpdates",
       g.locator("input[name=mangaupdates][value='1']").is_checked() and "sent to MangaUpdates" in g.text_content("#automation"))

    # A clear match
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("nothing is sent until asked", "Find on MangaUpdates" in section(g) and asked()["searches"] == [])
    g.click("#from-mangaupdates [data-mu-find]")
    g.wait_for_selector("#mu-latest")
    text = section(g)
    ok("a clear match is linked at once, and only the title's name went out", "Newest chapter out: 8" in text and len(asked()["searches"]) == 1, text)
    ok("a source that is behind says so", "Your source is 5 behind, at 3" in text, text)
    ok("the groups, the ones still at it first", g.inner_text("#mu-groups").index("Lantern Team") < g.inner_text("#mu-groups").index("Harbor Scans")
       and "(no longer)" in g.inner_text("#mu-groups"), g.inner_text("#mu-groups"))
    ok("links go only to MangaUpdates itself", g.locator("#mu-groups a").count() == 1
       and g.get_attribute("#from-mangaupdates a:has-text('Open on MangaUpdates')", "href") == "https://www.mangaupdates.com/series/7001/series")
    ok("the latest releases are folded", g.locator("#mu-releases").evaluate("d => !d.open") and "Chapter 8 by Lantern Team" in g.text_content("#mu-releases"))
    shot(g, "mangaupdates")
    before = len(asked()["fetched"])
    g.reload()
    ok("after that, it is kept: nothing is asked again", "Newest chapter out: 8" in section(g) and len(asked()["fetched"]) == before, asked())

    # A wrong match corrected, and novels never offered
    g.click("#from-mangaupdates [data-mu-choose]")
    g.wait_for_selector("#from-mangaupdates [data-mu='7002']")
    ok("novels are never among the choices", g.locator("#from-mangaupdates [data-mu='7000']").count() == 0)
    g.click("#from-mangaupdates [data-mu='7002']")
    g.wait_for_function("document.querySelector('#mu-latest')?.textContent.includes('complete')")
    ok("another one can be chosen, and a source that has it all says so", "Your source has it" in section(g), section(g))

    # Several
    g.goto(APP + f"/m/{MIXED}")
    section(g)
    g.click("#from-mangaupdates [data-mu-find]")
    g.wait_for_selector("#from-mangaupdates [data-mu='7102']")
    ok("several loose matches: it asks which, with their kind, year and other name",
       "Which of these" in section(g) and "Manhwa from 2015, also Its English Name" in section(g), section(g))
    g.click("#from-mangaupdates [data-mu='7102']")
    g.wait_for_selector("#mu-latest")
    ok("the chosen one is shown", "Newest chapter out: 90" in section(g))

    # None, then marked as not there
    g.goto(APP + f"/m/{BIG}")
    section(g)
    g.click("#from-mangaupdates [data-mu-find]")
    g.wait_for_function("document.querySelector('#from-mangaupdates').textContent.includes('knows no title')")
    g.fill("#from-mangaupdates input[name=q]", "Correct Name")
    g.press("#from-mangaupdates input[name=q]", "Enter")
    g.wait_for_selector("#from-mangaupdates [data-mu='7200']")
    ok("another name can be looked for, and is never linked without asking", asked()["searches"][-1] == "Correct Name" and g.locator("#mu-latest").count() == 0)
    g.click("#from-mangaupdates [data-mu='0']")
    g.wait_for_function("document.querySelector('#from-mangaupdates').textContent.includes('Marked as not')")
    ok("a title can be marked as not there", "Look again" in section(g))

    # Down
    mock("/__mangaupdates", {"down": True})
    g.goto(APP + f"/m/{NO_TAGS}")
    section(g)
    g.click("#from-mangaupdates [data-mu-find]")
    g.wait_for_function("document.querySelector('#from-mangaupdates').textContent.includes('did not answer')")
    ok("when MangaUpdates is down, it says so and the page works", g.locator("#from-mangaupdates [data-mu-retry]").count() == 1 and g.locator(".chapter").count() > 0)
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("what is kept still shows while it is down", "Newest chapter out: 3" in section(g), section(g))
    mock("/__mangaupdates", {"down": False})

    ok("it can be switched off", g.evaluate(SEND, ["/api/automation", CONFIG | {"mangaupdates": False}]) == 204)
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("switched off, nothing from MangaUpdates shows", g.locator("#from-mangaupdates").count() == 0)
    ok("and its address answers nothing", g.evaluate(f"fetch((document.documentElement.dataset.base || '') + '/m/{LONG_STRIP}/mangaupdates').then(r => r.status)") == 404)


if __name__ == "__main__":
    run(test)
