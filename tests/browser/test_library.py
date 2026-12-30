"""The library, the menu and the settings that shape them."""
from common import *


def test(browser):
    g = browser.page()
    g.goto(APP + "/?sort=title")
    ok("all titles are listed", g.locator("#cards .card").count() == LIBRARY_SIZE)
    ok("the scrollbar has the accent colour", "242, 207, 91" in g.evaluate("getComputedStyle(document.documentElement).scrollbarColor"))
    ok("covers show the whole title on hover",
       g.evaluate("[...document.querySelectorAll('#cards .card a')].every(a => a.title && a.title === a.querySelector('p').textContent)"))
    sources = g.evaluate("[...[...document.querySelectorAll('#filters select')].at(-1).options].slice(1).map(o => o.textContent.trim())")
    ok("the sources count their titles", sources and all(re.search(r"\(\d+\)$", s) for s in sources), sources)
    shot(g, "library")
    g.click("[data-open=filters]")
    source = g.locator("#filters select").last
    with g.expect_navigation():
        source.select_option(index=1)
    ok("a source is chosen from a menu, and the panel stays open", "source=" in g.url
       and until(g, lambda: g.locator("#filters[open]").count() == 1 and source.evaluate("s => s.selectedIndex > 0 && s === document.activeElement")), g.url)
    g.goto(APP + "/?sort=title")

    # Search and filters
    g.fill("#filter", "garden")
    shown = g.locator("#cards .card:visible").count()
    ok("searching narrows the list at once", 0 < shown < LIBRARY_SIZE and "q=garden" in g.url, shown)
    g.fill("#filter", "")
    choose(g, "Unread", "Only")
    g.wait_for_url("**unread=1**")
    unread = g.locator("#cards .card").count()
    ok("the unread filter is kept in the address", unread < LIBRARY_SIZE)
    ok("every title it shows has unread chapters", g.locator("#cards .card:not(:has(.obi))").count() == 0)
    until(g, lambda: g.locator("#filters[open]").count() == 1)
    ok("the panel stays open after a choice", g.locator("#filters[open]").count() == 1)
    choose(g, "Unread", "Hide")
    g.wait_for_url("**&read=1**")
    read = g.locator("#cards .card").count()
    ok("Hide shows only titles read to the end", "unread=" not in g.url and g.locator("#cards .card:has(.obi)").count() == 0
       and unread + read == LIBRARY_SIZE and g.inner_text(".filter-chips").strip() == "Unread: hidden", (unread, read))
    until(g, lambda: g.locator("#filters[open]").count() == 1)
    g.keyboard.press("Escape")
    g.click(".filter-chips a")
    g.wait_for_function("!location.search.includes('read=')")
    ok("its chip takes it off", g.locator("#cards .card").count() == LIBRARY_SIZE)
    choose(g, "Unread", "Only")
    g.wait_for_url("**unread=1**")
    until(g, lambda: g.locator("#filters[open]").count() == 1)
    g.click("text=Clear filters")
    g.wait_for_function("!location.search.includes('unread')")

    # Tags
    until(g, lambda: g.locator("#filters[open]").count() == 1)
    g.click("#tags > summary")
    first = g.locator("#tags a").first
    count = int(first.locator("span").inner_text())
    first.click()
    g.wait_for_url("**tag=**")
    with_tag = g.locator("#cards .card").count()
    until(g, lambda: g.locator("#filters[open]").count() == 1)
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
    ok("a section opens as a page of its own", folded() == ["about"] and g.url.endswith("/settings#about") and not g.locator("#settings-search").is_visible() and not g.locator("#reader").is_visible(), folded())
    g.reload()
    ok("and it stays open after a reload", folded() == ["about"], folded())
    ok("and links to what changed in this version", "/releases/tag/v" in g.locator("#about nav a").nth(1).get_attribute("href"))
    ok("About shows the versions", "v2.1" in g.inner_text("#about-facts"), g.inner_text("#about-facts"))
    ok("About says when Suwayomi is a version that was not tested", "was tested with Suwayomi builds" in g.inner_text("#about-facts"))
    g.click("#about > summary")
    until(g, lambda: g.locator("#settings-search").is_visible())
    ok("and its heading leads back to the list", folded() == [] and g.url.endswith("/settings") and g.locator("#reader").is_visible(), g.url)
    g.click("#reader > summary")
    g.go_back()
    until(g, lambda: g.locator("#settings-search").is_visible())
    ok("the browser's own Back does too", folded() == [], g.url)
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
    ok("clearing the search folds them again", folded() == [], folded())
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
    wide = g.evaluate("document.querySelector('[data-refresh-work]').getBoundingClientRect().width")
    g.goto(APP + "/settings")
    unfold(g)
    g.locator("label:has(input[name=labels][value=icons])").click()
    g.goto(APP + f"/m/{MIXED}")
    narrow = g.evaluate("document.querySelector('[data-refresh-work]').getBoundingClientRect().width")
    ok("icon-only buttons are small and keep their tooltip", narrow <= 48 < wide and g.get_attribute("[data-refresh-work]", "title"), (wide, narrow))

    # Category icons are kept in Suwayomi
    g.goto(APP + "/categories")
    ok("the old Edit categories address leads to its section of Settings", g.url.endswith("/settings#categories"), g.url)
    row = g.locator(f"#category-order li[data-id='{READING}']")
    names = lambda: g.evaluate("[...document.querySelectorAll('#category-order li')].map(li => li.dataset.name)")
    before = names()
    grip, last = row.locator("[data-grip]").bounding_box(), g.locator("#category-order li").last.bounding_box()
    x, y = grip["x"] + 20, grip["y"] + 20
    g.mouse.move(x, y)
    g.mouse.down()
    g.mouse.move(x, last["y"] + last["height"] - 10, steps=12)
    held = row.get_attribute("data-dragging") is not None
    g.mouse.up()
    ok("a category is dragged by its handle to the end", held and names() == before[1:] + before[:1], (before, names()))
    row.locator("[data-grip]").focus()
    for _ in before[1:]:
        g.keyboard.press("ArrowUp")
    ok("the arrow keys on the handle bring it back, and say so", names() == before and "1" in g.inner_text("#category-moved"), names())
    g.wait_for_load_state("networkidle")
    g.reload()
    ok("and the order is kept", names() == before, names())
    row.locator("[data-open]").click()
    ok("the menu of a category is headed by its name", g.inner_text("#category-menu-title") == before[0]
       and g.locator("#category-menu [data-category-do]:visible").count() == 5)
    g.click("[data-category-do=icon]")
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
    ok("the filters wait behind one button, which counts the ones on",
       not p.locator("#filters").is_visible() and p.text_content("[data-open=filters]").replace("Filters", "").split() == ["1"], p.inner_text("[data-open=filters]"))
    p.click("[data-open=filters]")
    p.wait_for_timeout(300)
    ok("and open from the bottom, inside the window", p.evaluate("(b => Math.abs(b.bottom - innerHeight) < 2 && b.left === 0 && b.right === innerWidth)(document.getElementById('filters').getBoundingClientRect())"))
    shot(p, "library-phone-filters")
    p.goto(APP + f"/m/{MIXED}")
    ok("a title's chapter list comes without its lesser tools", p.locator("[data-jump=stopped]").is_hidden() and p.locator("#chapters .chapter").first.is_visible())
    tool(p, "[data-jump=stopped]")
    ok("which open from one button", p.locator("[data-jump=number]").is_visible())
    p.goto(APP + f"/r/{MIXED * 10000 + 3}")
    reader_ready(p)
    ok("the reader's bar keeps room for the title", p.locator("#top #mark").count() == 0 and p.locator("#reader-actions #mark").count() == 1)
    big = browser.page()
    big.goto(APP + f"/r/{MIXED * 10000 + 3}")
    reader_ready(big)
    ok("large screens keep everything in sight", big.locator("#top #mark").is_visible())
    big.goto(APP + "/")
    big.click("[data-open=filters]")
    ok("there the filters open under their button", big.evaluate("(([b, p]) => p.top >= b.bottom && Math.abs(p.left - b.left) < 2 && p.bottom <= innerHeight)([document.querySelector('[data-open=filters]'), document.getElementById('filters')].map(e => e.getBoundingClientRect()))"))
    shot(big, "library-filters")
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
