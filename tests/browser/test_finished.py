"""Titles that are complete and read to the end: suggested for the category for finished titles, on
their page, after the last chapter and in the library; and left alone once told to stay."""
from common import *

ONE, TWO, THREE, STAYS = 13, 17, 21, 25  # complete, in the category Reading


def read_all(g, manga, but=0):
    """Marks every chapter read, but the newest `but` ones."""
    g.goto(APP + f"/m/{manga}?view=all")
    ids = g.evaluate("(m) => [...new Set([...document.querySelectorAll('a[href*=\"/r/\"]')].map(a => +a.href.split('/r/')[1]))].filter(id => Math.floor(id / 10000) === m).sort((a, b) => a - b)", manga)
    g.evaluate("(ids) => change(ids, 'read')", ids[:len(ids) - but])
    if but:
        g.evaluate("(ids) => change(ids, 'unread')", ids[-but:])
    return ids


def moves():
    """What went into categories and out of them: (titles, in, out)."""
    return [(sorted(e["variables"]["ids"]), e["variables"]["p"].get("addToCategories"), e["variables"]["p"].get("removeFromCategories"))
            for e in changes("updateMangasCategories")]


def test(browser):
    g = browser.page()
    # On the page of a title: only once all of it is read
    ids = read_all(g, ONE, but=1)
    g.reload()
    ok("nothing is suggested while a chapter is unread", g.locator("#finished").count() == 0)
    read_all(g, ONE)
    g.reload()
    ok("a finished title may move to the category called Finished", "Move to Finished" in g.inner_text("#finished"), g.inner_text("#finished"))
    shot(g, "finished-title")
    g.click("#finished [data-finished=move]")
    g.wait_for_function("!document.getElementById('finished')")
    ok("it goes in there first, then out of Reading", moves() == [([ONE], [FINISHED], None), ([ONE], None, [READING])], moves())
    marks = [e["variables"] for e in changes("setCategoryMeta")]
    ok("the category is marked, so it can be renamed", [(m["id"], m["k"]) for m in marks] == [(FINISHED, "mangarove_finished")], marks)

    # Staying is remembered
    read_all(g, STAYS)
    g.reload()
    g.click("#finished [data-finished=stay]")
    g.wait_for_function("!document.getElementById('finished')")
    ok("left here, it is not suggested again", any(e["variables"]["k"] == "mangarove_stays" for e in changes("setMangaMeta")))

    # At the end of the last chapter
    ids = read_all(g, TWO, but=1)
    g.goto(APP + f"/r/{ids[-1]}")
    reader_ready(g)
    button = g.locator("#end [data-finished=move]")
    ok("the end of the last chapter suggests it", button.count() == 1)
    g.wait_for_function("scrollTo(0, document.documentElement.scrollHeight) || !document.getElementById('end').hidden")
    button.scroll_into_view_if_needed()
    shot(g, "finished-reader")
    button.click()
    g.wait_for_selector("#end [role=status]")
    ok("and says that it moved, staying there", g.inner_text("#end [role=status]") == "Moved to Finished." and moves()[-2:] == [([TWO], [FINISHED], None), ([TWO], None, [READING])], moves()[-2:])
    g.goto(APP + f"/r/{ids[0]}")
    reader_ready(g)
    ok("not again once it is there", g.locator("#end [data-finished]").count() == 0)

    # Many at once in the library
    read_all(g, THREE)
    read_all(g, 29)
    g.goto(APP + "/?sort=title")
    ok("the library says how many", "finished titles can move to Finished" in g.inner_text("#finished-note"), g.inner_text("#finished-note"))
    g.click("#finished-note [data-open]")
    listed = g.evaluate("[...document.querySelectorAll('#finished-titles input')].map(i => +i.value)")
    ok("and which, without those moved or staying", {THREE, 29} <= set(listed) and not {ONE, TWO, STAYS} & set(listed), listed)
    shot(g, "finished-library")
    for other in listed:
        if other != THREE:
            g.click(f"#finished-titles label:has(input[value='{other}'])")
    with g.expect_navigation():
        g.click("#finished-titles [data-finished=move]")
    ok("only the ticked ones move", moves()[-2][0] == [THREE] and moves()[-1][0] == [THREE], moves()[-2:])
    g.click("#finished-note [data-finished=stay]")
    g.wait_for_function("!document.getElementById('finished-note')")
    ok("all others can stay with one press", True)

    # Another category for it, in the editor; there is only one
    g.goto(APP + "/settings#categories")
    unfold(g)
    row = lambda c: g.locator(f"#category-order [data-id='{c}']")
    ok("the editor shows which one it is", row(FINISHED).get_attribute("data-finished-shelf") == "true" and row(LATER).get_attribute("data-finished-shelf") == "false")
    row(LATER).locator("[data-open=category-menu]").click()
    shot(g, "finished-editor")
    with g.expect_navigation():
        g.click("[data-category-do=finished]")
    unfold(g)
    ok("choosing another moves the mark", row(LATER).get_attribute("data-finished-shelf") == "true" and row(FINISHED).get_attribute("data-finished-shelf") == "false")

    # A private title is never offered: moving it would bring it into sight
    refused = g.evaluate("""async ([id, manga]) => {
        await category({ op: "assign", manga, id, on: true });
        await category({ op: "private", id, on: true });
        return (await post(at("/api/finished"), { op: "move", ids: [manga] })).status;
    }""", [READING, 33])
    ok("nor moved", refused == 403, refused)


run(test)
