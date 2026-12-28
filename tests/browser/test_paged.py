"""Paged reading: one page or two at a time, right to left or left to right, with tap zones, swipes
and arrow keys; progress and the next chapter work as in the strip; remembered per title."""
from common import *

CHAPTER = MIXED * 10000 + 33  # not read yet


def choose(g, name, value):
    g.evaluate("document.documentElement.classList.remove('immersed')")
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
    g.check(f"#settings-form input[name='{name}'][value='{value}']", force=True)
    g.click("#settings [data-close]")
    g.wait_for_timeout(300)


def count(g, wanted=None):
    """The page count; with `wanted`, once it shows that page (scrolling snaps, then the reader notices)."""
    if wanted:
        try:
            g.wait_for_function("(w) => document.getElementById('count').textContent.startsWith(w)", arg=wanted, timeout=3000)
        except Exception:
            pass
    return g.evaluate("document.getElementById('count').textContent")  # the bars may be hidden


def tap(g, share):
    """A tap at this share of the pages' width, in the middle of the screen."""
    box = g.evaluate("(() => { const b = document.getElementById('strip').getBoundingClientRect(); return [b.left, b.width] })()")
    g.mouse.click(box[0] + box[1] * share, 450)


def settle(g):
    g.wait_for_timeout(450)  # scrolling snaps, then the reader notices the page


def test(browser):
    g = browser.page(1280, 900)
    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)
    tabs = g.evaluate("[...document.querySelectorAll('#reader-tabs [role=tab]')].map(t => t.dataset.group)")
    ok("the reader's settings come in six tabs", tabs == ["pages", "light", "images", "scroll", "screen", "more"], tabs)
    choose(g, "mode", "single")
    ok("paged, the tab about scrolling is gone, and the direction is there",
       g.evaluate("['#reader-tabs [data-group=scroll]', '#settings [data-setting=direction]', '#settings [data-setting=gap]'].map(s => getComputedStyle(document.querySelector(s)).display === 'none')") == [True, False, True])
    s = browser.page(1280, 900)
    s.context.add_cookies([{"name": "mangarove_mode", "value": "single", "url": APP}])
    s.goto(APP + "/settings#reader")
    pages = s.evaluate("document.querySelector('[data-group=pages] .group-summary').textContent")
    ok("on the Settings page a folded box says what is chosen", pages == "One page, Right to left, Normal width", pages)
    s.evaluate("document.querySelectorAll('#reader details').forEach(d => d.open = true)")
    s.check("#settings-form input[name='mode'][value='strip']", force=True)
    pages = s.evaluate("document.querySelector('[data-group=pages] .group-summary').textContent")
    ok("and follows a change", pages == "Long strip, Normal width, No gap", pages)
    settle(g)
    first = g.evaluate("(() => { const r = document.querySelector('.page').getBoundingClientRect(); return [r.top, r.height, innerHeight] })()")
    ok("one page fills the screen", abs(first[1] - first[2]) < 2, first)
    g.evaluate("document.documentElement.classList.remove('immersed')")
    ok("the strip's own buttons that make no sense here are gone", g.evaluate("getComputedStyle(document.getElementById('auto')).display") == "none")

    # Right to left, the default: the next page is on the left
    tap(g, 0.15)
    settle(g)
    ok("a tap on the left turns to the next page, reading right to left", count(g, "2 /").startswith("2 /"), count(g))
    top = g.evaluate("document.querySelectorAll('.page')[1].getBoundingClientRect().top")
    ok("which fills the screen exactly", abs(top) < 2, top)
    tap(g, 0.85)
    settle(g)
    ok("a tap on the right goes back", count(g, "1 /").startswith("1 /"))
    g.keyboard.press("ArrowLeft")
    settle(g)
    ok("the left arrow turns to the next page", count(g, "2 /").startswith("2 /"))
    g.keyboard.press("ArrowRight")
    settle(g)
    ok("and the right one back", count(g, "1 /").startswith("1 /"))
    bars = g.evaluate("document.documentElement.classList.contains('immersed')")
    tap(g, 0.5)
    ok("a tap in the middle shows or hides the bars", g.evaluate("document.documentElement.classList.contains('immersed')") != bars)

    # Left to right, and swipes
    choose(g, "direction", "ltr")
    tap(g, 0.85)
    settle(g)
    ok("left to right, the right side turns forward", count(g, "2 /").startswith("2 /"), count(g))
    g.mouse.move(900, 450)
    g.mouse.down()
    g.mouse.move(500, 460, steps=6)
    g.mouse.up()
    settle(g)
    ok("a swipe to the left brings the next page", count(g, "3 /").startswith("3 /"), count(g))
    g.mouse.move(400, 450)
    g.mouse.down()
    g.mouse.move(800, 440, steps=6)
    g.mouse.up()
    settle(g)
    ok("and a swipe to the right the one before", count(g, "2 /").startswith("2 /"), count(g))

    # The end of the chapter: read, and the next one follows
    for _ in range(4):
        g.keyboard.press("ArrowRight")
        settle(g)
    g.wait_for_function(f"document.querySelectorAll('.part').length >= 2", timeout=15000)
    read = [e for e in changes("updateChapter") if e["variables"]["id"] == CHAPTER and e["variables"]["p"].get("isRead")]
    ok("turning past the last page marks the chapter read and adds the next one", bool(read))
    g.keyboard.press("ArrowRight")
    settle(g)
    ok("and reading goes on into it", own(g.evaluate("location.pathname")) == f"/r/{CHAPTER + 1}", g.evaluate("location.pathname"))

    # Two pages
    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)
    choose(g, "mode", "double")
    settle(g)
    tops = g.evaluate("[...document.querySelectorAll('.part')[0].querySelectorAll('.page')].slice(0, 4).map(p => [Math.round(p.getBoundingClientRect().top), Math.round(p.getBoundingClientRect().left)])")
    ok("two pages side by side on a wide screen", tops[0][0] == tops[1][0] and tops[0][1] != tops[1][1] and tops[2][0] > tops[0][0], tops)
    ok("left to right, the first is on the left", tops[0][1] < tops[1][1])
    choose(g, "direction", "rtl")
    tops = g.evaluate("[...document.querySelectorAll('.page')].slice(0, 2).map(p => Math.round(p.getBoundingClientRect().left))")
    ok("right to left, the first is on the right", tops[0] > tops[1], tops)
    ok("two pages count as both", count(g, "1–2 /").startswith("1–2 /"), count(g))
    tap(g, 0.15)
    settle(g)
    ok("a turn goes to the next pair", count(g, "3–4 /").startswith("3–4 /"), count(g))
    phone = browser.page(390, 844)
    phone.context.add_cookies([{"name": "mangarove_mode", "value": "double", "url": APP}])
    phone.goto(APP + f"/r/{CHAPTER}")
    reader_ready(phone)
    pair = phone.evaluate("[...document.querySelectorAll('.page')].slice(0, 2).map(p => Math.round(p.getBoundingClientRect().top))")
    ok("on a narrow screen two pages become one", pair[0] != pair[1], pair)

    # Kept for this title only
    g.evaluate("document.documentElement.classList.remove('immersed')")
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
    g.check("#own-layout", force=True)
    g.check("#settings-form input[name='mode'][value='single']", force=True)
    g.click("#settings [data-close]")
    ok("how pages turn can be kept for one title", f"{MIXED}-" in cookie(g, "layout") and "-single-rtl" in cookie(g, "layout"), cookie(g, "layout"))
    g.goto(APP + f"/r/{SPARE * 10000 + 1}")
    reader_ready(g)
    ok("other titles turn pages the general way", g.evaluate("document.documentElement.dataset.mode") == "double")
    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)
    ok("and the title keeps its own", g.evaluate("document.documentElement.dataset.mode") == "single")


run(test)
