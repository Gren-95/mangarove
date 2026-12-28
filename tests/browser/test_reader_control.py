"""The reader's controls: keys, going to a page, zoom, light, full screen, keeping the screen on,
width per title, empty borders, and saving or sharing a page."""
from common import *

CHAPTER = MIXED * 10000 + 3
OTHER = SPARE * 10000 + 1
FRAMED = BORDERED * 10000 + 1
# The page under a point, and where on it the point is, as shares of its size.
AT = """([x, y]) => {
  const page = [...document.querySelectorAll('.page')].find(p => { const r = p.getBoundingClientRect(); return r.top <= y && r.bottom > y; });
  const r = page.getBoundingClientRect();
  return [[...document.querySelectorAll('.page')].indexOf(page), (x - r.left) / r.width, (y - r.top) / r.height];
}"""
FAKE_DEVICE = """
  Object.defineProperty(navigator, 'wakeLock', { value: { request: async () => {
    window.locks = (window.locks || 0) + 1;
    const lock = new EventTarget();
    lock.release = async () => { window.released = (window.released || 0) + 1; lock.dispatchEvent(new Event('release')); };
    return lock;
  } } });
  navigator.canShare = (data) => !!data.files;
  navigator.share = async (data) => { window.shared = data.files.map(f => [f.name, f.type, f.size]); };
"""


def near(a, b, tolerance=0.02):
    return a[0] == b[0] and abs(a[1] - b[1]) < tolerance and abs(a[2] - b[2]) < tolerance


def strip_width(g):
    return g.evaluate("document.getElementById('strip').getBoundingClientRect().width")


def bars(g):
    """The bars back, as a tap on the page brings them after scrolling down hid them."""
    g.wait_for_timeout(150)  # a scroll still on its way would hide them again
    g.evaluate("document.documentElement.classList.remove('immersed')")


def choose(g, name, value):
    bars(g)
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
    g.check(f"#settings-form input[name='{name}'][value='{value}']", force=True)
    g.click("#settings [data-close]")


def test(browser):
    g = browser.page(1280, 900)
    g.add_init_script(FAKE_DEVICE)
    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)
    g.wait_for_function("[...document.querySelectorAll('.page')].every(p => p.complete && p.naturalWidth)", timeout=15000)

    # The list of keys
    g.keyboard.press("?")
    ok("? opens the list of keys", opened(g) == "keys" and "Go to a page" in g.inner_text("#keys"))
    shot(g, "reader-keys")
    g.keyboard.press("Escape")
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
    g.click("#settings [data-open='keys']")
    ok("the reader settings lead to the list too", opened(g) == "keys")
    g.keyboard.press("Escape")

    # Going to a page
    g.mouse.move(640, 450)
    g.keyboard.press("g")
    ok("g asks which page, starting from this one", opened(g) == "page" and g.input_value("#jump-to") == "1"
       and "1 to 5" in g.inner_text("#jump-label"))
    shot(g, "reader-page")
    g.fill("#jump-to", "4")
    g.keyboard.press("Enter")
    g.wait_for_function("document.getElementById('count').textContent.startsWith('4 ')")
    top = g.evaluate("document.querySelectorAll('.page')[3].getBoundingClientRect().top")
    ok("it goes to the top of that page", opened(g) == "" and abs(top) < 2, top)
    g.keyboard.press("g")
    g.fill("#jump-to", "99")
    g.keyboard.press("Enter")
    g.wait_for_function("document.getElementById('count').textContent.startsWith('5 ')")
    ok("a page past the end goes to the last", True)
    g.evaluate("scrollTo(0, document.querySelectorAll('.page')[1].offsetTop + 300)")
    g.wait_for_timeout(200)

    # The chapters drawer, from the page count
    phone = browser.page(390, 844)
    phone.goto(APP + f"/r/{CHAPTER}")
    reader_ready(phone)
    phone.click("#count")
    ok("the page count opens the chapters drawer", opened(phone) == "chapters-drawer" and "page 1 of 5" in phone.inner_text("#drawer-where"))
    hrefs = phone.evaluate("[...document.querySelectorAll('#drawer-toc a')].map(a => +a.getAttribute('href').split('/').pop())")
    ok("newest at the top", hrefs == sorted(hrefs, reverse=True) and len(hrefs) > 10, hrefs[:3])
    current = phone.locator("#drawer-toc a[aria-current]")
    within = "(() => { const list = document.getElementById('drawer-toc').getBoundingClientRect(); const a = document.querySelector('#drawer-toc a[aria-current]').getBoundingClientRect(); return a.top >= list.top && a.bottom <= list.bottom })()"
    phone.wait_for_function(within, timeout=3000)
    box = phone.evaluate(within)
    colours = phone.evaluate("['#drawer-toc a:not([data-read])', '#drawer-toc a[data-read]'].map(s => getComputedStyle(document.querySelector(s)).color)")
    ok("unread chapters in the full text colour, read ones muted", colours[0] == phone.evaluate("getComputedStyle(document.body).color") and colours[0] != colours[1], colours)
    ok("opened at the chapter being read, marked", own(current.get_attribute("href")) == f"/r/{CHAPTER}" and box)
    phone.click("#chapters-drawer [data-open=page]")
    ok("and a page can be gone to from there", opened(phone) == "page" and phone.input_value("#jump-to") == "1")
    phone.keyboard.press("Escape")
    phone.click("#count")
    other = MIXED * 10000 + 10
    phone.click(f"#drawer-toc a[href$='/r/{other}']")
    phone.wait_for_url(f"**/r/{other}")
    reader_ready(phone)
    ok("tapping a chapter opens it in place", phone.evaluate("history.length") <= 2)
    phone.keyboard.press("c")
    ok("c opens the drawer too", opened(phone) == "chapters-drawer")

    # Zoom, keeping the place
    base = strip_width(g)
    centre = g.evaluate(AT, [640, 450])
    g.keyboard.press("+")
    ok("+ zooms in", abs(strip_width(g) - base * 1.5) < 2, strip_width(g))
    ok("the middle of the screen stays on the same spot", near(g.evaluate(AT, [640, 450]), centre), (centre, g.evaluate(AT, [640, 450])))
    g.keyboard.press("+")
    g.keyboard.press("-")
    ok("- zooms out a step", abs(strip_width(g) - base * 1.5) < 2)
    g.keyboard.press("0")
    ok("0 goes back", abs(strip_width(g) - base) < 2)
    point = g.evaluate(AT, [640, 300])
    immersed = g.evaluate("document.documentElement.classList.contains('immersed')")
    g.mouse.dblclick(640, 300)
    wide = g.evaluate("[scrollX, document.documentElement.scrollWidth > innerWidth]")
    ok("a double click zooms in on the point clicked", abs(strip_width(g) - base * 2) < 2 and wide[0] > 0 and wide[1], wide)
    ok("the point clicked stays under the pointer", near(g.evaluate(AT, [640, 300]), point), (point, g.evaluate(AT, [640, 300])))
    ok("the bars stay as they were", g.evaluate("document.documentElement.classList.contains('immersed')") == immersed)
    g.mouse.dblclick(640, 300)
    ok("another double click zooms back", abs(strip_width(g) - base) < 2 and g.evaluate("scrollX") == 0)
    g.keyboard.down("Control")
    g.mouse.wheel(0, -120)
    g.keyboard.up("Control")
    ok("Ctrl and the wheel zoom the pages, not the browser", abs(strip_width(g) - base * 1.5) < 2, strip_width(g))
    g.keyboard.press("0")

    # Brightness and warmth
    choose(g, "brightness", "60")
    shade = g.evaluate("getComputedStyle(document.getElementById('shade')).backgroundColor")
    ok("the pages dim as chosen, and it is kept", g.locator("#shade").is_visible() and shade == "rgb(153, 153, 153)"
       and cookie(g, "brightness") == "60", shade)
    choose(g, "warm", "high")
    shot(g, "reader-shade")
    shade = g.evaluate("getComputedStyle(document.getElementById('shade')).backgroundColor")
    ok("the warm filter adds to it", shade.startswith("rgb(153, 122") and cookie(g, "warm") == "high", shade)
    choose(g, "brightness", "100")
    choose(g, "warm", "off")
    ok("both off: nothing over the pages", not g.locator("#shade").is_visible())

    # Keeping the screen on while reading
    g.mouse.wheel(0, 200)
    g.wait_for_function("window.locks >= 1")
    ok("the screen stays on while reading", True)
    choose(g, "awake", "off")
    g.wait_for_function("window.released >= 1")
    ok("unless that is turned off", cookie(g, "awake") == "off")

    # Full screen, where the browser offers it
    if g.evaluate("document.fullscreenEnabled"):
        g.keyboard.press("f")
        until(g, lambda: g.get_attribute("#full", "aria-pressed") == "true", 3)
        ok("f opens full screen", g.get_attribute("#full", "aria-pressed") == g.evaluate("String(!!document.fullscreenElement)"))
        g.evaluate("document.fullscreenElement && document.exitFullscreen()")
    else:
        ok("no full screen button where the browser cannot", g.locator("#full").is_hidden())

    # Saving and sharing one page
    g.evaluate("scrollTo(0, document.querySelectorAll('.page')[2].offsetTop + 100)")
    g.wait_for_function("document.getElementById('count').textContent.startsWith('3 ')")
    g.keyboard.press("g")
    with g.expect_download() as download:
        g.click("#page-save")
    name = download.value.suggested_filename
    ok("a page is saved with the title, chapter and page in its name", name.endswith("Chapter 3 - 3.png") and name.startswith(g.inner_text("#top h1")), name)
    g.click("#page-share")
    g.wait_for_function("window.shared")
    shared = g.evaluate("window.shared")
    ok("and handed to the device to share, as a picture", shared[0][0] == name and shared[0][1] == "image/png" and shared[0][2] > 1000, shared)
    g.keyboard.press("Escape")

    # Width and gap of one title
    general = cookie(g, "width")
    bars(g)
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
    g.check("#own-layout", force=True)
    g.check("#settings-form input[name='width'][value='wide']", force=True)
    g.check("#settings-form input[name='gap'][value='large']", force=True)
    shot(g, "reader-own-layout")
    g.click("#settings [data-close]")
    ok("a title can have its own width and gap", cookie(g, "layout") == f"{MIXED}-wide-large-strip-rtl" and cookie(g, "width") == general
       and g.evaluate("document.documentElement.dataset.width") == "wide", cookie(g, "layout"))
    g.goto(APP + f"/r/{OTHER}")
    reader_ready(g)
    ok("other titles keep the general choice", g.evaluate("document.documentElement.dataset.width") == "normal" and not g.is_checked("#own-layout"))
    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)
    ok("the title opens with its own", g.evaluate("[document.documentElement.dataset.width, document.documentElement.dataset.gap]") == ["wide", "large"]
       and g.is_checked("#own-layout"))
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
    g.uncheck("#own-layout", force=True)
    g.click("#settings [data-close]")
    ok("and goes back to the general choice", cookie(g, "layout") == "" and g.evaluate("document.documentElement.dataset.width") == "normal"
       and g.is_checked("#settings-form input[name='width'][value='normal']"))

    # Empty borders, cut off on the server
    g.goto(APP + f"/r/{FRAMED}")
    reader_ready(g)
    g.wait_for_function("document.querySelector('.page').complete && document.querySelector('.page').naturalWidth")
    ok("pages come whole unless chosen", g.evaluate("document.querySelector('.page').naturalWidth") == 720)
    bars(g)
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
    with g.expect_navigation():
        g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
        g.check("#settings-form input[name='trim'][value='on']", force=True)
    reader_ready(g)
    g.wait_for_function("document.querySelector('.page').complete && document.querySelector('.page').naturalWidth")
    size = g.evaluate("[document.querySelector('.page').naturalWidth, document.querySelector('.page').naturalHeight, document.querySelector('.page').src]")
    ok("with the choice, the white frame is cut off", size[:2] == [572, 952] and "t=1" in size[2], size)


run(test)
