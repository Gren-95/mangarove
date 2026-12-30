"""Adding, removing, favourites and categories: the page answers at once, without loading again,
and goes back when it did not work; the library knows without being read again from Suwayomi."""
from common import *

LAG = 1.5  # how long the server is held back


def test(browser):
    g = browser.page()
    loads = []
    g.on("framenavigated", lambda frame: loads.append(frame.url))

    def count(which):
        return int(g.locator(f"aside [data-count='{which}']").text_content())

    g.goto(APP + "/")  # the library is known from here on
    g.goto(APP + f"/m/{NOT_IN_LIBRARY}")
    ok("outside the library a title has no category to choose", g.locator("#category").is_hidden() and count("all") == LIBRARY_SIZE)
    loads.clear()
    # In the page itself: a wait in here would hold the test back as well.
    g.evaluate("""(lag) => { const ask = window.fetch; window.fetch = async (...args) => {
        if (String(args[0]).endsWith("/api/manga")) await new Promise((r) => setTimeout(r, lag));
        return ask(...args); }; }""", LAG * 1000)
    started = time.time()
    g.evaluate("document.querySelector('[data-manga-do=add]').click()")
    g.locator("[data-manga-do=remove]").wait_for()
    took = time.time() - started
    ok("Add shows at once, before the server answered", took < 1 and g.locator("[data-manga-do=add]").is_hidden(), f"{took:.2f}s")
    g.wait_for_function(f"document.querySelector('aside [data-count=all]').textContent === '{LIBRARY_SIZE + 1}'")
    ok("then the menu counts it, and the page never loaded again", not loads, loads)
    shot(g, "at-once")

    # Its categories, from the button beside
    g.click("#category")
    g.check(f"#categories input[value='{READING}']")
    ok("the button names the category", g.locator("#category .label").text_content() == "Reading")
    before = count(READING)
    g.wait_for_function("(n) => +document.querySelector(\"aside [data-count='1']\").textContent !== n || document.querySelector('#categories input:disabled') === null", arg=before)
    shot(g, "at-once-categories")
    g.check(f"#categories input[value='{LATER}']")
    g.uncheck(f"#categories input[value='{READING}']")
    until(g, lambda: g.locator("#categories input:disabled").count() == 0)
    ok("moved by two ticks", g.locator("#category .label").text_content() == "Later" and not loads)
    g.keyboard.press("Escape")
    started = time.time()
    g.goto(APP + f"/?cat={LATER}")
    ok("the library has it there right away", g.locator(f".card[data-id='{NOT_IN_LIBRARY}']").count() == 1, f"{time.time() - started:.2f}s")

    # Taken out of the category in sight, it leaves
    g.click("#select-start")
    g.click(f".card[data-id='{NOT_IN_LIBRARY}']")
    select_do(g, "categories")
    g.uncheck(f"#select-categories [data-category='{LATER}']")
    g.wait_for_function("!document.getElementById('toast').hidden && document.getElementById('toast').textContent.includes('Removed')")
    g.keyboard.press("Escape")
    until(g, lambda: g.locator(f".card[data-id='{NOT_IN_LIBRARY}']").is_hidden())
    ok("a title taken out of the category in sight leaves it", g.locator(f".card[data-id='{NOT_IN_LIBRARY}']").is_hidden() and until(g, lambda: count(LATER) == 0))
    g.click("#toast button")
    until(g, lambda: g.locator(f".card[data-id='{NOT_IN_LIBRARY}']").is_visible())
    ok("and Undo brings it back", g.locator(f".card[data-id='{NOT_IN_LIBRARY}']").is_visible() and until(g, lambda: count(LATER) == 1))

    # What does not work is taken back, and said
    g.goto(APP + f"/m/{NOT_IN_LIBRARY}")
    g.route("**/api/manga", lambda route: route.fulfill(status=502, headers={"x-mangarove-error": "1"}, body="No answer"))
    g.click("[data-manga-do=remove]")
    g.keyboard.press("Tab")
    g.locator("dialog[open] button[value=yes]").click()
    g.wait_for_selector("text=No answer")
    ok("a removal that failed is taken back", g.locator("#category").is_visible() and g.locator("[data-manga-do=add]").is_hidden())
    g.keyboard.press("Escape")
    g.unroute("**/api/manga")
    g.click("[data-manga-do=remove]")
    g.locator("dialog[open] button[value=yes]").click()
    g.locator("[data-manga-do=add]").wait_for()
    ok("removed, it offers Add again", until(g, lambda: count("all") == LIBRARY_SIZE))
    g.goto(APP + "/?sort=title")
    ok("and the library is without it", g.locator(f".card[data-id='{NOT_IN_LIBRARY}']").count() == 0 and g.locator(".card").count() == LIBRARY_SIZE)


run(test)
