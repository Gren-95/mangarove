"""The accent colour: each ready colour reads well in every theme, the choice applies at once and
comes from the server after, and a colour of the reader's
own is made readable, with a note when it had to change."""
from common import *

READY = ["yellow", "orange", "red", "pink", "purple", "blue", "teal", "green"]
PAIRS = [("highlight", "canvas", 4.5), ("highlight", "surface", 4.5), ("on-brand", "brand", 4.5), ("series", "surface", 3), ("series", "canvas", 3)]
CONTRAST = """(pairs) => {
  const style = getComputedStyle(document.documentElement);
  const rgb = (name) => { const probe = document.createElement('i'); probe.style.color = style.getPropertyValue('--color-' + name);
    document.body.append(probe); const v = getComputedStyle(probe).color.match(/\\d+/g).map(Number); probe.remove(); return v; };
  const lum = ([r, g, b]) => [r, g, b].map(c => { c /= 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; })
    .reduce((s, c, i) => s + c * [0.2126, 0.7152, 0.0722][i], 0);
  return pairs.map(([a, b, need]) => { const [x, y] = [lum(rgb(a)), lum(rgb(b))].sort((p, q) => q - p); return [a, b, need, +((x + 0.05) / (y + 0.05)).toFixed(2)]; });
}"""
BRAND = "getComputedStyle(document.documentElement).getPropertyValue('--color-brand').trim()"


def pick(g, name, value):
    if name == "theme":
        pick_theme(g, value)
    else:
        theme = g.evaluate("document.documentElement.dataset.theme")
        g.click("button[data-theme-accent=own]" if value == "own" else f"[data-card={theme}] [data-theme-accent={value}]")
    g.wait_for_timeout(300)  # the accent's stylesheet loads


def test(browser):
    g = browser.page()
    g.goto(APP + "/settings")
    unfold(g)
    ok("yellow is the default, with no stylesheet of its own",
       g.evaluate("document.documentElement.dataset.accent") == "yellow" and g.locator("#accent-css").count() == 0)
    ok("every colour is on offer under each theme, and the one chosen is marked", g.locator("[data-card=dark] [data-theme-accent]").count() == len(READY) and g.locator("[data-card=system] [data-theme-accent=yellow]").get_attribute("aria-pressed") == "true")

    for theme in ("dark", "light", "black", "rustic", "emerald"):
        pick(g, "theme", theme)
        for accent in READY:
            pick(g, "accent", accent)
            low = [p for p in g.evaluate(CONTRAST, PAIRS) if p[3] < p[2]]
            ok(f"{accent} in {theme}: text on it and next to it reads well", not low, low)

    pick(g, "theme", "dark")
    pick(g, "accent", "blue")
    ok("the mark follows the choice", g.locator("[data-card=dark] [data-theme-accent=blue]").get_attribute("aria-pressed") == "true")
    ok("the choice applies at once", g.evaluate(BRAND) == "#7db4f7", g.evaluate(BRAND))
    page = g.request.get(APP + "/").text()
    ok("the server sends it after, so nothing flashes", 'data-accent="blue"' in page and "accent-blue.css?v=" in page)
    g.goto(APP + f"/m/{MIXED}")
    ok("other pages have it", g.evaluate(BRAND) == "#7db4f7")
    g.goto(APP + "/settings")
    unfold(g)

    g.click("[data-card=rustic] [data-theme-accent=teal]")
    g.wait_for_timeout(300)
    ok("a colour under a preview takes the theme and the accent", g.evaluate("[document.documentElement.dataset.theme, document.documentElement.dataset.accent]") == ["rustic", "teal"]
       and cookie(g, "theme") == "rustic" and cookie(g, "accent") == "teal" and g.input_value("input[name=accent]") == "teal")
    ok("and only that one is marked", g.evaluate("[...document.querySelectorAll('[data-theme-accent][aria-pressed=true]')].map(d => d.closest('[data-card]').dataset.card + d.dataset.themeAccent)") == ["rusticteal"])
    ok("each preview has its theme's colours", g.evaluate("new Set([...document.querySelectorAll('.theme-card')].map(c => getComputedStyle(c).backgroundColor)).size") == 5)
    g.reload()
    unfold(g)
    ok("it stays", g.locator("[data-card=rustic] input").is_checked())
    pick(g, "theme", "dark")
    pick(g, "accent", "blue")

    ok("your own colour's field shows only when it is chosen", not g.locator("#accent-own").is_visible())
    pick(g, "accent", "own")
    ok("choosing your own uses the colour shown at once", g.locator("#accent-own").is_visible() and cookie(g, "accentown") == "7db4f7"
       and g.evaluate(BRAND) == "#7db4f7")
    g.evaluate("c => { const f = document.getElementById('accent-own'); f.value = c; f.dispatchEvent(new Event('change', { bubbles: true })); }", "#808080")
    g.wait_for_timeout(400)
    low = [p for p in g.evaluate(CONTRAST, PAIRS) if p[3] < p[2]]
    ok("a middle grey of your own is made readable", cookie(g, "accentown") == "808080" and not low, low)
    ok("and the page says it had to change it", g.locator("#accent-adjusted").is_visible())
    ok("the field is not saved as a setting of its own", cookie(g, "") == "" and "mangarove_=" not in g.evaluate("document.cookie"))
    g.evaluate("c => { const f = document.getElementById('accent-own'); f.value = c; f.dispatchEvent(new Event('change', { bubbles: true })); }", "#ff7ab6")
    g.wait_for_timeout(400)
    ok("a bright colour of your own is used as it is", g.evaluate(BRAND) == "#ff7ab6" and not g.locator("#accent-adjusted").is_visible(),
       g.evaluate(BRAND))
    g.reload()
    unfold(g)
    ok("it stays after a reload", g.evaluate(BRAND) == "#ff7ab6" and g.locator("#accent-own").input_value() == "#ff7ab6")
    ok("a made-up colour is refused", g.request.get(APP + "/static/accent-nothing.css").status == 404
       and g.request.get(APP + "/static/accent-yellow.css").status == 404)

    pick(g, "accent", "blue")
    for theme in ("dark", "light"):
        pick(g, "theme", theme)
        g.goto(APP + f"/m/{MIXED}")
        shot(g, f"accent-blue-{theme}")
        g.goto(APP + "/settings")
        unfold(g)
        g.locator("fieldset[data-setting=theme]").scroll_into_view_if_needed()
        shot(g, f"accent-settings-{theme}")
    pick(g, "theme", "dark")
    pick(g, "accent", "yellow")
    ok("back to yellow drops the stylesheet", g.locator("#accent-css").count() == 0 and g.evaluate(BRAND) == "#f2cf5b")


if __name__ == "__main__":
    run(test)
