"""axe-core, a maintained rule engine, on the same pages as test_accessibility.py: WCAG 2.2 A and
AA rules, in every theme at desktop width, and at phone width in the light theme (contrast does
not change with the width, the layout does not change with the theme). The script comes from tests/Dockerfile.

Folded parts are opened and some dialogs shown before a scan, since axe skips what is hidden.
No rule is switched off. To switch one off, add it to OFF with the reason."""
from common import *

# Keep in step with test_accessibility.py (importing it would run it).
PAGES = ["/", f"/m/{MIXED}", f"/r/{LONG_STRIP * 10000 + 1}", "/browse", "/browse/latest", "/updates", "/history", "/bookmarks", "/settings",
         "/downloads", "/calendar", "/stats", "/duplicates", "/sources", "/sources/add", "/maintenance"]
THEMES = ["light", "dark", "black", "rustic", "emerald"]
# Accents other than yellow (src/accent.rs), and the pages that show them most.
ACCENTS = ["orange", "red", "pink", "purple", "blue", "teal", "green"]
# Every accent's contrast is worked out exactly in src/accent.rs and checked by test_accent; these
# two pages show the accent on buttons, the obi, links, tabs and focus.
ACCENT_PAGES = ["/", f"/m/{MIXED}"]

AXE = "/opt/axe/axe.min.js"
TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"]
OFF = {}  # rule id: reason
SIZES = [("desktop", 1280, 900), ("phone", 390, 844)]
RUN = """async ([tags, off]) => {
  const rules = Object.fromEntries(off.map(id => [id, { enabled: false }]));
  const result = await axe.run(document, { runOnly: { type: 'tag', values: tags }, rules, resultTypes: ['violations'] });
  return result.violations.map(v => [v.id, v.impact, v.nodes.length, v.nodes.slice(0, 3).map(n => n.target.join(' ') + ' :: ' + n.failureSummary.split('\\n').slice(1, 2).join(''))]);
}"""


# Folded parts are hidden from axe, so they are opened first; dialogs are scanned open.
BEFORE = {
    "/settings": "document.querySelectorAll('details').forEach(d => d.open = true)",
    **{f"/r/{LONG_STRIP * 10000 + 1}#settings-{tab}": f"document.getElementById('settings').showModal(); document.getElementById('reader-tab-{tab}').click()"
       for tab in ("pages", "light", "scroll", "screen", "more")},
    "/?tag=action#filters": "document.getElementById('filters').showModal()",
    "/browse#filters": "document.getElementById('filters')?.showModal()",
    f"/m/{MIXED}#groups": "document.getElementById('groups-edit').showModal()",
}


def scan(page, path):
    page.goto(APP + path.split("#")[0])
    page.wait_for_load_state("networkidle")
    if path in BEFORE:
        page.evaluate(BEFORE[path])
    page.add_script_tag(path=AXE)
    return page.evaluate(RUN, [TAGS, list(OFF)])


def test(browser):
    for size, width, height in SIZES:
        for theme in THEMES if size == "desktop" else ["light"]:
            g = browser.page(width, height)
            g.context.add_cookies([{"name": "mangarove_theme", "value": theme, "url": APP},
                                   {"name": "mangarove_open_ok", "value": "1", "url": APP}])
            for path in PAGES + list(BEFORE)[1:]:
                found = scan(g, path)
                ok(f"axe finds nothing on {path}, {theme}, {size}", not found, found)
            g.context.close()

    # Every other accent colour, on the pages that use it most, in the light and dark themes.
    for accent in ACCENTS:
        for theme in ("light", "dark"):
            g = browser.page()
            g.context.add_cookies([{"name": "mangarove_theme", "value": theme, "url": APP}, {"name": "mangarove_accent", "value": accent, "url": APP},
                                   {"name": "mangarove_open_ok", "value": "1", "url": APP}])
            for path in ACCENT_PAGES:
                found = scan(g, path)
                ok(f"axe finds nothing on {path}, {accent} accent, {theme}", not found, found)
            g.context.close()

    # Favourites (a row, stars, their page, the title's star) and the setup walkthrough, which are
    # off or gone through on the app under test; switched on for these scans, then back.
    post = "([path, body]) => fetch(path, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
    g = browser.page()
    g.goto(APP + "/settings")
    g.evaluate(post, [at("/api/setup"), {"favourites": True, "anilist": False, "mangaupdates": False}])
    g.evaluate(post, [at("/api/manga"), {"id": MIXED, "action": "favourite"}])
    g.context.close()
    for size, width, height in SIZES:
        for theme in ("light", "dark") if size == "desktop" else ["light"]:
            g = browser.page(width, height)
            g.context.add_cookies([{"name": "mangarove_theme", "value": theme, "url": APP}, {"name": "mangarove_open_ok", "value": "1", "url": APP}])
            for path in ["/?sort=title", "/favourites", f"/m/{MIXED}"]:
                found = scan(g, path)
                ok(f"axe finds nothing on {path} with favourites, {theme}, {size}", not found, found)
            g.evaluate(post, [at("/api/setup/again"), {}])
            found = scan(g, "/")
            ok(f"nor on the setup walkthrough, {theme}, {size}", g.locator("#setup[open]").count() == 1 and not found, found)
            g.evaluate(post, [at("/api/setup"), {"favourites": True, "anilist": False, "mangaupdates": False}])
            g.context.close()
    g = browser.page()
    g.goto(APP + "/settings")
    g.evaluate(post, [at("/api/manga"), {"id": MIXED, "action": "unfavourite"}])
    g.evaluate(post, [at("/api/setup"), {"favourites": False, "anilist": False, "mangaupdates": False}])
    g.context.close()

    # It does catch a change that adds a problem.
    g = browser.page()
    g.goto(APP + "/")
    g.evaluate("document.querySelector('main').insertAdjacentHTML('beforeend', '<img src=/cover/1><button></button>')")
    g.add_script_tag(path=AXE)
    found = [v[0] for v in g.evaluate(RUN, [TAGS, list(OFF)])]
    ok("a picture without words and an empty button are caught", "image-alt" in found and "button-name" in found, found)
    g.context.close()


if __name__ == "__main__":
    run(test)
