"""The page of a title: its details, tags, chapter list, and moving it to another source."""
import time
from common import *

ROWS = "[...document.querySelectorAll('.chapter')].filter(r => !r.hidden).map(r => ({id: +r.dataset.id, o: +r.dataset.order, n: +r.dataset.number, read: 'read' in r.dataset, saved: 'saved' in r.dataset}))"
READING_ORDER = "[...document.querySelectorAll('.chapter')].sort((a, b) => a.dataset.order - b.dataset.order)"


def test(browser):
    g = browser.page()
    g.goto(APP + f"/m/{MIXED}")
    column = g.evaluate("(() => { const s = getComputedStyle(document.querySelector('.side-column')); return [s.overflowY, s.position] })()")
    ok("on large screens the details scroll by themselves", column == ["auto", "sticky"], column)
    link = g.locator("#other-actions a[target=_blank]")
    ok("Move and the source's page are under Other", g.locator("#panel-other #other-actions a[href$='/move']").count() == 1
       and g.locator("main .flex a[href$='/move']:not(#other-actions a)").count() == 0)
    ok("a link to the title at its source", link.get_attribute("href") == f"https://example.com/title/{MIXED}" and link.get_attribute("rel") == "noopener noreferrer")
    rows = g.evaluate(ROWS)
    ok("every chapter, newest first", len(rows) == 90 and rows[0]["o"] == 89, len(rows))
    ok("rows show the group and the upload date", "Team Tide" in g.inner_text(".chapter") or "Night Owls" in g.inner_text(".chapter"))
    shot(g, "title")

    # Order and filters, kept in the address and remembered for the title
    choose(g, "Order", "Oldest first", "order")
    g.wait_for_url("**order=old**")
    ok("oldest first", [r["o"] for r in g.evaluate(ROWS)][:3] == [0, 1, 2])
    until(g, lambda: g.locator("#order[open]").count() == 1)
    ok("the panel stays open after a choice, and says what is chosen", g.inner_text("#order [role=group][aria-label=Order] a[aria-current]") == "Oldest first")
    choose(g, "Order by", "By number", "order")
    g.wait_for_url("**by=number**")
    until(g, lambda: g.locator("#order[open]").count() == 1)
    g.keyboard.press("Escape")
    choose(g, "Unread", "Only")
    g.wait_for_url("**f=unread**")
    rows = g.evaluate(ROWS)
    ok("only unread", len(rows) == 60 and not any(r["read"] for r in rows), len(rows))
    choose(g, "Unread", "Hide")
    g.wait_for_url("**f=-unread**")
    ok("the button counts it, and a chip names it", g.inner_text("[data-open=filters] [data-filter-count]") == "1" and "Unread: hidden" in g.inner_text(".filter-chips"))
    ok("leave unread out", len(g.evaluate(ROWS)) == 30)
    g.goto(APP + f"/m/{MIXED}")
    ok("the choice is remembered for the title", "-unread" in str(changes("setMangaMeta")) and len(g.evaluate(ROWS)) == 30)
    g.goto(APP + f"/m/{MIXED}?order=new&by=source&f=")

    # Actions keep their meaning whatever is shown
    g.goto(APP + f"/m/{MIXED}?order=new&by=number&f=downloaded")
    expected = g.evaluate(f"{READING_ORDER}.filter(r => !('read' in r.dataset) && !('saved' in r.dataset)).slice(0, 5).map(r => +r.dataset.id)")
    tool(g, "button[data-download-next='5']")
    g.click("button[data-download-next='5']")
    g.wait_for_url("**/downloads")
    queued = [i for entry in changes("enqueueChapterDownloads") for i in entry["variables"]["ids"]]
    ok("Next 5 takes the next unread in reading order, also hidden ones", queued == expected, (queued, expected))
    g.goto(APP + f"/m/{MIXED}?order=old&by=source&f=")
    target = MIXED * 10000 + 50
    g.click(f".chapter[data-id='{target}'] [data-menu]")
    g.click("#chapter-actions [data-act=read-before]")
    g.wait_for_function(f"!document.querySelector('.chapter[data-id=\"{MIXED * 10000 + 49}\"]:not([data-read])')")
    marked = changes("updateChapters")[-1]["variables"]["ids"]
    ok("Mark all earlier as read means earlier in reading order", sorted(marked) == list(range(MIXED * 10000 + 31, target)), len(marked))

    # Jumps
    g.goto(APP + f"/m/{MIXED}?order=new&by=source&f=")
    in_view = "(r => { const b = r.getBoundingClientRect(); return b.top >= 0 && b.bottom <= innerHeight })"
    tool(g, "[data-jump=stopped]")
    g.click("[data-jump=stopped]")
    ok("Where I stopped scrolls to the chapter to read next", g.evaluate(f"{in_view}(document.querySelector('.chapter[data-next]'))"))
    tool(g, "form[data-jump=number] input")
    g.fill("form[data-jump=number] input", "77")
    g.press("form[data-jump=number] input", "Enter")
    g.wait_for_function(f"(r => {in_view}(r) && r.classList.contains('flash'))(document.querySelector('.chapter[data-number=\"77\"]'))", timeout=3000)
    ok("Go to chapter scrolls there", True)
    # A jump over a thousand rows has to land right too.
    g.goto(APP + f"/m/{BIG}?order=old&by=source&f=")
    number = g.evaluate("[...document.querySelectorAll('.chapter')].at(-40).dataset.number")
    tool(g, "form[data-jump=number] input")
    g.fill("form[data-jump=number] input", number)
    g.press("form[data-jump=number] input", "Enter")
    ok("Go to chapter lands right in a list of 1,200", until(g, lambda: g.evaluate(f"{in_view}(document.querySelector('.chapter[data-number=\"{number}\"]'))"), 4), number)
    g.goto(APP + f"/m/{MIXED}?f=device")
    ok("On this device: nothing is kept yet", len(g.evaluate(ROWS)) == 0 and g.locator("#chapters-none").is_visible())

    # Two groups with the same chapter number
    g.goto(APP + f"/r/{DUPLICATE_NUMBERS * 10000 + 3}")
    reader_ready(g)
    ok("the next chapter skips another group's copy of the same number",
       g.evaluate("document.querySelector('.part').dataset.next") == str(DUPLICATE_NUMBERS * 10000 + 5))

    # Tags
    g.goto(APP + f"/m/{MANY_TAGS}")
    # Chips below the second row are cut off by the folded box.
    shown = "(() => { const box = document.getElementById('tags').getBoundingClientRect(); return [...document.querySelectorAll('#tags > span')].filter(t => t.getBoundingClientRect().bottom <= box.bottom + 1).length })()"
    rows = "new Set([...document.querySelectorAll('#tags > span')].filter(t => t.getBoundingClientRect().bottom <= document.getElementById('tags').getBoundingClientRect().bottom + 1).map(t => Math.round(t.getBoundingClientRect().top))).size"
    ok("tags show two rows at first", g.evaluate(rows) == 2 and 0 < g.evaluate(shown) < 13, (g.evaluate(rows), g.evaluate(shown)))
    g.click("[data-unfold=tags]")
    ok("Show all shows the rest", g.evaluate(shown) == 13 and g.inner_text("[data-unfold=tags]") == "Show fewer")
    g.click("[data-unfold=tags]")
    ok("and folds them again", g.evaluate(shown) < 13)
    about = "(() => { const p = document.getElementById('about'); return [p.clientHeight, parseFloat(getComputedStyle(p).lineHeight)] })()"
    height, line = g.evaluate(about)
    ok("the description shows two lines at first", height <= line * 2 + 1 and g.locator("[data-unfold=about]").is_visible(), (height, line))
    g.click("[data-unfold=about]")
    ok("More shows all of it", g.evaluate(about)[0] > line * 2 + 1 and g.inner_text("[data-unfold=about]") == "Less")
    g.goto(APP + f"/m/{NO_TAGS}")
    ok("no button when nothing is cut off", g.locator("[data-unfold=tags]").is_hidden())
    g.goto(APP + f"/m/{MANY_TAGS}")
    ok("a tag can also be looked for in the source", g.locator("#tags a[title='Look for it in this source']").count() >= 8)
    g.locator("#tags > span a").first.click()
    g.wait_for_url("**tag=**")
    ok("a tag opens the library with it", g.locator("#cards .card").count() >= 1)
    g.go_back()
    g.wait_for_url(f"**/m/{MANY_TAGS}")
    g.goto(APP + f"/m/{NO_TAGS}")
    ok("a title without tags says so, with Refresh", "No tags yet" in g.inner_text("#tags") and g.locator("#tags button").count() == 1)

    # About, Comments and Other
    g.goto(APP + f"/m/{MIXED}")
    selected = lambda: g.evaluate("document.querySelector('[role=tab][aria-selected=true]').dataset.tab")
    panels = lambda: g.evaluate("[...document.querySelectorAll('[role=tabpanel]')].filter(p => !p.hidden).map(p => p.id)")
    ok("About is open at first, alone", selected() == "about" and panels() == ["panel-about"])
    ok("with the status, source and tags above the description",
       g.evaluate("['status', 'tags', 'about'].every(id => document.getElementById('panel-about').contains(document.getElementById(id)))"))
    g.click("#tab-comments")
    ok("a tab opens its part and closes the others", selected() == "comments" and panels() == ["panel-comments"])
    g.keyboard.press("ArrowRight")
    ok("arrow keys move between the tabs", selected() == "other" and g.evaluate("document.activeElement.id") == "tab-other")
    g.keyboard.press("Home")
    ok("Home goes to the first", selected() == "about")
    g.keyboard.press("End")
    g.reload()
    ok("the last tab is remembered on this device", selected() == "other" and panels() == ["panel-other"])

    # Categories and the library
    g.goto(APP + f"/m/{MIXED}")
    g.click("#tab-other")  # categories are under Other
    g.check(f"#categories input[value='{LATER}']")
    g.wait_for_timeout(300)
    g.goto(APP + f"/?cat={LATER}")
    ok("a category ticked on the title holds it", g.locator("#cards .card").count() == 1)

    # A title that is not in the library yet
    g.goto(APP + f"/m/{NOT_IN_LIBRARY}")
    ok("Add to library stands beside the button to read, in another colour", g.evaluate("""(() => {
        const [read, add] = ["a[href$='/continue']", "[data-manga-do=add]"].map((s) => document.querySelector(s)), [r, a] = [read, add].map((e) => e.getBoundingClientRect());
        return a.left >= r.right && Math.abs(a.top - r.top) < 2 && getComputedStyle(read).backgroundColor !== getComputedStyle(add).backgroundColor; })()"""))
    g.click("text=Add to library")
    g.wait_for_selector("text=In library")
    ok("a title from a source can be added", True)

    # 1200 chapters
    started = time.time()
    g.goto(APP + f"/m/{BIG}?order=old&by=number&f=")
    took = time.time() - started
    ok("1200 chapters stay quick", g.locator(".chapter").count() == 1200 and took < 3, f"{took:.2f}s")

    # Moving a title to another source keeps what was read
    g.goto(APP + f"/m/{MIXED}/move/{NOT_IN_LIBRARY + 1}")
    shot(g, "move")
    g.click("button[data-move-from]")
    g.wait_for_url(f"**/m/{NOT_IN_LIBRARY + 1}")
    # The move goes on in the background; the menu says when it is done.
    g.wait_for_function("document.querySelector('aside [data-work]')?.innerText.includes('Moved')", timeout=15000)
    names = [e["name"] for e in changes()]
    ok("moving marks read chapters and swaps the titles in the library", "updateChapters" in names and names.count("updateManga") >= 2, names[-5:])


run(test)
