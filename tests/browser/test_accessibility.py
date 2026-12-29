"""Accessibility (WCAG 2.2 AA), checked by the browser itself: names, labels, contrast in every
theme, visible focus that is kept and returned, the site's own dialogs instead of the browser's,
reflow on a narrow screen with large text, and reduced motion.

No screen reader runs here. What one would announce comes from the accessibility tree that
Playwright computes (aria snapshots), which is the same for both browsers."""
import re, urllib.request
from common import *

PAGES = ["/", f"/m/{MIXED}", f"/r/{LONG_STRIP * 10000 + 1}", "/browse", "/updates", "/history", "/bookmarks", "/settings",
         "/downloads", "/calendar", "/stats", "/duplicates", "/sources", "/sources/add", "/maintenance", "/categories", "/automation"]
THEMES = ["light", "dark", "black", "rustic", "emerald"]
NAMED = "button|link|textbox|searchbox|combobox|listbox|checkbox|radio|switch|slider|spinbutton|img|tab|menuitem"
UNNAMED = re.compile(rf"^\s*- ({NAMED})(?: \[[^\]]*\])*:?$")

# The browser's own dialogs are a failure wherever they come from.
NO_NATIVE = """for (const name of ['alert', 'confirm', 'prompt']) window[name] = (text) => { (window.native = window.native || []).push(name + ': ' + text); return name === 'confirm' ? false : null; };"""

COLOURS = """
const paint = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
const rgba = (colour) => { paint.clearRect(0, 0, 1, 1); paint.fillStyle = '#000'; paint.fillStyle = colour; paint.fillRect(0, 0, 1, 1);
  const [r, g, b, a] = paint.getImageData(0, 0, 1, 1).data; return [r, g, b, a / 255]; };
const over = ([r, g, b, a], [R, G, B]) => [r * a + R * (1 - a), g * a + G * (1 - a), b * a + B * (1 - a), 1];
const lum = ([r, g, b]) => [r, g, b].map(c => { c /= 255; return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; })
  .reduce((s, c, i) => s + c * [0.2126, 0.7152, 0.0722][i], 0);
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
/** The colour behind an element, from its own background and its ancestors'. Null over a picture. */
const behind = (el) => {
  const layers = [];
  for (let at = el; at; at = at.parentElement) {
    const style = getComputedStyle(at);
    if (style.backgroundImage !== 'none') return null;
    const colour = rgba(style.backgroundColor);
    if (colour[3] > 0) layers.push(colour);
    if (colour[3] >= 1) break;
  }
  return layers.reverse().reduce((under, layer) => over(layer, under), [255, 255, 255, 1]);
};
const fade = (el) => { let o = 1; for (let at = el; at; at = at.parentElement) o *= +getComputedStyle(at).opacity; return o; };
const where = (el) => el.tagName.toLowerCase() + (el.id ? '#' + el.id : '') + (typeof el.className === 'string' && el.className ? '.' + el.className.trim().split(/\\s+/).slice(0, 2).join('.') : '')
  + ' "' + (el.getAttribute('aria-label') || el.textContent || '').trim().replace(/\\s+/g, ' ').slice(0, 30) + '"';
const shown = (el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && getComputedStyle(el).visibility !== 'hidden'; };
"""

AUDIT = "(scope) => {" + COLOURS + """
  const root = document.querySelector(scope), problems = [];
  if (!document.documentElement.lang) problems.push('no lang on html');
  if (!document.title.trim()) problems.push('no title');
  const ids = {};
  for (const el of document.querySelectorAll('[id]')) ids[el.id] = (ids[el.id] || 0) + 1;
  for (const [id, n] of Object.entries(ids)) if (n > 1) problems.push(`id ${id} used ${n} times`);
  for (const el of document.querySelectorAll('[aria-labelledby], [aria-describedby], [aria-controls], label[for]'))
    for (const attr of ['aria-labelledby', 'aria-describedby', 'aria-controls', 'for'])
      for (const id of (el.getAttribute(attr) || '').split(/\\s+/).filter(Boolean))
        if (!document.getElementById(id)) problems.push(`${attr} points to no ${id}: ${where(el)}`);
  for (const img of document.querySelectorAll('img:not([alt])')) problems.push('img without alt: ' + where(img));
  for (const el of document.querySelectorAll('[tabindex]')) if (+el.getAttribute('tabindex') > 0) problems.push('tabindex above 0: ' + where(el));
  for (const el of document.querySelectorAll('[aria-hidden=true] a[href], [aria-hidden=true] button, [aria-hidden=true] input'))
    if (el.tabIndex >= 0) problems.push('focusable but hidden from screen readers: ' + where(el));
  // Text contrast: 4.5:1, or 3:1 for large text. Disabled controls are exempt.
  const seen = new Set();
  for (const el of root.querySelectorAll('*')) {
    if (!shown(el) || el.closest('[aria-hidden=true], :disabled, [aria-disabled=true], a:not([href]), select, svg')) continue;
    const text = [...el.childNodes].some(n => n.nodeType === 3 && n.textContent.trim());
    const field = el.matches('input[placeholder]:placeholder-shown, textarea[placeholder]:placeholder-shown');
    if (!text && !field) continue;
    const style = getComputedStyle(el, field ? '::placeholder' : null);
    const back = behind(el);
    if (!back) continue;
    const [r, g, b, a] = rgba(style.color);
    const fore = over([r, g, b, a * fade(el)], back);
    const size = parseFloat(style.fontSize), bold = +style.fontWeight >= 700;
    const need = size >= 24 || (bold && size >= 18.66) ? 3 : 4.5;
    const got = ratio(fore, back);
    const key = where(el) + style.color;
    if (got < need && !seen.has(key)) { seen.add(key); problems.push(`contrast ${got.toFixed(2)} < ${need}: ${where(el)}`); }
  }
  // Icons alone on a button carry its meaning: 3:1 (WCAG 1.4.11).
  for (const el of root.querySelectorAll('button, a[href]')) {
    if (!shown(el) || el.closest(':disabled') || el.textContent.trim() || !el.querySelector('svg')) continue;
    const back = behind(el);
    if (back && ratio(over(rgba(getComputedStyle(el).color), back), back) < 3) problems.push('icon contrast below 3: ' + where(el));
  }
  return problems;
}"""

FOCUS = "() => {" + COLOURS + """
  let el = document.activeElement;
  if (!el || el === document.body || el === document.documentElement) return null;
  // Tabbed into, Chromium keeps the focus in a time field's own parts, where it draws its own
  // highlight, and the field itself matches neither :focus nor :focus-within.
  if (el.matches('input[type=time]:not(:focus):not(:focus-within)')) return { where: where(el), ring: 'its own parts', width: 2, shadow: false, contrast: 3, hidden: '', shown: true };
  // A radio or box drawn by its label shows the focus there.
  let ring = el;
  const r0 = el.getBoundingClientRect();
  if ((r0.width < 2 || r0.height < 2 || +getComputedStyle(el).opacity === 0) && el.labels?.[0]) ring = el.labels[0].querySelector('span') || el.labels[0];
  const style = getComputedStyle(ring);
  const width = style.outlineStyle === 'none' ? 0 : parseFloat(style.outlineWidth);
  const shadow = style.boxShadow !== 'none';
  const back = behind(ring.parentElement || ring) || [255, 255, 255, 1];
  const contrast = width ? ratio(over(rgba(style.outlineColor), back), back) : 0;
  const r = ring.getBoundingClientRect();
  let hidden = '';
  if (r.bottom <= 0 || r.top >= innerHeight || r.right <= 0 || r.left >= innerWidth) hidden = 'off screen';
  else {
    const x = Math.min(Math.max(r.left + r.width / 2, 0), innerWidth - 1), y = Math.min(Math.max(r.top + r.height / 2, 0), innerHeight - 1);
    const hit = document.elementFromPoint(x, y);
    if (hit && !ring.contains(hit) && !hit.contains(ring) && !el.contains(hit)) {
      for (let at = hit; at; at = at.parentElement) if (['fixed', 'sticky'].includes(getComputedStyle(at).position) && !at.contains(el)) { hidden = 'under ' + where(at); break; }
    }
  }
  return { where: where(el), ring: ring === el ? '' : where(ring), width, shadow, contrast: +contrast.toFixed(2), hidden, shown: shown(ring) };
}"""

REFLOW = "() => {" + COLOURS + """
  const problems = [];
  const wide = document.documentElement.scrollWidth - innerWidth;
  if (wide > 1) problems.push(`the page scrolls sideways by ${wide}px`);
  const scrolls = (el) => { for (let at = el.parentElement; at; at = at.parentElement) { const o = getComputedStyle(at).overflowX; if (o === 'auto' || o === 'scroll') return true; } return false; };
  for (const el of document.querySelectorAll('button, a[href], input:not([type=radio]):not([type=checkbox]), select, textarea')) {
    if (!shown(el) || el.closest('dialog:not([open]), [hidden]')) continue;
    const r = el.getBoundingClientRect();
    if ((r.left < -1 || r.right > innerWidth + 1) && !scrolls(el)) problems.push('outside the screen: ' + where(el));
    const style = getComputedStyle(el);
    if (el.matches('button') && style.overflow !== 'visible' && style.textOverflow !== 'ellipsis' && el.scrollWidth > el.clientWidth + 2) problems.push('text cut off: ' + where(el));
  }
  return problems;
}"""

MOTION = """() => {
  const problems = [];
  const long = (list) => list.split(',').some(t => parseFloat(t) * (t.trim().endsWith('ms') ? 1 : 1000) > 10);
  for (const el of document.querySelectorAll('*')) {
    for (const part of [null, '::before', '::after']) {
      const style = getComputedStyle(el, part);
      if (style.animationName !== 'none' && long(style.animationDuration) && style.animationIterationCount !== '1') problems.push('animates: ' + el.tagName + '.' + el.className);
      if (style.transitionProperty !== 'none' && long(style.transitionDuration) && style.transitionDuration !== '0s') problems.push('transition: ' + el.tagName + '.' + el.className);
    }
  }
  if (getComputedStyle(document.documentElement).scrollBehavior === 'smooth') problems.push('smooth scrolling');
  return [...new Set(problems)].slice(0, 5);
}"""


def ready(g, path):
    g.goto(APP + path)
    if path.startswith("/r/"):
        reader_ready(g)
    g.wait_for_load_state("networkidle")
    g.wait_for_timeout(200)


def unnamed(g, selector):
    """Controls a screen reader would announce without a name."""
    tree = g.locator(selector).first.aria_snapshot()
    return [line.strip() for line in tree.splitlines() if UNNAMED.match(line)]


def dialogs(g):
    """Each dialog on the page, opened in turn: (id, problems)."""
    found = []
    for name in g.evaluate("[...document.querySelectorAll('dialog[id]')].map(d => d.id)"):
        # Opened at once, without its animation, to see it as it ends up.
        g.evaluate(f"(d => {{ d.showModal(); d.getAnimations({{ subtree: true }}).forEach(a => a.finish()); }})(document.getElementById('{name}'))")
        problems = [f"no name: {line}" for line in unnamed(g, f"dialog#{name}")] + g.evaluate(AUDIT, f"dialog#{name}")
        if not g.evaluate(f"!!document.getElementById('{name}').getAttribute('aria-labelledby') || !!document.getElementById('{name}').getAttribute('aria-label')"):
            problems.append("the dialog has no name")
        g.evaluate(f"document.getElementById('{name}').close()")
        found.append((name, problems))
    return found


def check_pages(browser):
    g = browser.page()
    g.add_init_script(NO_NATIVE)
    phone = browser.page(390, 844)
    phone.add_init_script(NO_NATIVE)
    scripts = set()
    for path in PAGES:
        ready(g, path)
        scripts |= set(g.evaluate("[...document.scripts].map(s => s.getAttribute('src')).filter(Boolean)"))
        names = unnamed(g, "body")
        ready(phone, path)
        names += [n + " (phone)" for n in unnamed(phone, "body") if n not in names]
        ok(f"{path}: every control has a name a screen reader can say", not names, names[:5])
        basics = g.evaluate("[document.querySelectorAll('h1').length, !!document.querySelector('main'), document.querySelector('a.skip')?.getAttribute('href') || '']")
        ok(f"{path}: a main heading, a main landmark, and a way past the menu", basics[0] >= 1 and basics[1] and (path.startswith("/r/") or basics[2]), basics)
        for theme in THEMES:
            g.evaluate(f"document.documentElement.dataset.theme = '{theme}'")
            problems = g.evaluate(AUDIT, "body")
            if theme == THEMES[0]:
                problems += [f"{name}: {p}" for name, list in dialogs(g) for p in list]
            ok(f"{path} in {theme}: ids, labels, alt text, contrast", not problems, problems[:6])
        for theme in THEMES[1:]:
            g.evaluate(f"document.documentElement.dataset.theme = '{theme}'")
            problems = [f"{name}: {p}" for name, list in dialogs(g) for p in list if "contrast" in p]
            ok(f"{path} in {theme}: contrast in its dialogs", not problems, problems[:6])
    ok("no alert, confirm or prompt was opened", not g.evaluate("window.native || []") and not phone.evaluate("window.native || []"))
    # The scripts themselves: none still calls the browser's own dialogs.
    calls = []
    for src in sorted(scripts):
        text = urllib.request.urlopen(APP_ROOT + src, timeout=10).read().decode()
        calls += [f"{src.split('?')[0]}: {m.group(0)}" for m in re.finditer(r"(?<![\w.$])(alert|confirm|prompt)\(", text)]
    ok("no script calls alert(), confirm() or prompt()", scripts and not calls, calls[:5])


def check_focus(browser):
    """Tab through each page: every stop has a visible ring of enough contrast, and is not covered."""
    for width, theme in ((1280, "light"), (1280, "dark"), (390, "light")):
        g = browser.page(width, 844)
        g.add_init_script(f"document.cookie = 'mangarove_theme={theme}; path=/'")
        for path in PAGES:
            ready(g, path)
            bad, stops = [], 0
            for _ in range(45):
                g.keyboard.press("Tab")
                info = g.evaluate(FOCUS)
                if info is None:
                    continue
                stops += 1
                if not (info["width"] >= 2 and info["contrast"] >= 3 or info["shadow"]) or info["hidden"] or not info["shown"]:
                    bad.append(info)
            ok(f"{path} ({width}px, {theme}): {stops} focus stops, each visible", stops > 0 and not bad, bad[:3])
        g.context.close()


def check_reflow(browser):
    """At 320px wide (400% zoom), and with text twice as large, nothing needs sideways scrolling or is cut off."""
    g = browser.page(320, 640)
    big = browser.page(640, 800)
    for path in PAGES:
        ready(g, path)
        problems = g.evaluate(REFLOW)
        ok(f"{path} at 320px: fits, nothing cut off", not problems, problems[:4])
        ready(big, path)
        big.evaluate("document.documentElement.style.fontSize = '200%'")
        big.wait_for_timeout(100)
        problems = big.evaluate(REFLOW)
        ok(f"{path} with text at 200%: fits, nothing cut off", not problems, problems[:4])


def check_motion(browser):
    g = browser.page()
    g.emulate_media(reduced_motion="reduce")
    for path in ["/", f"/m/{MIXED}", f"/r/{LONG_STRIP * 10000 + 1}", "/settings"]:
        ready(g, path)
        g.evaluate("document.querySelectorAll('dialog[id]').forEach(d => { d.showModal(); d.close(); })")
        problems = g.evaluate(MOTION)
        ok(f"{path}: with reduced motion asked for, nothing moves", not problems, problems)


def check_dialogs(browser):
    """Opened by keyboard, a dialog takes the focus, and gives it back to what opened it."""
    g = browser.page(390, 844)
    g.add_init_script(NO_NATIVE)
    ready(g, "/")
    g.focus("nav [data-open=more]")
    g.keyboard.press("Enter")
    inside = g.evaluate("!!document.activeElement.closest('dialog#more[open]')")
    g.keyboard.press("Escape")
    ok("More: focus goes in, and back to its button on Escape", inside and g.evaluate("document.activeElement.matches('nav [data-open=more]')"))
    ready(g, f"/m/{MIXED}")
    g.focus(".chapter [data-menu]")
    g.keyboard.press("Enter")
    inside = opened(g) == "chapter-menu" and g.evaluate("!!document.activeElement.closest('dialog[open]')")
    g.keyboard.press("Escape")
    ok("a chapter's menu: focus goes in, and comes back", inside and g.evaluate("document.activeElement.matches('.chapter [data-menu]')"))

    # The site's own question replaces confirm(): safe by default, Escape keeps everything.
    ready(g, "/categories")
    g.focus("#category-order [data-open]")
    g.keyboard.press("Enter")
    g.focus("[data-category-do=remove]")
    g.keyboard.press("Enter")
    g.wait_for_selector("#ask[open]")
    asked = g.evaluate("[document.getElementById('ask-text').textContent, document.activeElement.id]")
    g.keyboard.press("Escape")
    g.wait_for_timeout(300)
    ok("deleting a category asks first, with Cancel focused", "Delete" in asked[0] and asked[1] == "ask-no", asked)
    ok("Escape cancels, changes nothing, and focus is back on the button",
       not changes("deleteCategory") and g.evaluate("document.activeElement.matches('#category-order [data-open]')"))
    g.focus("#category-order [data-open]")
    g.keyboard.press("Enter")
    g.focus("[data-category-do=remove]")
    g.keyboard.press("Enter")
    g.wait_for_selector("#ask[open]")
    tree = g.locator("#ask").aria_snapshot()
    ok("a screen reader hears it as an alert dialog with its question", "alertdialog" in tree and "Delete" in tree, tree)
    g.click("#ask-yes")
    ok("agreeing does it", until(g, lambda: len(changes("deleteCategory")) == 1))
    # In place of prompt(): a field in the same dialog.
    ready(g, "/categories")
    g.focus("#category-order [data-open]")
    g.keyboard.press("Enter")
    g.focus("[data-category-do=rename]")
    g.keyboard.press("Enter")
    g.wait_for_selector("#ask[open]")
    field = g.evaluate("[document.activeElement.id, document.activeElement.value]")
    g.keyboard.press("Control+a")
    g.keyboard.type("Renamed shelf")
    g.keyboard.press("Enter")
    ok("renaming asks in the site's own dialog, the old name ready to change", field[0] == "ask-field" and field[1], field)
    ok("and Enter saves it", until(g, lambda: any(c["variables"].get("n") == "Renamed shelf" or "Renamed shelf" in json.dumps(c["variables"]) for c in changes("updateCategory"))))


def check_live(browser):
    """What changed is said, and the focus stays where the work is."""
    g = browser.page()
    g.add_init_script(NO_NATIVE)
    ready(g, f"/m/{MIXED}?order=new&by=source&f=")
    toggle = g.locator(".chapter:not([data-read]) [data-toggle]").first
    toggle.focus()
    g.keyboard.press("Enter")
    said = until(g, lambda: "read" in g.evaluate("document.getElementById('toast').textContent"))
    ok("marking a chapter read says so in a live region", said and g.evaluate("document.getElementById('toast').getAttribute('role')") == "status",
       g.evaluate("document.getElementById('toast').textContent"))
    g.wait_for_timeout(300)
    ok("and the focus stays on the button", g.evaluate("!!document.activeElement.closest('.chapter [data-toggle]')"), g.evaluate("document.activeElement.outerHTML.slice(0, 80)"))
    # A failure is said in the site's dialog, not alert().
    mock("/__control", {"down": True})
    g.locator(".chapter:not([data-read]) [data-toggle]").first.focus()
    g.keyboard.press("Enter")
    g.wait_for_selector("#ask[open]")
    ok("a failure is told in the site's own dialog, with the reason", "Suwayomi did not answer" in g.evaluate("document.getElementById('ask-text').textContent"))
    g.keyboard.press("Enter")
    mock("/__control", {"down": False})
    ok("which gives the focus back", until(g, lambda: g.evaluate("!!document.activeElement.closest('.chapter [data-toggle]')")))
    ok("no alert, confirm or prompt was opened", not g.evaluate("window.native || []"))


def check_reader(browser):
    g = browser.page()
    ready(g, f"/r/{LONG_STRIP * 10000 + 1}")
    alts = g.evaluate("[...document.querySelectorAll('.part:first-of-type img.page')].map(i => i.alt)")
    n = len(alts)
    ok("each page says which it is, and of how many", n > 1 and alts[0] == f"Page 1 of {n}" and alts[-1] == f"Page {n} of {n}", alts[:2])
    ok("the reader's keys are listed, page turning included", "turn the page" in g.evaluate("document.getElementById('keys').textContent").lower())
    tree = g.locator("#top").aria_snapshot()
    ok("the reader's top bar: every control named", not unnamed(g, "#top") and not unnamed(g, "#bottom"), tree[:300])
    # Paged: the arrow keys turn pages.
    g.evaluate("document.cookie = 'mangarove_mode=single; path=/'")
    ready(g, f"/r/{LONG_STRIP * 10000 + 1}")
    g.keyboard.press("ArrowRight" if g.evaluate("document.documentElement.dataset.direction") != "rtl" else "ArrowLeft")
    ok("in pages mode, an arrow key goes to the next page", until(g, lambda: g.evaluate("scrollY") > 100))


def test(browser):
    check_dialogs(browser)
    check_live(browser)
    check_reader(browser)
    check_motion(browser)
    check_pages(browser)
    check_focus(browser)
    check_reflow(browser)


run(test)
