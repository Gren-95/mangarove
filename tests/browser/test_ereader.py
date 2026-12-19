"""E-readers: the e-ink setting (black on white, nothing moves, larger buttons, turning pages and
grey pages as wide as the screen, without changing what was chosen), and in Settings the address of
Suwayomi's catalogue (OPDS), what Suwayomi's settings decide, and its KOReader sync."""
from common import *

CHAPTER = MIXED * 10000 + 33  # not read yet, 5 pages
PAIRS = [("fg", "canvas", 7), ("muted", "canvas", 4.5), ("fg", "surface", 7), ("highlight", "surface", 4.5), ("on-brand", "brand", 7)]
CONTRAST = """(pairs) => {
  const style = getComputedStyle(document.documentElement);
  const rgb = (name) => { const probe = document.createElement('i'); probe.style.color = style.getPropertyValue('--color-' + name);
    document.body.append(probe); const v = getComputedStyle(probe).color.match(/\\d+/g).map(Number); probe.remove(); return v; };
  const lum = ([r, g, b]) => [r, g, b].map(c => { c /= 255; return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; })
    .reduce((s, c, i) => s + c * [0.2126, 0.7152, 0.0722][i], 0);
  return pairs.map(([a, b, need]) => { const [x, y] = [lum(rgb(a)), lum(rgb(b))].sort((p, q) => q - p); return [a, b, need, +((x + 0.05) / (y + 0.05)).toFixed(2)]; });
}"""
# What the reader's first page is: its type, size, and whether every pixel is grey.
GREY_PAGE = """async () => {
  const img = document.querySelector('.page');
  await new Promise((done) => { if (img.complete && img.naturalWidth) done(); else img.addEventListener('load', done, { once: true }); });
  const reply = await fetch(img.currentSrc);
  const original = await createImageBitmap(await (await fetch(img.currentSrc.replace(/&.*$/, ''))).blob());
  const canvas = document.createElement('canvas');
  [canvas.width, canvas.height] = [img.naturalWidth, img.naturalHeight];
  const context = canvas.getContext('2d');
  context.drawImage(img, 0, 0);
  const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
  let coloured = 0;
  for (let i = 0; i < data.length; i += 4) if (Math.max(Math.abs(data[i] - data[i + 1]), Math.abs(data[i + 1] - data[i + 2])) > 3) coloured++;
  return { type: reply.headers.get('content-type'), src: img.currentSrc, width: img.naturalWidth, height: img.naturalHeight,
    originalWidth: original.width, originalHeight: original.height, coloured };
}"""
STYLE = "([selector, property]) => getComputedStyle(document.querySelector(selector))[property]"
HEIGHT = "(selector) => document.querySelector(selector).getBoundingClientRect().height"


def settings_cookies(g):
    return g.evaluate("document.cookie.split('; ').filter(c => /^mangarove_(theme|mode|quality)=/.test(c))")


def test(browser):
    # ---- e-ink, on a phone-sized screen
    g = browser.page(390, 844)
    g.goto(APP + "/settings")
    unfold(g)
    root = lambda key: g.evaluate(f"document.documentElement.dataset.{key}")
    ok("e-ink is off by default, and nothing changes", (root("eink"), root("theme"), root("mode"), root("quality")) == ("off", "system", "strip", "original"))
    before = g.evaluate(HEIGHT, "#settings-form .choices span")
    plain_width = g.evaluate("document.documentElement.scrollWidth")
    with g.expect_navigation():
        g.locator("#settings-form label:has(input[name=eink][value=on])").click()
    ok("turning it on makes the page again with black on white, turning pages and grey pages",
       (root("eink"), root("theme"), root("mode"), root("quality")) == ("on", "paper", "single", "grey"),
       (root("eink"), root("theme"), root("mode"), root("quality")))
    ok("and the choices show it", g.locator("#settings-form input[name=theme][value=paper]").is_checked()
       and g.locator("#settings-form input[name=quality][value=grey]").is_checked())
    ok("without saving those settings: they were not chosen", settings_cookies(g) == [], settings_cookies(g))
    colours = g.evaluate("[getComputedStyle(document.body).backgroundColor, getComputedStyle(document.body).color]")
    ok("black on white", colours == ["rgb(255, 255, 255)", "rgb(0, 0, 0)"], colours)
    low = [p for p in g.evaluate(CONTRAST, PAIRS) if p[3] < p[2]]
    ok("every text of Paper is very readable", not low, low)
    ok("the browser's bar is white too", g.locator("meta[name=theme-color]").first.get_attribute("content") == "#ffffff")
    ok("nothing moves: no transitions", g.evaluate(STYLE, [".tree-toggle svg", "transitionDuration"]) == "0s")
    g.evaluate("document.querySelector('#settings-form').insertAdjacentHTML('beforeend', '<button id=busy aria-busy=true>x</button>')")
    ok("and no animations", g.evaluate(STYLE, ["#busy", "animationName"]) == "none")
    after = g.evaluate(HEIGHT, "#settings-form .choices span")
    button = g.evaluate(HEIGHT, "#kosync-form button")
    ok("everything to tap is larger", after >= 56 and before < 50 and button >= 56, [before, after, button])
    width = g.evaluate("document.documentElement.scrollWidth")
    wide = g.evaluate("[...document.querySelectorAll('main *')].filter(e => e.getBoundingClientRect().right > innerWidth + 1).slice(-4).map(e => e.tagName + '.' + e.className + ' ' + e.textContent.slice(0, 30))")
    ok("the larger buttons make the page no wider", width <= max(390, plain_width), [plain_width, width, wide])
    g.locator("#settings-form label:has(input[name=theme][value=dark])").click()
    g.reload()
    ok("a theme chosen on purpose wins over e-ink", root("theme") == "dark" and root("mode") == "single")
    g.locator("#settings-form label:has(input[name=theme][value=paper])").click()

    g.goto(APP + f"/r/{CHAPTER}")
    reader_ready(g)
    ok("the reader turns pages", root("mode") == "single")
    g.evaluate("document.documentElement.classList.remove('immersed')")
    bar = g.evaluate(HEIGHT, "#top [data-back]")
    ok("its buttons are larger too", bar >= 56, bar)
    page = g.evaluate(GREY_PAGE)
    ok("pages come grey, as JPEG", page["type"] == "image/jpeg" and page["coloured"] == 0 and "q=grey" in page["src"], page)
    ok("as wide as the screen, in steps of 100 pixels, keeping their shape",
       page["width"] == 400 and page["originalWidth"] == 720 and abs(page["height"] / page["width"] - page["originalHeight"] / page["originalWidth"]) < 0.01, page)

    # ---- Settings: the catalogue, what Suwayomi does, and KOReader sync
    s = browser.page(1280, 900)
    s.goto(APP + "/settings#ereaders")
    address = s.input_value("#opds-address")
    ok("the catalogue's address is on this site, with Suwayomi's path", address == "https://new.example/api/opds/v1.2", address)
    ok("with a copy button", s.locator("#ereaders [data-copy='https://new.example/api/opds/v1.2']").count() == 1)
    facts = s.evaluate("Object.fromEntries([...document.querySelectorAll('#opds-facts dd')].map(d => [d.dataset.fact, d.textContent]))")
    ok("Suwayomi's settings are shown", facts == {"login": "None", "progress": "Yes", "cbz": "No", "downloaded": "No", "read": "No"}, facts)
    ok("and that it has no login is a warning", s.locator("#ereaders [role=alert]").first.text_content().startswith("Anyone who reaches"))
    s.fill("#settings-search", "opds")
    ok("search finds it", s.is_visible("#opds-address") and not s.is_visible("#settings-form"))
    s.fill("#settings-search", "")

    s.fill("#kosync-form [name=user]", "reader")
    s.fill("#kosync-form [name=password]", "wrong")
    s.click("#kosync-form button")
    s.wait_for_selector("#kosync-error:not([hidden])")
    ok("a refused sign in says why", "Authentication failed" in s.text_content("#kosync-error"), s.text_content("#kosync-error"))
    s.fill("#kosync-form [name=password]", "secret")
    with s.expect_navigation():
        s.click("#kosync-form button")
    ok("signed in, it says as whom and where", "signed in as reader at https://sync.koreader.rocks/" in s.text_content("#kosync"))
    connect = changes("connectKoSyncAccount")[-1]["variables"]
    ok("the password went to Suwayomi", connect == {"s": "https://sync.koreader.rocks/", "u": "reader", "p": "secret"}, connect)
    ok("Suwayomi's rules are shown", s.locator("#kosync input[name=ko-forward][value=PROMPT]").is_checked()
       and s.locator("#kosync input[name=ko-backward][value=DISABLED]").is_checked() and s.locator("#kosync input[name=ko-checksum][value=BINARY]").is_checked())
    s.locator("#kosync label:has(input[name=ko-forward][value=KEEP_REMOTE])").click()
    s.wait_for_timeout(400)
    rules = changes("setSettings")[-1]["variables"]["s"]
    ok("and can be changed", rules == {"koreaderSyncStrategyForward": "KEEP_REMOTE", "koreaderSyncStrategyBackward": "DISABLED", "koreaderSyncChecksumMethod": "BINARY"}, rules)
    ok("which does not touch the settings of this device", "mangarove_ko" not in s.evaluate("document.cookie"))

    # ---- the reader: KOReader's page, taken or asked about
    # Far apart: opening a chapter also prepares the next one, which asks KOReader too.
    mock("/__control", {"kosync_remote": {str(CHAPTER + 1): {"page": 3, "device": "Kobo Libra"}, str(CHAPTER + 5): {"page": 2, "device": "Kobo Libra"}}})
    s.goto(APP + f"/r/{CHAPTER + 1}")
    reader_ready(s)
    s.wait_for_timeout(500)
    ok("KOReader's newer page is taken, as Suwayomi's rule says", s.text_content("#count").startswith("4 /"), s.text_content("#count"))
    ok("and the reader says so", s.is_visible(".ko-note[data-ko-taken]") and "page 4" in s.text_content(".ko-note"))
    s.goto(APP + "/settings#ereaders")
    s.locator("#kosync label:has(input[name=ko-forward][value=PROMPT])").click()
    s.wait_for_timeout(400)
    s.goto(APP + f"/r/{CHAPTER + 5}")
    reader_ready(s)
    ok("asked, it offers KOReader's page", s.is_visible(".ko-note[data-ko-page]") and "Kobo Libra is at page 3" in s.text_content(".ko-note"))
    ok("and stays on its own until then", s.text_content("#count").startswith("1 /"), s.text_content("#count"))
    s.click(".ko-note [data-ko=go]")
    s.wait_for_timeout(600)
    ok("Go there goes to it", s.text_content("#count").startswith("3 /") and not s.is_visible(".ko-note"), s.text_content("#count"))
    s.wait_for_timeout(1200)
    saved = [c["variables"] for c in changes("updateChapter") if c["variables"]["id"] == CHAPTER + 5]
    ok("and keeps it as progress, which Suwayomi sends on to KOReader", saved and saved[-1]["p"]["lastPageRead"] == 2, saved[-1:])

    s.goto(APP + "/settings#ereaders")
    with s.expect_navigation():
        s.click("#kosync-logout")
    ok("signing out shows the sign in again", s.is_visible("#kosync-form") and s.input_value("#kosync-form [name=user]") == "reader")
    mock("/__control", {"kosync_remote": {str(CHAPTER + 9): {"page": 3, "device": "Kobo Libra"}}})
    s.goto(APP + f"/r/{CHAPTER + 9}")
    reader_ready(s)
    ok("signed out, KOReader is not asked", all(c["variables"]["id"] != CHAPTER + 9 for c in changes("pullKoSyncProgress")) and s.text_content("#count").startswith("1 /"))


run(test)
