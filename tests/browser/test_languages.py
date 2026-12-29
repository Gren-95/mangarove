"""Every page in each translation (German for long words, Japanese, Chinese and Korean for other
letters, Russian for another script) on a small phone: the
page says its language, nothing is wider than the screen, and no button, tab or label is cut off.
With SHOTS=1 it keeps a picture of each page, to look at as well."""
from common import *

LANGUAGES = {'de': 'Bibliothek', 'es': 'Biblioteca', 'et': 'Kogu', 'fr': 'Bibliothèque', 'id': 'Pustaka', 'ja': 'ライブラリ', 'ko': '서재', 'pt-BR': 'Biblioteca', 'ru': 'Библиотека', 'zh-Hans': '书库'}  # code: the word for Library, to see the language is used
PAGES = ["/", f"/m/{MIXED}", f"/r/{LONG_STRIP * 10000 + 1}", "/browse", "/browse/latest", "/updates", "/history", "/bookmarks", "/downloads",
         "/calendar", "/stats", "/sources", "/sources/add", "/maintenance", "/offline", "/not-connected", "/duplicates", "/settings"]
# Words cut off on purpose: titles, chapter names and other text from the sources end in "…".
CLIPPED = """() => [...document.querySelectorAll('button, a, label, summary, th, .choices span, nav a span, h1, h2, h3')]
  .filter(e => e.offsetParent !== null && !e.closest('.truncate, [class*=line-clamp], .cover, #strip, .sr-only'))
  .filter(e => { const s = getComputedStyle(e); return (s.overflow !== 'visible' || s.textOverflow === 'ellipsis') && e.scrollWidth > e.clientWidth + 1; })
  .map(e => e.textContent.trim().slice(0, 40))"""


def test(browser):
    for code, library in LANGUAGES.items():
        g = browser.page(360, 740)
        g.context.add_cookies([{"name": "mangarove_lang", "value": code, "url": APP}, {"name": "mangarove_open_ok", "value": "1", "url": APP}])
        for path in PAGES:
            g.goto(APP + path)
            g.wait_for_load_state("networkidle")
            if path == "/settings":
                unfold(g)
            if path.startswith("/r/"):
                reader_ready(g)
            wide = g.evaluate("document.documentElement.scrollWidth - innerWidth")
            cut = g.evaluate(CLIPPED)
            ok(f"{code} {path}: in {code}, nothing wider than the phone, nothing cut off",
               g.evaluate("document.documentElement.lang") == code and wide <= 0 and not cut, (wide, cut[:5]))
            shot(g, f"lang-{code}-{path.strip('/').replace('/', '-') or 'library'}")
        g.goto(APP + "/")
        ok(f"{code}: the bottom bar is in {code}", library in g.inner_text("nav.fixed.bottom-0"), g.inner_text("nav.fixed.bottom-0"))
        g.context.close()

    g = browser.page()
    g.context.set_extra_http_headers({"Accept-Language": "de-DE,de;q=0.9"})
    g.goto(APP + "/")
    ok("a browser in German gets German", g.evaluate("document.documentElement.lang") == "de")
    g.goto(APP + "/settings")
    unfold(g)
    ok("and every language is offered without an unfinished mark", "(unfinished)" not in g.text_content("fieldset[data-setting=lang]") and "Deutsch" in g.text_content("fieldset[data-setting=lang]"))


if __name__ == "__main__":
    run(test)
