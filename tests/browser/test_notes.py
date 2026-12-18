"""Notes between chapters (45.5, chapter 0): left out once something follows, as the setting says.
Not counted as unread, skipped by Continue and the reader's next chapter, out of sight in the list
until shown; a side story or a prologue stays with "Only notes"; a title can keep them all."""
from common import *

NOTES, NOTES_NEWEST = 35, 36  # tests/mock_suwayomi.py: teaser 0, 1, 2 (read), hiatus 2.5, 3, side story 3.5, 4, 5
FIRST = NOTES * 10000         # chapter ids: title * 10000 + place in the list


def choose(g, rule):
    g.goto(APP + "/settings#automation")
    g.locator(f"#automation label:has(input[name=notes][value='{rule}'])").click()
    g.wait_for_function("document.getElementById('automation-state').textContent === 'Saved'")


def unread_in_library(g, title):
    g.goto(APP + "/?sort=title")
    badge = g.locator(f"#cards li[data-id='{title}'] .obi b")
    return int(badge.inner_text()) if badge.count() else 0


def test(browser):
    g = browser.page()
    ok("off by default: every chapter counts", unread_in_library(g, NOTES) == 5)
    g.goto(APP + f"/m/{NOTES}")
    ok("and nothing is left out of the list", g.locator("#notes-line").count() == 0 and g.locator("#chapters [data-note]").count() == 0)

    choose(g, "notes")
    ok("only notes: the teaser and the short hiatus notice no longer count", unread_in_library(g, NOTES) == 3)
    g.goto(APP + f"/m/{NOTES}")
    notes = g.evaluate("[...document.querySelectorAll('#chapters [data-note]')].map(li => li.dataset.name)")
    ok("they are the ones left out of the list, the side story stays", sorted(notes) == ["Hiatus notice", "Teaser"], notes)
    ok("out of sight, with a line that says so", "2 notes between chapters left out" in g.inner_text("#notes-line")
       and g.locator("#chapters [data-note]").first.is_hidden())
    ok("the count leaves them out", g.inner_text("#chapter-tools h2").startswith("6 chapters"), g.inner_text("#chapter-tools h2"))
    g.click("[data-show-notes]")
    ok("Show them brings them into the list", g.locator("#chapters [data-note]").first.is_visible())
    with g.expect_navigation():
        g.goto(APP + f"/m/{NOTES}/continue")
    ok("Continue skips them", g.url.endswith(f"/r/{FIRST + 6}"), g.url)
    g.goto(APP + f"/r/{FIRST + 3}")
    reader_ready(g)
    ok("and the reader's next chapter after chapter 2 is chapter 3", g.get_attribute(".part", "data-next") == str(FIRST + 5), g.get_attribute(".part", "data-next"))
    ok("a prologue stays, and the newest note too while nothing follows it", unread_in_library(g, NOTES_NEWEST) == 4)
    changed = [e for e in changes() if e["name"] in ("updateChapter", "updateChapters")]
    ok("nothing is marked read in Suwayomi", not changed, changed[:2])

    # One title keeps them
    g.goto(APP + f"/m/{NOTES}")
    with g.expect_navigation():
        g.click("[data-notes-keep='1']")
    ok("a title can always list them", g.locator("#chapters [data-note]").count() == 0 and "always listed" in g.inner_text("#notes-line"))
    ok("and counts them again", unread_in_library(g, NOTES) == 5)
    g.goto(APP + f"/m/{NOTES}")
    with g.expect_navigation():
        g.click("[data-notes-keep='']")
    ok("until it follows the setting again", g.locator("#chapters [data-note]").count() == 2)

    choose(g, "all")
    ok("all of them: the side story goes too", unread_in_library(g, NOTES) == 2)
    ok("and chapter 0 of the other title, but not its newest note", unread_in_library(g, NOTES_NEWEST) == 3)
    phone = browser.page(390, 844)
    phone.goto(APP + f"/m/{NOTES}")
    width = phone.evaluate("document.documentElement.scrollWidth")
    ok("the line fits a phone", width <= 390 and phone.locator("#notes-line").count() == 1, width)

    choose(g, "off")
    ok("off again: everything is back as it was", unread_in_library(g, NOTES) == 5 and unread_in_library(g, NOTES_NEWEST) == 4)


run(test)
