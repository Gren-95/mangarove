"""Groups: copies of one chapter from several groups, hiding and ordering groups, and chapters
that are missing. The title has chapters 1, 2, 3 (twice), 5 and 6: chapter 4 is missing."""
from common import *

T = DUPLICATE_NUMBERS
OWLS_1, TIDE_2, OWLS_3, TIDE_3, OWLS_5, TIDE_6 = (T * 10000 + n for n in range(1, 7))
ALL = [OWLS_1, TIDE_2, OWLS_3, TIDE_3, OWLS_5, TIDE_6]
SEND = "([url, body]) => fetch(url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"


def rows(g):
    return g.evaluate("[...document.querySelectorAll('#chapters .chapter')].map(r => +r.dataset.id)")


def listed(g):
    """The chapters in sight."""
    return g.evaluate("[...document.querySelectorAll('#chapters .chapter')].filter(r => r.offsetParent).map(r => +r.dataset.id)")


def obi(g, selector):
    """The unread count on a cover, as a number."""
    text = g.evaluate("(s) => document.querySelector(s + ' .obi')?.textContent || '0'", selector)
    return text.split()[0]


def test(browser):
    g = browser.page()
    g.goto(APP + f"/m/{T}")
    status = g.evaluate(SEND, ["/api/chapters", {"ids": ALL, "action": "unread"}])
    ok("everything starts unread", status in (200, 204), status)

    # The title page: a chapter counts once, and the gap is shown
    g.goto(APP + f"/m/{T}?order=old&by=source&f=")
    ok("unread chapters count once, whoever made them", obi(g, ".cover") == "5", obi(g, ".cover"))
    ok("a chapter of two groups is listed once", len(listed(g)) == 5 and len({OWLS_3, TIDE_3} & set(listed(g))) == 1, listed(g))
    ok("and it says so", "1 copy from another group not listed" in g.inner_text("#copies-line") and g.inner_text("#chapter-tools h2").startswith("5 "), g.inner_text("#chapter-tools h2"))
    g.click("#chapters-select")
    select_do(g, "all")
    ok("choosing all takes what is in sight", "5" in g.inner_text("#selection-count"), g.inner_text("#selection-count"))
    g.click("[data-select=done]")
    g.click("[data-show=copies]")
    ok("the copy is there when asked for", len(listed(g)) == 6)
    gap = g.locator("#chapters .gap-row")
    ok("the missing chapter is shown where it belongs", gap.count() == 1 and "Chapter 4 is missing" in gap.inner_text()
       and g.evaluate("document.querySelector('.gap-row').previousElementSibling.dataset.id") == str(TIDE_3)
       and gap.locator("a[href$='/move']").count() == 1)
    shot(g, "groups-gap")
    g.goto(APP + f"/m/{T}?order=new&by=source&f=")
    ok("newest first, it sits between the same chapters", g.evaluate("document.querySelector('.gap-row').nextElementSibling.dataset.id") == str(TIDE_3))
    g.goto(APP + f"/m/{T}?order=new&by=source&f=unread")
    ok("not while filtering", g.locator(".gap-row").count() == 0)
    g.goto(APP + "/")
    ok("and once in the library too", obi(g, f".card[data-id='{T}']") == "5", obi(g, f".card[data-id='{T}']"))

    # The reader: reading stays with the group, and can change to the other copy
    g.goto(APP + f"/r/{OWLS_3}")
    reader_ready(g)
    part = g.locator(f".part[data-id='{OWLS_3}']")
    shot(g, "groups-reader")
    ok("the group is named next to the chapter", "Night Owls" in part.locator("h2").inner_text())
    ok("the other group's copy is offered", part.locator(f".copies a[href$='/r/{TIDE_3}']").inner_text() == "Team Tide")
    toc = "[...document.querySelectorAll('#toc a')].map(a => +a.getAttribute('href').split('/').pop())"
    ok("the reader lists each chapter once, the copy being read", g.evaluate(toc) == [TIDE_6, OWLS_5, OWLS_3, TIDE_2, OWLS_1], g.evaluate(toc))
    ok("the next chapter skips the copy", part.get_attribute("data-next") == str(OWLS_5) and part.get_attribute("data-prev") == str(TIDE_2))
    ok("the reader says chapter 4 is missing before going on", "Chapter 4 is missing at this source." in part.locator(".gap-note").inner_text()
       and part.locator(f".gap-note a[href$='/m/{T}/move']").count() == 1)
    part.locator(".copies a").click()
    g.wait_for_url(f"**/r/{TIDE_3}")
    reader_ready(g)
    tide = g.locator(f".part[data-id='{TIDE_3}']")
    ok("the list follows the change", TIDE_3 in g.evaluate(toc) and OWLS_3 not in g.evaluate(toc))
    ok("and reading goes on from there", tide.get_attribute("data-prev") == str(TIDE_2) and tide.get_attribute("data-next") == str(OWLS_5))

    # Marking a chapter read marks its copy too
    ok("marking read works", g.evaluate(SEND, ["/api/chapters", {"ids": [OWLS_3], "action": "read"}]) in (200, 204))
    g.goto(APP + f"/m/{T}")
    ok("its copy from the other group is read too", g.evaluate(f"'read' in document.querySelector('.chapter[data-id=\"{TIDE_3}\"]').dataset"))
    ok("so one chapter less is unread", obi(g, ".cover") == "4", obi(g, ".cover"))

    # Hiding a group
    tool(g, "#chapters-more [data-open='groups-edit']")
    g.click("#chapters-more [data-open='groups-edit']")
    items = g.evaluate("[...document.querySelectorAll('#group-order li')].map(li => li.dataset.group)")
    shot(g, "groups-dialog")
    ok("the groups are listed", sorted(items) == ["Night Owls", "Team Tide"], items)
    g.uncheck("#group-order li[data-group='Team Tide'] input")
    with g.expect_navigation():
        g.click("#groups-save")
    saved = changes("setMangaMeta")
    ok("the choice is kept in Suwayomi", saved and saved[-1]["variables"]["k"] == "mangarove_groups"
       and '"hidden":["Team Tide"]' in saved[-1]["variables"]["v"], saved[-1:])
    ok("chapters of a hidden group are not listed", set(rows(g)) == {OWLS_1, OWLS_3, OWLS_5}, rows(g))
    ok("and it says so", "3 chapters of hidden groups not listed" in g.inner_text("main"))
    g.goto(APP + f"/r/{OWLS_1}")
    reader_ready(g)
    ok("reading skips the hidden group", g.get_attribute(f".part[data-id='{OWLS_1}']", "data-next") == str(OWLS_3)
       and g.locator(f"#toc a[href$='/r/{TIDE_2}']").count() == 0)
    g.goto(APP + "/")
    ok("the library leaves it out of the count", obi(g, f".card[data-id='{T}']") == "2", obi(g, f".card[data-id='{T}']"))

    # Moving a group up, then back to how it was
    g.goto(APP + f"/m/{T}")
    tool(g, "#chapters-more [data-open='groups-edit']")
    g.click("#chapters-more [data-open='groups-edit']")
    g.check("#group-order li[data-group='Team Tide'] input")
    g.click("#group-order li[data-group='Team Tide'] [data-step='-1']")
    ok("a group moves up", g.evaluate("document.querySelector('#group-order li').dataset.group") == "Team Tide")
    with g.expect_navigation():
        g.click("#groups-save")
    tool(g, "#chapters-more [data-open='groups-edit']")
    g.click("#chapters-more [data-open='groups-edit']")
    ok("the order is kept", g.evaluate("[...document.querySelectorAll('#group-order li')].map(li => li.dataset.group)") == ["Team Tide", "Night Owls"])
    with g.expect_navigation():
        g.click("#groups-reset")
    ok("Reset forgets the choice", changes("deleteMangaMeta")[-1]["variables"]["k"] == "mangarove_groups" and len(rows(g)) == 6)

    # A title with one group says nothing about groups
    g.goto(APP + f"/m/{LONG_STRIP}")
    ok("no Groups button with one group", g.locator("[data-open='groups-edit']").count() == 0)
    g.evaluate(SEND, ["/api/chapters", {"ids": ALL, "action": "unread"}])


run(test)
