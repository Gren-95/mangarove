"""Choosing several titles, or chapters, and changing them at once."""
import time
from common import *


def selected(g):
    return g.evaluate("[...document.querySelectorAll('#cards .card.selected')].map(c => +c.dataset.id)")


def card(g, n):
    return g.locator("#cards .card:visible").nth(n)


def test(browser):
    g = browser.page()
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    ok("Select starts choosing, with a bar", g.locator("#selection").is_visible() and "0 selected" in g.inner_text("#selection-count"))
    card(g, 0).click()
    card(g, 1).click()
    ok("tapping covers chooses them instead of opening them", len(selected(g)) == 2 and g.url.endswith("sort=title"), selected(g))
    card(g, 5).click(modifiers=["Shift"])
    ok("Shift chooses a range", len(selected(g)) == 6, selected(g))
    card(g, 1).click()
    ok("tapping again leaves one out", len(selected(g)) == 5)
    g.keyboard.press("Escape")
    ok("Esc ends choosing", not g.locator("#selection").is_visible() and not selected(g))

    # Select all takes what the filters show
    g.goto(APP + f"/?sort=title&cat={READING}")
    shown = g.locator("#cards .card").count()
    g.click("#select-start")
    g.click("[data-select=all]")
    ok("All shown takes only what the category shows", len(selected(g)) == shown < LIBRARY_SIZE, (len(selected(g)), shown))

    # Categories: half ticked, one call for all, undo
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    g.click("[data-select=all]")
    g.click("[data-select=categories]")
    reading = g.locator(f"#select-categories [data-category='{READING}']")
    ok("a category only some have is half ticked", reading.evaluate("b => b.indeterminate && !b.checked"))
    later = g.locator(f"#select-categories [data-category='{LATER}']")
    started = time.time()
    later.check()
    g.wait_for_function("!document.getElementById('toast').hidden && document.getElementById('toast').textContent.includes('Added')")
    calls = changes("updateMangasCategories")
    ok(f"{LIBRARY_SIZE} titles go into a category in one call, at once", len(calls) == 1 and len(calls[0]["variables"]["ids"]) == LIBRARY_SIZE and time.time() - started < 3,
       f"{time.time() - started:.2f}s")
    shot(g, "selection")
    g.keyboard.press("Escape")
    g.click("#toast button:has-text('Undo')")
    until(g, lambda: len(changes("updateMangasCategories")) == 2)
    undo = changes("updateMangasCategories")[-1]["variables"]
    ok("Undo takes them out again", undo["p"] == {"removeFromCategories": [LATER]} and len(undo["ids"]) == LIBRARY_SIZE)

    # Mark read, after saying to how many
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    card(g, 0).click()
    card(g, 1).click()
    first, second = selected(g)
    g.click("[data-select=read]")
    agree(g)
    g.wait_for_load_state()
    g.wait_for_function("!document.getElementById('selection') || document.getElementById('selection').hidden")
    marked = {c for e in changes("updateChapters") for c in e["variables"]["ids"]}
    ok("Read marks every chapter of the chosen titles", marked and all(c // 10000 in (first, second) for c in marked), len(marked))

    # Remove, and undo
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    card(g, 2).click()
    gone = selected(g)
    g.click("[data-select=remove]")
    g.wait_for_function("document.getElementById('toast').textContent.includes('Removed')")
    ok("Remove takes it out of the library and off the page", changes("updateMangas")[-1]["variables"] == {"ids": gone, "in": False}
       and g.locator(f"#cards .card[data-id='{gone[0]}']").is_hidden())
    g.click("#toast button:has-text('Undo')")
    g.wait_for_function(f"!document.querySelector('#cards .card[data-id=\"{gone[0]}\"]').hidden")
    ok("Undo puts it back", changes("updateMangas")[-1]["variables"] == {"ids": gone, "in": True})

    # Some fail: they stay chosen, with why
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    for n in range(4):
        card(g, n).click()
    chosen = selected(g)
    mock("/__control", {"fail_refresh": chosen[1:3]})
    g.click("[data-select=refresh]")
    g.wait_for_function("document.getElementById('toast').textContent.includes('in the background')")
    ok("refreshing goes on in the background, and choosing ends", not selected(g) and not g.locator("#selection").is_visible())
    g.wait_for_function("[...document.querySelectorAll('aside [data-work] [data-task]')].some(l => !l.dataset.running)", timeout=15000)
    line = g.inner_text("aside [data-work]")
    ok("the menu says how it went, with the reason for those that failed", "2 of 4 not refreshed" in line and "site itself has a fault" in line, line)
    g.goto(APP + "/history")
    ok("also on another page", "2 of 4 not refreshed" in g.inner_text("aside [data-work]"))
    mock("/__control", {"fail_refresh": []})

    # Chapters on the page of a title
    g.goto(APP + f"/m/{MIXED}?order=old&by=source&f=")
    g.click("#chapters-select")
    rows = g.locator(".chapter")
    rows.nth(40).locator("a").click()
    rows.nth(44).locator("a").click(modifiers=["Shift"])
    ok("chapters are chosen the same way", g.locator(".chapter.selected").count() == 5)
    g.click("[data-select=bookmark]")
    g.wait_for_function("!document.querySelector('.chapter.selected')")
    marked = changes("updateChapters")[-1]["variables"]
    ok("and changed at once", sorted(marked["ids"]) == [MIXED * 10000 + n for n in range(41, 46)] and marked["on"] is True
       and g.locator(".chapter[data-marked]").count() >= 5, marked)

    # Phones: holding a cover starts choosing
    p = browser.page(390, 844)
    p.goto(APP + "/?sort=title")
    box = p.locator("#cards .card").first.bounding_box()
    p.mouse.move(box["x"] + 30, box["y"] + 30)
    p.evaluate("""(() => { const c = document.querySelector('#cards .card');
      c.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerType: 'touch' })); })()""")
    p.wait_for_timeout(700)
    ok("holding a cover starts choosing, with that one chosen", p.locator("#selection").is_visible() and p.locator("#cards .card.selected").count() == 1)


run(test)
