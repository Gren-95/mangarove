"""The library, the menu and the settings that shape them."""
from common import *


def test(browser):
    g = browser.page()
    g.goto(APP + "/?sort=title")
    ok("all titles are listed", g.locator("#cards .card").count() == LIBRARY_SIZE)
    ok("the scrollbar has the accent colour", "242, 207, 91" in g.evaluate("getComputedStyle(document.documentElement).scrollbarColor"))
    ok("covers show the whole title on hover",
       g.evaluate("[...document.querySelectorAll('#cards .card a')].every(a => a.title && a.title === a.querySelector('p').textContent)"))
    sources = g.evaluate("[...document.querySelector('select[aria-label=Source]').options].slice(1).map(o => o.text)")
    ok("the source menu counts titles", sources and all(s.endswith(")") for s in sources), sources)
    shot(g, "library")

    # Search and filters
    g.fill("#filter", "garden")
    shown = g.locator("#cards .card:visible").count()
    ok("searching narrows the list at once", 0 < shown < LIBRARY_SIZE and "q=garden" in g.url, shown)
    g.fill("#filter", "")
    g.click("nav[aria-label=Filters] >> text=Unread")
    g.wait_for_url("**unread=1**")
    unread = g.locator("#cards .card").count()
    ok("the unread filter is kept in the address", unread < LIBRARY_SIZE)
    ok("every title it shows has unread chapters", g.locator("#cards .card:not(:has(.obi))").count() == 0)
    g.click("nav[aria-label=Filters] a[aria-current]:has-text('Unread')")
    g.wait_for_url("**read=1**")
    read = g.locator("#cards .card").count()
    ok("pressed again it shows only titles read to the end", "unread=" not in g.url and g.locator("#cards .card:has(.obi)").count() == 0
       and unread + read == LIBRARY_SIZE and g.locator("nav[aria-label=Filters] a[aria-current]:has-text('Read')").count() == 1, (unread, read))
    g.click("nav[aria-label=Filters] a[aria-current]:has-text('Read')")
    g.wait_for_function("!location.search.includes('read=')")
    ok("and a third time neither", g.locator("#cards .card").count() == LIBRARY_SIZE)
    g.click("nav[aria-label=Filters] >> text=Unread")
    g.wait_for_url("**unread=1**")
    g.click("text=Clear filters")
    g.wait_for_function("!location.search.includes('unread')")

    # Tags
    g.click("button[data-open=tags]")
    first = g.locator("#tags a").first
    count = int(first.locator("span").inner_text())
    first.click()
    g.wait_for_url("**tag=**")
    with_tag = g.locator("#cards .card").count()
    g.click("button[data-open=tags]")
    g.locator("#tags a[aria-current]").first.click()
    g.wait_for_url("**tag=%2D**")
    without = g.locator("#cards .card").count()
    ok("a tag once keeps titles with it, twice leaves them out", with_tag == count and with_tag + without == LIBRARY_SIZE, (with_tag, without))
    g.goto(APP + "/?sort=title")

    # The categories under Library
    shelves = g.locator("#shelves")
    ok("categories hang under Library", shelves.is_visible() and g.evaluate("getComputedStyle(document.getElementById('shelves')).borderLeftStyle") == "solid")
    g.click("[data-tree]")
    g.reload()
    ok("folding them away is remembered", not g.locator("#shelves").is_visible() and cookie(g, "tree") == "closed")
    g.click("[data-tree]")

    # Settings is a page, with a section for each part
    g.click("aside >> text=Settings")
    g.wait_for_url("**/settings")
    ok("Settings is a page with its sections", all(g.locator(f"#{s}").count() == 1 for s in ("device", "reader", "menu", "automation", "about")))
    folded = lambda: g.evaluate("[...document.querySelectorAll('details.settings-section')].filter(d => d.open).map(d => d.id)")
    ok("every section starts folded", folded() == [], folded())
    g.click("#about > summary")
    ok("a section opens by its heading", folded() == ["about"], folded())
    g.wait_for_function("Object.values(sessionStorage).some(v => v.includes('about'))")  # kept on its toggle event, a moment later
    g.reload()
    ok("and it stays open after a reload", folded() == ["about"], folded())
    ok("About shows the versions", "v2.1" in g.inner_text("#about-facts"), g.inner_text("#about-facts"))
    ok("About says when Suwayomi is a version that was not tested", "was tested with Suwayomi builds" in g.inner_text("#about-facts"))
    visible = lambda: g.evaluate("[...document.querySelectorAll('.settings-section')].filter(s => !s.hidden).map(s => s.id)")
    g.fill("#settings-search", "cover size")
    ok("searching settings keeps only what matches", visible() == ["device"] and g.locator("fieldset:visible").count() == 1, visible())
    g.fill("#settings-search", "telegram")
    ok("a heading inside a section counts", visible() == ["automation"], visible())
    ok("and searching opens what it finds", "automation" in folded(), folded())
    g.fill("#settings-search", "menu")
    ok("a section's own name shows it whole", "menu" in visible() and g.locator("#menu li:visible").count() >= 5)
    g.fill("#settings-search", "zzzz")
    ok("and says when nothing matches", visible() == [] and g.locator("#settings-none").is_visible())
    g.fill("#settings-search", "")
    ok("clearing the search folds them again", folded() == ["about"], folded())
    shot(g, "settings")
    g.goto(APP + "/automation")
    ok("the old Automation address leads to its section", g.url.endswith("/settings#automation"), g.url)
    ok("and opens it", "automation" in folded(), folded())

    # The menu editor
    g.goto(APP + "/settings#menu")
    g.click("#sidebar-order li[data-key=updates] [data-step='-1']")
    g.uncheck("#sidebar-order li[data-key=history] input")
    g.click("#sidebar-save")
    g.wait_for_load_state()
    order = [own(a) for a in g.evaluate("[...document.querySelectorAll('aside nav > div.mt-4 a')].map(a => a.getAttribute('href'))")]
    ok("the menu keeps a new order and hidden places", order[:2] == ["/updates", "/browse"] and "/history" not in order, order)

    # The page the app opens on
    g.goto(APP + "/settings")
    unfold(g)
    g.select_option("select[name=start]", "updates")
    g.goto(APP + "/")
    ok("the app opens on the chosen page", g.url.endswith("/updates"), g.url)
    g.click("aside a:has-text('Mangarove')")
    ok("the logo still opens the library", "/?sort=" in g.url, g.url)
    g.goto(APP + "/settings")
    unfold(g)
    g.select_option("select[name=start]", f"cat-{READING}")
    g.goto(APP + "/")
    ok("or a category", f"cat={READING}" in g.url, g.url)
    g.goto(APP + "/settings")
    unfold(g)
    g.select_option("select[name=start]", "library")

    # Buttons with icons only
    g.goto(APP + f"/m/{MIXED}")
    wide = g.evaluate("document.querySelector('[data-manga-do=refresh]').getBoundingClientRect().width")
    g.goto(APP + "/settings")
    unfold(g)
    g.locator("label:has(input[name=labels][value=icons])").click()
    g.goto(APP + f"/m/{MIXED}")
    narrow = g.evaluate("document.querySelector('[data-manga-do=refresh]').getBoundingClientRect().width")
    ok("icon-only buttons are small and keep their tooltip", narrow <= 48 < wide and g.get_attribute("[data-manga-do=refresh]", "title"), (wide, narrow))

    # Category icons are kept in Suwayomi
    g.goto(APP + "/categories")
    ok("the old Edit categories address leads to its section of Settings", g.url.endswith("/settings#categories"), g.url)
    g.locator(f"li[data-id='{READING}'] [data-pick-icon]").click()
    with g.expect_navigation():  # choosing reloads the page
        g.click("#icon-choices [data-icon=heart]")
    g.goto(APP + "/?sort=title")
    ok("a category icon shows in the menu", g.locator("#shelves .side-link svg.bi-heart").count() == 1)

    # Phones
    p = browser.page(390, 844)
    p.goto(APP + "/updates")
    tabs = p.evaluate("[...document.querySelectorAll('nav.fixed a')].map(a => a.textContent.trim())")
    ok("phones get Library and three places in the bottom bar", tabs == ["Library", "Browse", "Updates", "History"], tabs)
    ok("nothing is too wide on a phone", not p.evaluate("document.documentElement.scrollWidth > innerWidth"))
    p.goto(APP + "/?unread=1")
    ok("on a phone the filters wait behind one button, which counts the ones on",
       p.locator("#library-filters").is_hidden() and p.inner_text("[data-phone-fold=library-tools]").split() == ["Filters", "1"])
    p.click("[data-phone-fold=library-tools]")
    ok("and opens them", p.locator("#library-filters").is_visible() and p.get_attribute("[data-phone-fold=library-tools]", "aria-expanded") == "true")
    p.goto(APP + f"/m/{MIXED}")
    ok("a title's chapter list comes without its controls first", p.locator("#chapter-options").is_hidden() and p.locator("#chapters .chapter").first.is_visible())
    p.click("[data-phone-fold=chapter-tools]")
    ok("which open from one button", p.locator("#chapter-options").is_visible() and p.locator("select[aria-label=Order]").is_visible())
    p.goto(APP + f"/r/{MIXED * 10000 + 3}")
    reader_ready(p)
    ok("the reader's bar keeps room for the title", p.locator("#top #mark").count() == 0 and p.locator("#reader-actions #mark").count() == 1)
    big = browser.page()
    big.goto(APP + f"/r/{MIXED * 10000 + 3}")
    reader_ready(big)
    ok("large screens keep everything in sight", big.locator("#top #mark").is_visible())
    big.goto(APP + "/")
    ok("and the library's filters too", big.locator("#library-filters").is_visible() and big.locator("[data-phone-fold=library-tools]").is_hidden())
    shot(p, "library-phone")

    # Cookies from before the rename to Mangarove
    old = browser.page()
    old.context.add_cookies([{"name": n, "value": v, "domain": "127.0.0.1", "path": BASE or "/", "httpOnly": h} for n, v, h in
                             [("yomu_covers", "small", False), ("yomu_sidebar", "updates.-browse", False), ("yomu_library", f"sort=title&cat={READING}", True)]])
    old.goto(APP + "/")
    names = {c["name"]: c["value"] for c in old.context.cookies()}
    ok("settings from before the rename are kept and moved to the new names",
       f"cat={READING}" in old.url and old.evaluate("document.documentElement.dataset.covers") == "small"
       and names.get("mangarove_covers") == "small" and not [n for n in names if n.startswith("yomu_")], sorted(names))


run(test)
