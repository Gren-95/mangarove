"""Quicker ways around: reading on from the library, what is new on the way to Updates, swiping a row,
pulling a page down, finding anything by name, and pages that fade into each other."""
from common import *

# A finger that goes `dx` to the left over a row, starting in its middle or at `from`.
SWIPE = """([selector, dx, from]) => { const row = document.querySelector(selector), box = row.getBoundingClientRect();
  const x = from ?? box.left + box.width / 2, y = box.top + 20;
  const send = (type, at) => row.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, isPrimary: true, pointerType: 'touch', clientX: at, clientY: y }));
  send('pointerdown', x); send('pointermove', x - 15); send('pointermove', x - dx); const armed = row.className; send('pointerup', x - dx); return armed; }"""
PULL = """(dy) => { const send = (type, y) => { const e = new Event(type, { bubbles: true }); e.touches = type === 'touchend' ? [] : [{ clientY: y }]; document.body.dispatchEvent(e); };
  scrollTo(0, 0); send('touchstart', 100); send('touchmove', 100 + dy); const seen = !document.getElementById('pull').hidden; send('touchend'); return seen; }"""


def test(browser):
    p = browser.page(390, 844)
    p.goto(APP + "/")
    row = p.locator("#resume a")
    ok("the library starts with the titles to read on", 1 <= row.count() <= 8 and row.first.get_attribute("href").endswith("/continue"), row.count())
    p.fill("#filter", "a")
    p.wait_for_timeout(300)
    ok("not while searching", p.locator("#resume").is_hidden())
    p.goto(APP + "/?unread=1")
    ok("nor in a filtered library", p.locator("#resume").count() == 0)
    p.goto(APP + "/")
    note = p.locator("#duplicates-note")
    if note.count():
        p.click("[data-dupes-seen]")
        p.reload()
        ok("the note about titles twice stays away once put away", note.count() == 0)
    p.click("#select-start")
    p.locator("#cards .card:visible").first.click()
    bar = p.evaluate("[...document.querySelectorAll('#selection > :is(span, button)')].map(e => e.getBoundingClientRect()).map(b => Math.round(b.top + b.height / 2))")
    ok("what to do with the titles chosen is one row on a phone", max(bar) - min(bar) < 4, bar)
    ok("with the count in full", p.evaluate("(e => e.scrollWidth <= e.clientWidth)(document.getElementById('selection-count'))"))

    fresh = p.locator("nav.fixed [data-fresh]")
    p.goto(APP + "/")
    ok("Updates says how many titles have something new", fresh.count() == 1 and int(fresh.locator("[aria-hidden]").inner_text().strip("+")) > 0)
    p.goto(APP + "/updates")
    ok("not on the page itself", fresh.count() == 0)
    p.goto(APP + "/history")
    ok("nor after it was opened", fresh.count() == 0)

    # Swiping
    p.goto(APP + f"/m/{MIXED}")
    unread = "#chapters .chapter:not([data-read]):not([hidden])"
    one = f"#chapters .chapter[data-id='{p.locator(unread).first.get_attribute('data-id')}']"
    p.locator(one).scroll_into_view_if_needed()
    p.evaluate(SWIPE, [one, 40, None])
    p.wait_for_timeout(300)
    ok("a short swipe does nothing", p.locator(one + "[data-read]").count() == 0)
    p.evaluate(SWIPE, [one, 100, 385])
    p.wait_for_timeout(300)
    ok("nor one from the edge, which is the phone's own", p.locator(one + "[data-read]").count() == 0)
    ok("the row shows that it counts", "armed" in p.evaluate(SWIPE, [one, 100, None]))
    ok("a chapter swiped away is read", until(p, lambda: p.locator(one + "[data-read]").count() == 1))
    p.click("#toast button")
    ok("Undo takes it back", until(p, lambda: p.locator(one + "[data-read]").count() == 0))
    p.reload()
    ok("on the server too", p.locator(one + "[data-read]").count() == 0)
    p.goto(APP + "/updates")
    first = p.locator("li.upd[data-swipe]").first.get_attribute("data-swipe")
    p.evaluate(SWIPE, [f"li.upd[data-swipe='{first}']", 100, None])
    ok("a title on Updates can be swiped too", until(p, lambda: p.locator(f"li.upd[data-swipe='{first}'][data-read]").count() == 1))
    p.click("#toast button")
    ok("and taken back", until(p, lambda: p.locator(f"li.upd[data-swipe='{first}']:not([data-read])").count() == 1))
    ok("in a browser its own pull to reload stays", p.locator("#pull").count() == 0)

    # Pulling, in the app on the home screen
    home = browser.page(390, 844)
    home.add_init_script("Object.defineProperty(navigator, 'standalone', { value: true })")
    home.goto(APP + "/updates")
    home.evaluate("() => { const b = document.querySelector('[data-check=run]'); window.asked = 0; b.addEventListener('click', (e) => { e.stopPropagation(); window.asked++; }); }")
    home.evaluate(PULL, 60)
    ok("a short pull asks for nothing", home.evaluate("window.asked") == 0)
    ok("a long one shows its sign", home.evaluate(PULL, 250))
    ok("and checks for new chapters", home.evaluate("window.asked") == 1)

    # Finding by name
    g = browser.page()
    g.goto(APP + "/history")
    g.keyboard.press("Control+k")
    lines = g.locator("#find-list [role=option]")
    ok("Ctrl+K opens the search with the pages first", until(g, lambda: lines.count() >= 9) and lines.first.inner_text() == "Library")
    g.keyboard.type("priv")
    ok("parts of Settings are found", until(g, lambda: "Private categories" in lines.first.inner_text()), lines.first.inner_text())
    title = mock_title(g)
    g.fill("#find-text", title[:6].lower())
    ok("titles too, and the sources come last", until(g, lambda: any(title in t for t in lines.all_inner_texts())) and "sources" in lines.last.inner_text(), lines.all_inner_texts())
    g.fill("#find-text", "statis")
    g.wait_for_timeout(200)
    with g.expect_navigation():
        g.keyboard.press("Enter")
    ok("Enter goes there", g.url.endswith("/stats"), g.url)
    g.click("[data-find]")
    ok("the menu opens it too", until(g, lambda: g.locator("#find").evaluate("(d) => d.open")))
    g.keyboard.press("Escape")

    # The pattern behind the pages
    behind = "(() => { const s = getComputedStyle(document.body, '::before'); return s.content === 'none' ? '' : s.maskImage; })()"
    g.goto(APP + "/settings#device")
    first = g.evaluate(behind)
    pattern = lambda name: g.locator(f"[data-setting=pattern] [data-card={name}] label").click()
    pattern("cats")
    second = g.evaluate(behind)
    ok("another pattern shows at once", "svg" in first and "svg" in second and first != second)
    g.goto(APP + "/history")
    ok("and stays", g.evaluate(behind) == second)
    g.goto(APP + f"/r/{MIXED * 10000 + 3}")
    reader_ready(g)
    ok("never behind what is read", g.evaluate(behind) == "")
    g.goto(APP + "/settings#device")
    pattern("cushion")
    ok("the cushion has its own light and shadow", g.evaluate("(() => { const s = getComputedStyle(document.body, '::before'); return s.maskImage === 'none' && s.backgroundImage.includes('svg') && +s.opacity > 0; })()"))
    # How strong it is
    opacity = lambda: g.evaluate("+getComputedStyle(document.body, '::before').opacity")
    usual = opacity()
    g.locator("#strength").focus()
    for _ in range(4):
        g.keyboard.press("ArrowRight")
    ok("the slider makes it up to twice as strong, at once", abs(opacity() - 2 * usual) < .01 and g.inner_text("output[for=strength]") == "200%", (usual, opacity()))
    ok("it is kept", cookie(g, "strength") == "200")
    g.goto(APP + "/history")
    ok("and the server sends it", abs(opacity() - 2 * usual) < .01 and 'data-strength="200"' in g.request.get(APP + "/history").text())
    g.goto(APP + "/settings#device")
    pattern("off")
    ok("without a pattern there is no slider", g.locator("#strength").is_hidden())
    ok("or there is none", g.evaluate(behind) == "")

    # The previews as large as the screen
    root = "(() => { const d = document.documentElement.dataset; return [d.theme, d.accent, d.pattern]; })()"
    before = g.evaluate(root)
    named = lambda name: until(g, lambda: g.inner_text("#look-name") == name)
    g.click("[data-look=theme][data-value=rustic]")
    ok("a preview opens large, on that theme", named("Rustic") and g.locator("#look").evaluate("(d) => d.clientWidth === innerWidth && d.clientHeight === innerHeight"))
    ok("with titles of the library", until(g, lambda: g.locator("#look section[data-theme=rustic] [data-sample] img").count() > 5))
    g.click("[data-look-step='1']")
    ok("the next theme is beside it", named("Emerald"))
    g.click("[data-look-accent=teal]")
    g.select_option("#look-pattern", "paper")
    ok("trying changes nothing yet", g.evaluate(root) == before and g.locator("#look").get_attribute("data-pattern") == "paper")
    g.click("#look-use")
    ok("until it is used", until(g, lambda: g.evaluate(root) == ["emerald", "teal", "paper"]) and not g.locator("#look").evaluate("(d) => d.open"), g.evaluate(root))
    g.click("[data-look=pattern][data-value=cats]")
    ok("a pattern opens on the page's own theme", named("Emerald") and g.input_value("#look-pattern") == "cats")
    g.click("#look [data-close]")
    ok("closing keeps what was", g.evaluate(root) == ["emerald", "teal", "paper"])

    # From page to page
    if g.evaluate("'onpagereveal' in window && 'startViewTransition' in document"):
        g.add_init_script("addEventListener('pagereveal', (e) => { window.faded = !!e.viewTransition; e.viewTransition?.ready.then(() => { window.grew = document.getAnimations().some((a) => a.effect.pseudoElement?.includes('(cover)')); }, () => {}); })")
        g.goto(APP + "/")
        g.locator("#cards .card:visible").first.click()
        g.wait_for_url("**/m/*")
        g.wait_for_timeout(600)
        ok("a page fades into the next", g.evaluate("window.faded"))
        ok("and the cover grows into the book", g.evaluate("window.grew"))
        g.goto(APP + "/")
        g.evaluate("location.href = document.querySelector('#resume a').href")
        g.wait_for_url("**/r/*")
        ok("the reader opens at once", not g.evaluate("window.faded"))


def mock_title(g):
    return g.evaluate("fetch('/api/find').then((r) => r.json()).then((all) => all.find((e) => e.id).name)")


run(test)
