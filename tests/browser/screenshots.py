"""Screenshots for the documentation, made from the stand-in's made-up titles, covers and pages.

    bash tests/run.sh screenshots

Saves WebP files in docs/screenshots/, at fixed window sizes, each in the light theme and as
`<name>-dark.webp` in the dark one (the README shows the library in both; the website, in its own
repository, shows them all). Chromium only: it writes WebP itself, so nothing else is needed. Run it
again after a change to the design; it replaces every file."""
import base64, glob, os
from common import *

OUT = os.environ.get("SCREENSHOTS", "/screenshots")
DESKTOP = {"width": 1280, "height": 800}
PHONE = {"width": 390, "height": 844}
QUALITY = 80

# Name, address, and what to wait for besides the page loading.
PAGES = [
    ("library", "/", None),
    ("title", f"/m/{MIXED}", None),
    ("reader", f"/r/{MIXED * 10000 + 31}", "reader"),
    ("browse", "/browse/1001", None),
    ("search", "/browse?q=Garden", None),
    ("updates", "/updates", None),
    ("history", "/history", None),
    ("settings", "/settings", None),
    ("themes", "/settings#device", None),
    ("downloads", "/downloads", None),
    ("automation", "/automation", None),
    ("calendar", "/calendar", None),
    ("statistics", "/stats", None),
    ("duplicates", "/duplicates", None),
    ("sources", "/sources?open=org.example.harbor", None),
    ("maintenance", "/maintenance", None),
]
# The library in other looks, once each: theme, accent and pattern.
LOOKS = [("rustic", "orange", "paper"), ("emerald", "yellow", "cushion")]
ON_PHONE = ["library", "title", "reader", "updates"]


def window(browser, size, theme="light", phone=False, settings=None):
    context = browser.browser.new_context(viewport=size, device_scale_factor=2 if phone else 1, is_mobile=phone, has_touch=phone,
                                          service_workers="block", reduced_motion="reduce", color_scheme=theme)
    settings = {"theme": theme, "open_ok": "1"} | (settings or {})
    context.add_cookies([{"name": f"mangarove_{key}", "value": value, "url": APP} for key, value in settings.items()])
    page = context.new_page()
    page.add_init_script("try { localStorage.setItem('reader-hints', 'seen') } catch {}")
    page.on("pageerror", lambda e: browser.errors.append(str(e)[:200]))
    return page


def take(page, name, address, wait):
    page.goto(APP + address)
    if wait == "reader":
        reader_ready(page)
    page.wait_for_load_state("networkidle")
    page.evaluate("document.fonts.ready.then(() => {})")
    # The window as it is: no caret, nothing half animated, no passing message.
    page.evaluate("document.activeElement?.blur(); document.getElementById('toast')?.setAttribute('hidden', '')")
    if name.startswith("themes"):
        page.evaluate("document.querySelector('[data-setting=theme]').scrollIntoView({ block: 'start' }); scrollBy(0, -24)")
    page.wait_for_timeout(300)
    size = page.viewport_size
    # Chromium writes the WebP itself. Phones come at twice the size, as their screens show them.
    x, y = page.evaluate("[scrollX, scrollY]")  # the clip counts from the top of the document
    clip = {"x": x, "y": y, "width": size["width"], "height": size["height"], "scale": 2 if size["width"] < 600 else 1}
    data = page.context.new_cdp_session(page).send("Page.captureScreenshot", {"format": "webp", "quality": QUALITY, "clip": clip})["data"]
    path = os.path.join(OUT, f"{name}.webp")
    with open(path, "wb") as file:
        file.write(base64.b64decode(data))
    ok(f"{name}.webp", os.path.getsize(path) > 2000, f"{os.path.getsize(path) // 1024} KB")


def test(browser):
    os.makedirs(OUT, exist_ok=True)
    for old in glob.glob(os.path.join(OUT, "*.webp")):
        os.remove(old)
    for theme, ending in (("light", ""), ("dark", "-dark")):
        desktop = window(browser, DESKTOP, theme=theme)
        for name, address, wait in PAGES:
            take(desktop, name + ending, address, wait)
        take(window(browser, DESKTOP, theme=theme, settings={"mode": "double"}), "reader-paged" + ending, f"/r/{MIXED * 10000 + 31}", "reader")
        phone = window(browser, PHONE, theme=theme, phone=True)
        for name, address, wait in PAGES:
            if name in ON_PHONE:
                take(phone, f"phone-{name}{ending}", address, wait)
    for theme, accent, pattern in LOOKS:
        look = {"theme": theme, "accent": accent, "pattern": pattern}
        take(window(browser, DESKTOP, settings=look), f"look-{theme}", "/", None)


if BROWSER == "chromium":
    run(test)
else:
    ok("screenshots are made in Chromium only", True)
    finish()
