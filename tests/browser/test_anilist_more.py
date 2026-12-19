"""More about a title from AniList once it is linked there, against a stand-in for AniList: its
other names and details on the About tab, related and similar titles as searches, other names in
Browse, moving and duplicates. A clear match, several to choose from, none, a wrong match
corrected, and AniList down."""
from common import *

SEND = "([url, body]) => fetch(url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
CONFIG = {"ahead": 0, "clean": False, "notify": False, "categories": [], "quiet": False, "quiet_from": "", "quiet_to": "",
          "source_checks": 1, "private_names": False, "download_new": False, "download_new_most": 10, "limit": 0, "at_limit": "stop"}
ODD_NAME = 12       # its AniList title, 5300, is also called like title 41, which only the first source has
WINTER_RIVER_RETURNS = 41
GLASS_HARBOR = 10   # MIXED's AniList title 5102 is also called so


def about(g):
    return g.inner_text("#from-anilist")


def discussion(g):
    g.wait_for_function("!document.querySelector('#discussion').textContent.includes('Loading')")
    return g.inner_text("#discussion")


def fetched():
    return mock("/__anilist")["info"]


def test(browser):
    g = browser.page()
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("off by default: nothing from AniList on the About tab", g.locator("#from-anilist").count() == 0)
    ok("it can be switched on", g.evaluate(SEND, ["/api/automation", CONFIG | {"anilist": True}]) == 204)
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("a title not linked yet shows nothing more, and nothing is fetched", about(g).strip() == "" and not fetched())

    # A clear match: linking it on the Comments tab fills the About tab
    g.click("#tab-comments")
    discussion(g)
    g.click("#discussion [data-anilist-find]")
    g.wait_for_selector("#discussion a[href='https://anilist.co/manga/5001']")
    g.click("#tab-about")
    g.wait_for_function("document.querySelector('#from-anilist').textContent.includes('Lighthouse Bread')")
    text = about(g)
    ok("its other names show, saying they come from AniList", "From AniList" in text and "Also called" in text
       and all(name in text for name in ["Lighthouse Bread", "灯台のパン屋", "Bakery at the Cape"]), text)
    ok("its own name is not repeated among them", "The Lighthouse Bakery" not in g.inner_text("#names"))
    ok("a line of facts: kind, year, state, who made it", "Manga from 2015, finished. Story and art by Mira Okada." in text, text)
    ok("the source's description stays", "A made-up story for testing, number 1." in g.inner_text("#panel-about"))
    ok("AniList is named and linked as the origin",
       g.evaluate("(a => a && a.target === '_blank' && a.rel.includes('noreferrer'))(document.querySelector('#from-anilist a[href=\"https://anilist.co/manga/5001\"]'))"))
    ok("the rest is folded", g.locator("#anilist-more").evaluate("d => !d.open") and not g.locator("#anilist-related").is_visible())
    g.click("#anilist-more summary")
    text = about(g)
    ok("its description from AniList, without spoilers or markup", "A baker keeps the lighthouse lit." in text and "Made up for testing & more (5001)." in text
       and "ghost" not in text and "<br>" not in text, text)
    ok("its tags from AniList, without spoilers", "Seaside" in text and "Drama" in text and "Ghost reveal" not in text)
    related = g.evaluate("[...document.querySelectorAll('#anilist-related a')].map(a => [a.getAttribute('href'), a.textContent])")
    ok("other parts of the story, without anime, each a search in one's own sources",
       len(related) == 1 and own(related[0][0]) == "/browse?q=The%20Lighthouse%20Bakery%20Side%20Stories" and "Sequel, 2017" in related[0][1], related)
    similar = g.evaluate("[...document.querySelectorAll('#anilist-similar a')].map(a => a.getAttribute('href'))")
    ok("similar titles, each a search too", [own(s) for s in similar] == ["/browse?q=Paper%20Moon%20Orchard"], similar)
    shot(g, "anilist-about")
    g.click("#anilist-similar a")
    g.wait_for_selector(f"#search-results a[href$='/m/7']")
    ok("a similar title's search finds it", True)

    asked = len(fetched())
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("the next visit shows what is kept, without asking AniList again", "Lighthouse Bread" in about(g) and len(fetched()) == asked, fetched())

    phone = browser.page(width=390, height=800)
    phone.goto(APP + f"/m/{LONG_STRIP}")
    phone.click("#anilist-more summary")
    ok("it fits a phone", phone.evaluate("document.documentElement.scrollWidth <= 390") and phone.locator("#names").is_visible())
    shot(phone, "anilist-about-phone")
    phone.close()

    # Browse: a source that lists the title only under another name
    g.goto(APP + "/browse/1001?q=Lighthouse%20Bread")
    ok("exact search finds a title listed under another of its names, and says why",
       g.locator(f".grid-covers a[href$='/m/{LONG_STRIP}']").count() == 1 and "Another name, says AniList" in g.inner_text(".grid-covers")
       and g.locator(".grid-covers a").count() == 1, g.inner_text("main")[:300])
    g.goto(APP + "/browse?q=Lighthouse%20Bread")
    g.wait_for_selector(f"#search-results a[href$='/m/{LONG_STRIP}']")
    ok("so does the search through all sources", True)

    # A wrong match corrected: the About tab follows
    g.goto(APP + f"/m/{LONG_STRIP}")
    g.click("#tab-comments")
    discussion(g)
    g.click("#discussion [data-anilist-choose]")
    g.wait_for_selector("#discussion [data-anilist='5002']")
    g.click("#discussion [data-anilist='5002']")
    g.wait_for_selector("#discussion a[href='https://anilist.co/manga/5002']")
    g.click("#tab-about")
    g.wait_for_function("document.querySelector('#from-anilist').textContent.includes('Side Stories')")
    text = about(g)
    ok("after a correction the About tab shows the new title's names and details", "Lighthouse Bread: Side Stories" in text
       and "灯台のパン屋" not in text and "Story by Mira Okada, art by Rin Sato." in text, text)
    g.reload()
    ok("and keeps them", "Lighthouse Bread: Side Stories" in about(g))
    g.click("#tab-about")

    # Several possible ones: the one chosen
    g.goto(APP + f"/m/{MIXED}")
    g.click("#tab-comments")
    discussion(g)
    g.click("#discussion [data-anilist-find]")
    g.wait_for_selector("#discussion [data-anilist='5102']")
    g.click("#discussion [data-anilist='5102']")
    g.wait_for_selector("#discussion a[href='https://anilist.co/manga/5102']")
    g.click("#tab-about")
    g.wait_for_function("document.querySelector('#from-anilist').textContent.includes('Its English Name')")
    ok("of several possible titles, the chosen one's names show", "Glass Harbor" in about(g) and "Manhwa from 2015, still coming out. Story by Ana Sousa." in about(g), about(g))

    # Duplicates: a title the other one is called on AniList
    g.goto(APP + "/duplicates")
    groups = g.evaluate("[...document.querySelectorAll('#duplicates > li')].map(li => [li.dataset.group, li.querySelector('p').textContent])")
    ok("a title called like another one on AniList is found twice in the library", [f"{MIXED}-{GLASS_HARBOR}", "Other names match, says AniList"] in groups, groups)

    # None: marked as not on AniList, the About tab shows nothing more
    g.goto(APP + f"/m/{SPARE}")
    g.click("#tab-comments")
    discussion(g)
    g.click("#discussion [data-anilist-find]")
    g.wait_for_function("document.querySelector('#discussion').textContent.includes('knows no title')")
    g.click("#discussion [data-anilist='0']")
    g.wait_for_function("document.querySelector('#discussion').textContent.includes('not on AniList')")
    g.goto(APP + f"/m/{SPARE}")
    g.click("#tab-about")
    ok("a title not on AniList shows nothing more", about(g).strip() == "" and "A made-up story" in g.inner_text("#panel-about"))

    # Moving: a source that has the title only under another name
    ok("a title can be linked directly", g.evaluate(SEND, ["/api/anilist", {"manga": ODD_NAME, "anilist": 5300}]) == 204)
    until(g, lambda: 5300 in fetched())
    ok("its names are fetched in the background", 5300 in fetched())
    g.goto(APP + f"/m/{ODD_NAME}/move")
    ok("moving says it also looks for the other names", "Winter River Returns" in g.inner_text("#other-names"))
    g.wait_for_selector(f"#search-results a[href$='/m/{ODD_NAME}/move/{WINTER_RIVER_RETURNS}']")
    ok("and finds the title under one of them", True)
    g.goto(APP + f"/m/{ODD_NAME}/move?q=Something%20typed")
    ok("but not for something else that was typed", g.locator("#other-names").count() == 0)

    # AniList down
    mock("/__anilist", {"down": True})
    ok("a title can be linked while AniList is down", g.evaluate(SEND, ["/api/anilist", {"manga": BIG, "anilist": 5400}]) == 204)
    g.goto(APP + f"/m/{BIG}")
    ok("its page works and shows nothing more yet", g.locator("main h1").is_visible() and about(g).strip() == "")
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("titles fetched before still show what was kept", "Lighthouse Bread: Side Stories" in about(g))
    g.goto(APP + "/browse/1001?q=Lighthouse%20Bread%3A%20Side%20Stories")
    ok("and other names still work in Browse", g.locator(f".grid-covers a[href$='/m/{LONG_STRIP}']").count() == 1)
    mock("/__anilist", {"down": False})
    g.goto(APP + f"/m/{BIG}")  # asks the background for it again
    until(g, lambda: 5400 in fetched(), 15)
    g.goto(APP + f"/m/{BIG}")
    ok("once AniList is back, the names come in the background", "Plain Title 5400" in about(g), fetched())

    # Switched off: nothing more shows, and nothing is asked
    ok("it can be switched off", g.evaluate(SEND, ["/api/automation", CONFIG | {"anilist": False}]) == 204)
    g.goto(APP + f"/m/{LONG_STRIP}")
    asked = len(fetched())
    ok("switched off, nothing from AniList shows", g.locator("#from-anilist").count() == 0)
    g.goto(APP + "/browse/1001?q=Lighthouse%20Bread")
    ok("and Browse no longer uses the other names", g.locator(f".grid-covers a[href$='/m/{LONG_STRIP}']").count() == 0 and len(fetched()) == asked)


run(test)
