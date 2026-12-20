"""The Mangarove icon: the tab, the installed app and the sidebar use it, each size really is that size,
and Android gets its own maskable picture rather than the rounded one."""
from common import *


def test(browser):
    g = browser.page()
    g.set_viewport_size({"width": 1200, "height": 800})
    g.goto(APP + "/")
    tab = g.evaluate("document.querySelector('link[rel=icon]').href")
    svg = g.request.get(tab)
    ok("the tab shows the Mangarove icon", svg.ok and "image/svg+xml" in svg.headers["content-type"] and 'id="tile"' in svg.text(), tab)
    manifest = g.request.get(g.evaluate("document.querySelector('link[rel=manifest]').href")).json()
    base = g.evaluate("document.querySelector('link[rel=manifest]').href")
    sizes = {}
    for icon in manifest["icons"]:
        url = g.evaluate("([src, base]) => new URL(src, base).href", [icon["src"], base])
        size = g.evaluate("url => new Promise(done => { const i = new Image(); i.onload = () => done(i.naturalWidth + 'x' + i.naturalHeight); i.onerror = () => done(null); i.src = url })", url)
        sizes[icon["purpose"] + " " + icon["src"]] = size
        ok(f"the {icon['purpose']} icon {icon['src']} is {icon['sizes']}", size == icon["sizes"], size)
    maskable = [i["src"] for i in manifest["icons"] if i["purpose"] == "maskable"]
    plain = [i["src"] for i in manifest["icons"] if i["purpose"] == "any"]
    ok("Android gets a picture of its own to cut into shape", maskable and not set(maskable) & set(plain), manifest["icons"])
    ok("each icon's address changes with the release, since browsers keep icons forever",
       all("?v=" in i["src"] for i in manifest["icons"]) and "?v=" in tab, (tab, manifest["icons"]))
    touch = g.evaluate("document.querySelector('link[rel=apple-touch-icon]').href")
    ok("iOS gets a 180 px icon", g.evaluate("url => new Promise(done => { const i = new Image(); i.onload = () => done(i.naturalWidth); i.onerror = () => done(0); i.src = url })", touch) == 180, touch)
    logo = g.locator("aside a img").first
    ok("the sidebar title shows the Mangarove icon in colour, not a borrowed book",
       logo.is_visible() and "icon.svg" in logo.get_attribute("src") and g.evaluate("i => i.naturalWidth > 0", logo.element_handle()) and "bi-book-half" not in g.content())


run(test)
