"""Discussion from AniList on the page of a title, against a stand-in for AniList: off by default,
nothing sent until asked, a clear match, several to choose from, none, a wrong match corrected,
and AniList down."""
from common import *

SEND = "([url, body]) => fetch(url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
CONFIG = {"ahead": 0, "clean": False, "notify": False, "categories": [], "quiet": False, "quiet_from": "", "quiet_to": "",
          "source_checks": 1, "private_names": False, "download_new": False, "download_new_most": 10, "limit": 0, "at_limit": "stop"}


def section(g):
    g.wait_for_function("!document.querySelector('#discussion').textContent.includes('Loading')")
    return g.inner_text("#discussion")


def linked():
    saved = [c["variables"] for c in changes("setMangaMeta") if c["variables"]["k"] == "mangarove_anilist"]
    return saved[-1] if saved else None


def test(browser):
    g = browser.page()
    g.goto(APP + f"/m/{LONG_STRIP}")
    g.click("#tab-comments")
    ok("off by default: no discussion and nothing sent", g.locator("#discussion").count() == 0 and not mock("/__anilist")["searches"]
       and "Switch that on" in g.inner_text("#panel-comments"))
    ok("it can be switched on", g.evaluate(SEND, ["/api/automation", CONFIG | {"anilist": True}]) == 204)

    g.goto(APP + f"/m/{LONG_STRIP}")
    text = section(g)
    ok("a title not looked up yet asks first, saying what is sent", "Find on AniList" in text and "sends its name" in text)
    ok("and nothing has been sent yet", not mock("/__anilist")["searches"])

    # A clear match is used at once
    g.click("#discussion [data-anilist-find]")
    g.wait_for_selector("#discussion a[href='https://anilist.co/manga/5001']")
    text = section(g)
    ok("a clear match shows the score, reviews and threads", "88% average score" in text and "A review of 5001 & more <b>" in text
       and "Chapter 40 Discussion (5001)" in text and "7 replies, last 2 days ago" in text, text)
    ok("its links open AniList in a new tab, without telling it where from",
       g.evaluate("[...document.querySelectorAll('#discussion a')].every(a => a.href.startsWith('https://anilist.co/') && a.target === '_blank' && a.rel.includes('noreferrer'))"))
    g.locator("#discussion").scroll_into_view_if_needed()
    shot(g, "discussion")
    ok("the link is kept in Suwayomi", linked() and linked()["v"] == "5001", linked())
    searches = len(mock("/__anilist")["searches"])
    g.reload()
    section(g)
    ok("the next visit shows it without looking up again", "88%" in g.inner_text("#discussion") and len(mock("/__anilist")["searches"]) == searches)

    # A wrong match is corrected
    g.click("#discussion [data-anilist-choose]")
    g.wait_for_selector("#discussion [data-anilist='5002']")
    g.click("#discussion [data-anilist='5002']")
    g.wait_for_selector("#discussion a[href='https://anilist.co/manga/5002']")
    ok("a wrong match can be corrected", linked()["v"] == "5002")

    # Several to choose from
    g.goto(APP + f"/m/{MIXED}")
    section(g)
    g.click("#discussion [data-anilist-find]")
    g.wait_for_selector("#discussion [data-anilist='5102']")
    text = section(g)
    g.locator("#discussion").scroll_into_view_if_needed()
    shot(g, "discussion-choose")
    ok("several possible titles are offered to choose from", "Which of these" in text and "Its English Name" in text and g.locator("#discussion [data-anilist]").count() == 4)
    g.click("#discussion [data-anilist='5102']")
    g.wait_for_selector("#discussion a[href='https://anilist.co/manga/5102']")
    ok("the one chosen is kept", linked()["v"] == "5102")

    # Another name, then none
    g.click("#discussion [data-anilist-choose]")
    g.wait_for_selector("#discussion form")
    g.fill("#discussion input[name='q']", "Correct Name")
    g.press("#discussion input[name='q']", "Enter")
    g.wait_for_selector("#discussion [data-anilist='5200']")
    ok("another name can be looked for, and is offered rather than used at once", "Which of these" in section(g))
    g.fill("#discussion input[name='q']", "Nothing like it")
    g.press("#discussion input[name='q']", "Enter")
    g.wait_for_function("document.querySelector('#discussion').textContent.includes('knows no title')")
    g.click("#discussion [data-anilist='0']")
    g.wait_for_function("document.querySelector('#discussion').textContent.includes('not on AniList')")
    ok("a title can be marked as not on AniList", linked()["v"] == "0")
    g.reload()
    ok("and stays so", "Marked as not on AniList" in section(g))

    # AniList down
    mock("/__anilist", {"down": True})
    g.goto(APP + f"/m/{SPARE}")
    section(g)
    g.click("#discussion [data-anilist-find]")
    g.wait_for_function("document.querySelector('#discussion').textContent.includes('did not answer')")
    ok("when AniList does not answer, the section says so and the page works", g.locator("main h1").is_visible() and g.locator("#discussion [data-anilist-retry]").count() == 1)
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("titles looked up before still show what was kept", "88%" in section(g))
    mock("/__anilist", {"down": False})


run(test)
