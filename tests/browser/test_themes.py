"""Themes: each is readable, the choice applies at once, and the reader has its own background."""
from common import *

PAIRS = [  # text, background, the least contrast it needs
    ("fg", "canvas", 4.5), ("muted", "canvas", 4.5), ("fg", "surface", 4.5), ("muted", "surface", 4.5),
    ("highlight", "canvas", 4.5), ("highlight", "surface", 3), ("on-brand", "brand", 4.5),
]
CONTRAST = """(pairs) => {
  const style = getComputedStyle(document.documentElement);
  const rgb = (name) => { const probe = document.createElement('i'); probe.style.color = style.getPropertyValue('--color-' + name);
    document.body.append(probe); const v = getComputedStyle(probe).color.match(/\\d+/g).map(Number); probe.remove(); return v; };
  const lum = ([r, g, b]) => [r, g, b].map(c => { c /= 255; return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; })
    .reduce((s, c, i) => s + c * [0.2126, 0.7152, 0.0722][i], 0);
  return pairs.map(([a, b, need]) => { const [x, y] = [lum(rgb(a)), lum(rgb(b))].sort((p, q) => q - p); return [a, b, need, +((x + 0.05) / (y + 0.05)).toFixed(2)]; });
}"""


def test(browser):
    g = browser.page()
    g.goto(APP + "/settings")
    unfold(g)
    ok("System is the default", g.evaluate("document.documentElement.dataset.theme") == "system")
    for theme in ("light", "dark", "black"):
        g.locator(f"label:has(input[name=theme][value={theme}])").click()
        applied = g.evaluate("document.documentElement.dataset.theme")
        low = [p for p in g.evaluate(CONTRAST, PAIRS) if p[3] < p[2]]
        ok(f"{theme}: applies at once, and every text is readable", applied == theme and not low, low)
        g.goto(APP + f"/m/{MIXED}")
        shot(g, f"theme-{theme}")
        g.goto(APP + "/settings")
        unfold(g)
    g.goto(APP + "/settings")
    unfold(g)
    g.locator("label:has(input[name=theme][value=light])").click()
    g.reload()
    ok("the server sends the chosen theme, so nothing flashes", g.evaluate("document.documentElement.dataset.theme") == "light"
       and g.locator("meta[name=theme-color]").first.get_attribute("content") == "#f5f4ef")
    sys = browser.page()
    sys.emulate_media(color_scheme="light")
    sys.goto(APP + "/settings")
    unfold(sys)
    ok("System follows the device", sys.evaluate("getComputedStyle(document.documentElement).getPropertyValue('--color-canvas').trim()") == "#f5f4ef")
    g.goto(APP + f"/r/{LONG_STRIP * 10000 + 1}")
    reader_ready(g)
    g.click("#top [data-open=settings]")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")  # one part shows at a time
    g.locator("#settings label:has(input[name=readerbg][value=black])").click()
    ok("the reader has its own background", g.evaluate("getComputedStyle(document.body).backgroundColor") == "rgb(0, 0, 0)")
    g.goto(APP + f"/m/{MIXED}?order=new&by=source&f=")
    weights = g.evaluate("[...['.chapter[data-read] .name', '.chapter:not([data-read]) .name']].map(s => getComputedStyle(document.querySelector(s)).fontWeight)")
    ok("read and unread chapters differ in more than colour", weights[0] != weights[1], weights)


run(test)
